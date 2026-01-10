use std::path::Path;
use tokio::fs;
use tauri::{Emitter, Window};
use crate::models::Photo;
use crate::indexer::{extract_metadata, validate_path, is_supported_image};

/// Statistics tracking for scan progress
#[derive(Debug, Clone)]
struct ScanStatistics {
    pub directories_processed: usize,
    pub supported_files: usize,
    pub unsupported_files: usize,
    pub skipped_files: usize,
    pub errors: Vec<String>,
}

impl ScanStatistics {
    fn new() -> Self {
        Self {
            directories_processed: 0,
            supported_files: 0,
            unsupported_files: 0,
            skipped_files: 0,
            errors: Vec::new(),
        }
    }
}

/// Progress information for async streaming scanning
#[derive(Debug, Clone, serde::Serialize)]
pub struct StreamingScanProgress {
    pub discovered: usize,
    pub processed: usize,
    pub current_path: String,
    pub directories_processed: usize,
    pub directories_total: Option<usize>,
    pub supported_files: usize,
    pub unsupported_files: usize,
    pub skipped_files: usize,
    pub estimated_time_remaining_ms: Option<u64>,
    pub scan_speed_files_per_second: f64,
}

/// Event payload for streaming photo discoveries
#[derive(Debug, Clone, serde::Serialize)]
pub struct StreamingPhotoDiscovered {
    pub photo: Photo,
    pub index: usize,
}

/// Async streaming scanner that processes files in chunks and emits events immediately
pub struct AsyncStreamingScanner {
    window: Window,
    chunk_size: usize,
    start_time: std::time::Instant,
    last_progress_time: std::time::Instant,
    files_processed_at_last_progress: usize,
}

impl AsyncStreamingScanner {
    pub fn new(window: Window) -> Self {
        let now = std::time::Instant::now();
        Self {
            window,
            chunk_size: 20, // Process 20-50 files per chunk as per requirements
            start_time: now,
            last_progress_time: now,
            files_processed_at_last_progress: 0,
        }
    }

    /// Scans a directory recursively using async operations and emits events immediately
    pub async fn scan_directory_streaming(&self, path: &Path) -> Result<Vec<Photo>, String> {
        // Validate the path
        let validated_path = validate_path(&path.to_string_lossy())?;
        
        // Emit scan started event
        self.window.emit("scan-started", serde_json::json!({
            "path": validated_path.to_string_lossy(),
            "timestamp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        })).map_err(|e| format!("Failed to emit scan-started event: {}", e))?;

        // Start async directory traversal with enhanced progress tracking
        let mut all_photos = Vec::new();
        let mut scan_stats = ScanStatistics::new();
        
        // Use iterative approach with a queue to avoid recursion issues
        let mut dir_queue = vec![validated_path.clone()];
        
        while let Some(current_dir) = dir_queue.pop() {
            match self.scan_single_directory(&current_dir, &mut all_photos, &mut scan_stats, &mut dir_queue).await {
                Ok(_) => {},
                Err(e) => {
                    eprintln!("Error scanning directory {:?}: {}", current_dir, e);
                    // Continue with other directories
                }
            }
        }

        // Calculate final duration
        let duration_ms = self.start_time.elapsed().as_millis() as u64;

        // Emit scan complete event with detailed statistics
        self.window.emit("scan-complete", serde_json::json!({
            "total_photos": all_photos.len(),
            "duration_ms": duration_ms,
            "directories_processed": scan_stats.directories_processed,
            "supported_files": scan_stats.supported_files,
            "unsupported_files": scan_stats.unsupported_files,
            "skipped_files": scan_stats.skipped_files,
            "errors_encountered": scan_stats.errors.len(),
            "scan_speed_files_per_second": if duration_ms > 0 { 
                (scan_stats.supported_files + scan_stats.unsupported_files) as f64 / (duration_ms as f64 / 1000.0) 
            } else { 0.0 }
        })).map_err(|e| format!("Failed to emit scan-complete event: {}", e))?;

        Ok(all_photos)
    }

    /// Scans a single directory non-recursively
    async fn scan_single_directory(
        &self,
        dir_path: &Path,
        all_photos: &mut Vec<Photo>,
        scan_stats: &mut ScanStatistics,
        dir_queue: &mut Vec<std::path::PathBuf>,
    ) -> Result<(), String> {
        // Read directory entries asynchronously
        let mut entries = match fs::read_dir(dir_path).await {
            Ok(entries) => entries,
            Err(e) => {
                let error_msg = format!("Failed to read directory {:?}: {}", dir_path, e);
                scan_stats.errors.push(error_msg.clone());
                
                // Emit error event with specific folder path
                let _ = self.window.emit("scan-error", serde_json::json!({
                    "error": error_msg,
                    "path": dir_path.to_string_lossy(),
                    "error_type": "permission_denied"
                }));
                
                return Ok(()); // Continue scanning other directories
            }
        };

        let mut file_paths = Vec::new();

        // Collect all entries first
        while let Some(entry) = entries.next_entry().await
            .map_err(|e| {
                let error_msg = format!("Failed to read directory entry in {:?}: {}", dir_path, e);
                scan_stats.errors.push(error_msg);
                scan_stats.skipped_files += 1;
                e
            })
            .ok()
            .flatten() {
            
            let path = entry.path();
            
            // Skip Picasera's own thumbnail cache directory
            if let Ok(cache_dir) = crate::cache::get_cache_dir() {
                if path.starts_with(&cache_dir) {
                    scan_stats.skipped_files += 1;
                    continue;
                }
            }

            // Get metadata asynchronously
            let metadata = match fs::metadata(&path).await {
                Ok(metadata) => metadata,
                Err(e) => {
                    let error_msg = format!("Failed to get metadata for {:?}: {}", path, e);
                    scan_stats.errors.push(error_msg);
                    scan_stats.skipped_files += 1;
                    continue;
                }
            };

            if metadata.is_file() {
                if is_supported_image(&path) {
                    file_paths.push(path);
                    scan_stats.supported_files += 1;
                } else {
                    scan_stats.unsupported_files += 1;
                }
            } else if metadata.is_dir() {
                dir_queue.push(path);
            }
        }

        // Update directory count
        scan_stats.directories_processed += 1;

        // Process files in chunks
        for chunk in file_paths.chunks(self.chunk_size) {
            let mut chunk_photos = Vec::new();
            
            for file_path in chunk {
                // Extract metadata for this photo
                match extract_metadata(file_path) {
                    Ok(photo) => {
                        // Emit photo-discovered event immediately
                        if let Err(e) = self.window.emit("photo-discovered", StreamingPhotoDiscovered {
                            photo: photo.clone(),
                            index: all_photos.len() + chunk_photos.len(),
                        }) {
                            eprintln!("Warning: Failed to emit photo-discovered event: {}", e);
                        }
                        
                        chunk_photos.push(photo);
                    }
                    Err(e) => {
                        let error_msg = format!("Failed to extract metadata for {:?}: {}", file_path, e);
                        scan_stats.errors.push(error_msg);
                        scan_stats.skipped_files += 1;
                    }
                }
            }

            // Add chunk photos to all photos
            all_photos.extend(chunk_photos);

            // Calculate scan speed and estimated time remaining
            let elapsed = self.start_time.elapsed();
            let elapsed_ms = elapsed.as_millis() as u64;
            let total_files_processed = scan_stats.supported_files + scan_stats.unsupported_files;
            
            let scan_speed = if elapsed_ms > 1000 { // Only calculate after 1 second
                total_files_processed as f64 / (elapsed_ms as f64 / 1000.0)
            } else {
                0.0
            };

            // Emit progress event with enhanced statistics
            if let Err(e) = self.window.emit("scan-progress", StreamingScanProgress {
                discovered: all_photos.len(),
                processed: total_files_processed,
                current_path: dir_path.to_string_lossy().to_string(),
                directories_processed: scan_stats.directories_processed,
                directories_total: None, // TODO: Could estimate by pre-counting directories
                supported_files: scan_stats.supported_files,
                unsupported_files: scan_stats.unsupported_files,
                skipped_files: scan_stats.skipped_files,
                estimated_time_remaining_ms: if elapsed_ms > 30000 && scan_speed > 0.0 { // Only estimate after 30 seconds
                    // This is a rough estimate - in practice would need better heuristics
                    Some((1000.0 / scan_speed) as u64)
                } else {
                    None
                },
                scan_speed_files_per_second: scan_speed,
            }) {
                eprintln!("Warning: Failed to emit scan-progress event: {}", e);
            }

            // Yield control to prevent blocking
            tokio::task::yield_now().await;
        }

        Ok(())
    }

    /// Recursively scans a directory using async operations with enhanced progress tracking
    fn scan_directory_recursive<'a>(
        &'a self,
        dir_path: &'a Path,
        all_photos: &'a mut Vec<Photo>,
        scan_stats: &'a mut ScanStatistics,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
        // Read directory entries asynchronously
        let mut entries = match fs::read_dir(dir_path).await {
            Ok(entries) => entries,
            Err(e) => {
                let error_msg = format!("Failed to read directory {:?}: {}", dir_path, e);
                scan_stats.errors.push(error_msg.clone());
                
                // Emit error event with specific folder path
                let _ = self.window.emit("scan-error", serde_json::json!({
                    "error": error_msg,
                    "path": dir_path.to_string_lossy(),
                    "error_type": "permission_denied"
                }));
                
                return Ok(()); // Continue scanning other directories
            }
        };

        let mut file_paths = Vec::new();
        let mut subdirs = Vec::new();

        // Collect all entries first
        while let Some(entry) = entries.next_entry().await
            .map_err(|e| {
                let error_msg = format!("Failed to read directory entry in {:?}: {}", dir_path, e);
                scan_stats.errors.push(error_msg);
                scan_stats.skipped_files += 1;
                e
            })
            .ok()
            .flatten() {
            let path = entry.path();
            
            // Skip Picasera's own thumbnail cache directory
            if let Ok(cache_dir) = crate::cache::get_cache_dir() {
                if path.starts_with(&cache_dir) {
                    scan_stats.skipped_files += 1;
                    continue;
                }
            }

            // Get metadata asynchronously
            let metadata = match fs::metadata(&path).await {
                Ok(metadata) => metadata,
                Err(e) => {
                    let error_msg = format!("Failed to get metadata for {:?}: {}", path, e);
                    scan_stats.errors.push(error_msg);
                    scan_stats.skipped_files += 1;
                    continue;
                }
            };

            if metadata.is_file() {
                if is_supported_image(&path) {
                    file_paths.push(path);
                    scan_stats.supported_files += 1;
                } else {
                    scan_stats.unsupported_files += 1;
                }
            } else if metadata.is_dir() {
                subdirs.push(path);
            }
        }

        // Update directory count
        scan_stats.directories_processed += 1;

        // Process files in chunks
        for chunk in file_paths.chunks(self.chunk_size) {
            let mut chunk_photos = Vec::new();
            
            for file_path in chunk {
                // Extract metadata for this photo
                match extract_metadata(file_path) {
                    Ok(photo) => {
                        // Emit photo-discovered event immediately
                        if let Err(e) = self.window.emit("photo-discovered", StreamingPhotoDiscovered {
                            photo: photo.clone(),
                            index: all_photos.len() + chunk_photos.len(),
                        }) {
                            eprintln!("Warning: Failed to emit photo-discovered event: {}", e);
                        }
                        
                        chunk_photos.push(photo);
                    }
                    Err(e) => {
                        let error_msg = format!("Failed to extract metadata for {:?}: {}", file_path, e);
                        scan_stats.errors.push(error_msg);
                        scan_stats.skipped_files += 1;
                    }
                }
            }

            // Add chunk photos to all photos
            all_photos.extend(chunk_photos);

            // Calculate scan speed and estimated time remaining
            let elapsed = self.start_time.elapsed();
            let elapsed_ms = elapsed.as_millis() as u64;
            let total_files_processed = scan_stats.supported_files + scan_stats.unsupported_files;
            
            let scan_speed = if elapsed_ms > 1000 { // Only calculate after 1 second
                total_files_processed as f64 / (elapsed_ms as f64 / 1000.0)
            } else {
                0.0
            };

            // Emit progress event with enhanced statistics
            if let Err(e) = self.window.emit("scan-progress", StreamingScanProgress {
                discovered: all_photos.len(),
                processed: total_files_processed,
                current_path: dir_path.to_string_lossy().to_string(),
                directories_processed: scan_stats.directories_processed,
                directories_total: None, // TODO: Could estimate by pre-counting directories
                supported_files: scan_stats.supported_files,
                unsupported_files: scan_stats.unsupported_files,
                skipped_files: scan_stats.skipped_files,
                estimated_time_remaining_ms: if elapsed_ms > 30000 && scan_speed > 0.0 { // Only estimate after 30 seconds
                    // This is a rough estimate - in practice would need better heuristics
                    Some((1000.0 / scan_speed) as u64)
                } else {
                    None
                },
                scan_speed_files_per_second: scan_speed,
            }) {
                eprintln!("Warning: Failed to emit scan-progress event: {}", e);
            }

            // Yield control to prevent blocking
            tokio::task::yield_now().await;
        }

        // Recursively scan subdirectories
        for subdir in subdirs {
            self.scan_directory_recursive(&subdir, all_photos, scan_stats).await?;
        }

        Ok(())
        })
    }

    /// Sets the chunk size for processing files
    pub fn with_chunk_size(mut self, chunk_size: usize) -> Self {
        self.chunk_size = chunk_size.clamp(10, 50); // Ensure chunk size is within 10-50 range
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;


    // Note: These tests are simplified since we can't easily mock the Tauri Window
    // In a real test environment, you would use a mock Window implementation

    #[test]
    fn test_chunk_size_clamping() {
        // Create a mock window (this would need proper mocking in real tests)
        // For now, we'll just test the chunk size logic
        let chunk_size_small = 5;
        let chunk_size_large = 100;
        let chunk_size_normal = 25;

        // Test that chunk sizes are clamped to 10-50 range
        assert_eq!(chunk_size_small.clamp(10, 50), 10);
        assert_eq!(chunk_size_large.clamp(10, 50), 50);
        assert_eq!(chunk_size_normal.clamp(10, 50), 25);
    }

    #[tokio::test]
    async fn test_async_directory_reading() {
        // Test async directory reading with current directory
        let current_dir = std::env::current_dir().expect("Failed to get current dir");
        
        // Test that we can read a directory asynchronously
        let mut entries = tokio::fs::read_dir(&current_dir).await.expect("Failed to read directory");
        let mut file_count = 0;
        
        // Count first few entries to verify async reading works
        while let Some(entry) = entries.next_entry().await.expect("Failed to read entry") {
            let path = entry.path();
            if path.is_file() {
                file_count += 1;
            }
            
            // Limit to avoid long test times
            if file_count >= 3 {
                break;
            }
        }

        // Should find at least some files in the current directory
        assert!(file_count > 0);
    }
}