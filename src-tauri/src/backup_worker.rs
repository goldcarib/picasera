use crate::backup_manager::{BackupManager, BackupItem};
use crate::backup_provider::BackupProvider;
use crate::encryption::{encrypt_file, EncryptionKey}; // Using stub for MVP
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

/// Background worker for processing backup queue
pub struct BackupWorker {
    /// Whether the worker is currently running
    is_running: Arc<AtomicBool>,
    /// Handle to the worker thread
    worker_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
}

/// Progress event emitted during backup processing
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackupProgressEvent {
    /// Current file being processed
    pub current_file: String,
    /// Number of files processed
    pub files_processed: u64,
    /// Total number of files to process
    pub total_files: u64,
    /// Bytes uploaded so far
    pub bytes_uploaded: u64,
    /// Total bytes to upload
    pub total_bytes: u64,
    /// Current upload progress (0.0 to 1.0)
    pub progress: f64,
}

/// Error event emitted when backup fails
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackupErrorEvent {
    /// Error message
    pub message: String,
    /// File path that caused the error
    pub file_path: String,
    /// Timestamp when error occurred
    pub timestamp: i64,
}

/// Completion event emitted when backup finishes
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackupCompleteEvent {
    /// Number of files backed up
    pub files_backed_up: u64,
    /// Total bytes uploaded
    pub bytes_uploaded: u64,
    /// Number of errors encountered
    pub error_count: usize,
    /// Timestamp when backup completed
    pub timestamp: i64,
}

impl BackupWorker {
    /// Create a new backup worker
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            worker_handle: Arc::new(Mutex::new(None)),
        }
    }

    /// Check if the worker is currently running
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    /// Start the backup worker
    ///
    /// # Arguments
    /// * `app_handle` - Tauri app handle for emitting events
    /// * `backup_manager` - Shared backup manager instance
    /// * `provider` - Backup provider to use for uploads
    /// * `encryption_key` - Optional encryption key for file encryption
    pub fn start(
        &self,
        app_handle: AppHandle,
        backup_manager: Arc<TokioMutex<BackupManager>>,
        provider: Arc<Mutex<Option<Box<dyn BackupProvider>>>>,
        encryption_key: Option<EncryptionKey>,
    ) -> Result<(), String> {
        // Check if already running
        if self.is_running.load(Ordering::SeqCst) {
            return Err("Backup worker is already running".to_string());
        }

        // Set running flag
        self.is_running.store(true, Ordering::SeqCst);

        // Clone Arc references for the worker thread
        let is_running = Arc::clone(&self.is_running);
        let backup_manager_clone = Arc::clone(&backup_manager);
        let provider_clone = Arc::clone(&provider);
        let encryption_key_clone = encryption_key.clone();

        // Spawn worker thread
        let handle = std::thread::spawn(move || {
            Self::worker_loop(
                app_handle,
                is_running,
                backup_manager_clone,
                provider_clone,
                encryption_key_clone,
            );
        });

        // Store thread handle
        let mut worker_handle = self.worker_handle.lock().map_err(|e| e.to_string())?;
        *worker_handle = Some(handle);

        Ok(())
    }

    /// Stop the backup worker
    pub fn stop(&self) -> Result<(), String> {
        // Set running flag to false
        self.is_running.store(false, Ordering::SeqCst);

        // Wait for worker thread to finish
        let mut worker_handle = self.worker_handle.lock().map_err(|e| e.to_string())?;
        if let Some(handle) = worker_handle.take() {
            handle.join().map_err(|_| "Failed to join worker thread".to_string())?;
        }

        Ok(())
    }

    /// Main worker loop that processes the backup queue
    fn worker_loop(
        app_handle: AppHandle,
        is_running: Arc<AtomicBool>,
        backup_manager: Arc<TokioMutex<BackupManager>>,
        provider: Arc<Mutex<Option<Box<dyn BackupProvider>>>>,
        encryption_key: Option<EncryptionKey>,
    ) {
        let mut files_processed = 0u64;
        let mut bytes_uploaded = 0u64;
        let mut error_count = 0usize;

        loop {
            // Check if we should continue running
            if !is_running.load(Ordering::SeqCst) {
                break;
            }

            // Check for metered connection and pause if configured
            let should_pause = {
                let manager = backup_manager.blocking_lock();

                match manager.should_pause_for_metered() {
                    Ok(should_pause) => should_pause,
                    Err(e) => {
                        eprintln!("Failed to check metered connection: {}", e);
                        false
                    }
                }
            };

            if should_pause {
                eprintln!("Backup paused: metered connection detected");
                std::thread::sleep(std::time::Duration::from_secs(30));
                continue;
            }

            // Get next item from queue
            let item = {
                let manager = backup_manager.blocking_lock();

                // Get queue size for progress tracking (currently unused but may be needed for UI)
                let _queue_size = match manager.queue_size() {
                    Ok(size) => size,
                    Err(e) => {
                        eprintln!("Failed to get queue size: {}", e);
                        0
                    }
                };

                // Pop next item
                let mut queue = match manager.backup_queue.lock() {
                    Ok(q) => q,
                    Err(e) => {
                        eprintln!("Failed to lock backup queue: {}", e);
                        break;
                    }
                };

                queue.pop_front()
            };

            match item {
                Some(item) => {
                    // Emit progress event
                    let _ = app_handle.emit(
                        "backup-progress",
                        BackupProgressEvent {
                            current_file: item.local_path.clone(),
                            files_processed,
                            total_files: files_processed + 1, // Approximate
                            bytes_uploaded,
                            total_bytes: bytes_uploaded + item.size,
                            progress: 0.0,
                        },
                    );

                    // Process the item
                    match Self::process_item(
                        &item,
                        &provider,
                        &encryption_key,
                        &backup_manager,
                    ) {
                        Ok(_) => {
                            files_processed += 1;
                            bytes_uploaded += item.size;

                            // Emit progress event
                            let _ = app_handle.emit(
                                "backup-progress",
                                BackupProgressEvent {
                                    current_file: item.local_path.clone(),
                                    files_processed,
                                    total_files: files_processed,
                                    bytes_uploaded,
                                    total_bytes: bytes_uploaded,
                                    progress: 1.0,
                                },
                            );
                        }
                        Err(e) => {
                            error_count += 1;

                            // Emit error event
                            let _ = app_handle.emit(
                                "backup-error",
                                BackupErrorEvent {
                                    message: e.clone(),
                                    file_path: item.local_path.clone(),
                                    timestamp: SystemTime::now()
                                        .duration_since(UNIX_EPOCH)
                                        .unwrap()
                                        .as_secs() as i64,
                                },
                            );

                            // Handle error (retry logic)
                            if let Err(e) = Self::handle_error(&backup_manager, item, e) {
                                eprintln!("Failed to handle error: {}", e);
                            }
                        }
                    }
                }
                None => {
                    // Queue is empty, emit completion event and stop
                    let _ = app_handle.emit(
                        "backup-complete",
                        BackupCompleteEvent {
                            files_backed_up: files_processed,
                            bytes_uploaded,
                            error_count,
                            timestamp: SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .unwrap()
                                .as_secs() as i64,
                        },
                    );
                    break;
                }
            }

            // Small delay to avoid busy-waiting
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        // Clear running flag
        is_running.store(false, Ordering::SeqCst);
    }

    /// Process a single backup item
    fn process_item(
        item: &BackupItem,
        provider: &Arc<Mutex<Option<Box<dyn BackupProvider>>>>,
        encryption_key: &Option<EncryptionKey>,
        backup_manager: &Arc<TokioMutex<BackupManager>>,
    ) -> Result<(), String> {
        let local_path = PathBuf::from(&item.local_path);

        // Check if file exists
        if !local_path.exists() {
            return Err(format!("File not found: {}", item.local_path));
        }

        // Encrypt if needed
        let upload_path = if item.encrypt {
            if let Some(key) = encryption_key {
                Self::encrypt_for_upload(&local_path, key)?
            } else {
                return Err("Encryption enabled but no key provided".to_string());
            }
        } else {
            local_path.clone()
        };

        // Get file size for bandwidth throttling
        let file_size = std::fs::metadata(&upload_path)
            .map_err(|e| format!("Failed to get file size: {}", e))?
            .len();

        // Apply bandwidth throttling
        {
            let manager = backup_manager.blocking_lock();
            manager
                .bandwidth_limiter
                .consume_chunked(file_size, Some(64 * 1024))?;
        }

        // Upload to provider (blocking call)
        {
            let provider_lock = provider.lock().map_err(|e| e.to_string())?;
            
            if let Some(provider_ref) = provider_lock.as_ref() {
                // Use tokio runtime for async upload
                let runtime = tokio::runtime::Runtime::new()
                    .map_err(|e| format!("Failed to create tokio runtime: {}", e))?;
                
                runtime.block_on(async {
                    provider_ref.upload(&upload_path, &item.remote_path).await
                })?;
            } else {
                return Err("No provider configured".to_string());
            }
        }

        // Clean up encrypted temp file if created
        if item.encrypt && upload_path != local_path {
            std::fs::remove_file(&upload_path).ok();
        }

        // Mark file as backed up
        {
            let manager = backup_manager.blocking_lock();
            manager.mark_backed_up(&item.local_path, &item.remote_path)?;
            manager.save_backup_state()?;
        }

        Ok(())
    }

    /// Encrypt a file for upload
    fn encrypt_for_upload(local_path: &Path, key: &EncryptionKey) -> Result<PathBuf, String> {
        // Create temp file for encrypted data
        let temp_dir = std::env::temp_dir();
        let encrypted_path = temp_dir.join(format!(
            "backup_encrypted_{}",
            local_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
        ));

        // Encrypt
        encrypt_file(local_path, &encrypted_path, key)?;

        Ok(encrypted_path)
    }

    /// Handle a backup error
    fn handle_error(
        backup_manager: &Arc<TokioMutex<BackupManager>>,
        mut item: BackupItem,
        error: String,
    ) -> Result<(), String> {
        let manager = backup_manager.blocking_lock();
        let config = manager.get_config()?;
        let max_retries = config.max_retries;

        item.retry_count += 1;
        item.last_error = Some(error.clone());

        if item.retry_count < max_retries {
            // Re-queue for retry
            let mut queue = manager.backup_queue.lock().map_err(|e| e.to_string())?;
            queue.push_back(item);
        } else {
            // Max retries exceeded, add to error list
            let mut status = manager.status.lock().map_err(|e| e.to_string())?;
            status.errors.push(crate::backup_manager::BackupError {
                message: error,
                file_path: item.local_path,
                timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
            });

            // Keep only last 100 errors
            if status.errors.len() > 100 {
                status.errors.remove(0);
            }
        }

        Ok(())
    }
}

impl Default for BackupWorker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backup_worker_creation() {
        let worker = BackupWorker::new();
        assert!(!worker.is_running());
    }

    #[test]
    fn test_backup_worker_state() {
        let worker = BackupWorker::new();
        assert!(!worker.is_running());

        // Simulate starting
        worker.is_running.store(true, Ordering::SeqCst);
        assert!(worker.is_running());

        // Simulate stopping
        worker.is_running.store(false, Ordering::SeqCst);
        assert!(!worker.is_running());
    }
}
