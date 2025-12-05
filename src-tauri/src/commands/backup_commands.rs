use crate::backup_manager::{
    BackupConfig, BackupManager, BackupScope, BackupStatus, BandwidthConfig, ScheduleConfig,
};
use crate::backup_provider::{BackupProvider, BackupProviderFactory, BackupProviderType};
use crate::backup_worker::BackupWorker;
use crate::encryption::EncryptionKey; // Using stub for MVP
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

/// Global backup manager instance (using tokio::sync::Mutex for async compatibility)
pub struct BackupManagerState(pub Arc<tokio::sync::Mutex<BackupManager>>);

/// Global backup worker instance
pub struct BackupWorkerState(pub Arc<Mutex<BackupWorker>>);

/// Global backup provider instance
pub struct BackupProviderState(pub Arc<Mutex<Option<Box<dyn BackupProvider>>>>);

/// Global encryption key instance
pub struct EncryptionKeyState(pub Arc<Mutex<Option<EncryptionKey>>>);

/// Get the current backup configuration
#[tauri::command]
pub async fn get_backup_config(
    backup_manager: State<'_, BackupManagerState>,
) -> Result<BackupConfig, String> {
    let manager = backup_manager.0.lock().await;
    manager.get_config()
}

/// Auto-reconnect backup provider from saved credentials
#[tauri::command]
pub async fn reconnect_backup_provider(
    backup_manager: State<'_, BackupManagerState>,
    provider_state: State<'_, BackupProviderState>,
    encryption_key_state: State<'_, EncryptionKeyState>,
) -> Result<(), String> {
    use crate::credential_store::{CredentialStore, ProviderType as CredProviderType};
    
    // Get the configured provider type from config
    let manager = backup_manager.0.lock().await;
    let config = manager.get_config()?;
    let provider_type = config.provider_type.clone();
    drop(manager);
    
    // Map to credential provider type
    let cred_provider_type = match provider_type {
        BackupProviderType::Ftp => CredProviderType::Ftp,
        BackupProviderType::Ssh => CredProviderType::Ssh,
        BackupProviderType::AwsS3 => CredProviderType::AwsS3,
        BackupProviderType::GoogleDrive => CredProviderType::GoogleDrive,
        BackupProviderType::Dropbox => CredProviderType::Dropbox,
    };
    
    // Try to load credentials from keychain
    let store = CredentialStore::new();
    let credentials = store.get_credentials(cred_provider_type, "default")
        .map_err(|_| "No saved credentials found".to_string())?;
    
    // Create and authenticate provider
    let mut provider = BackupProviderFactory::create(provider_type.clone())?;
    provider.authenticate(&credentials.data).await?;
    provider.test_connection().await?;
    
    // Store provider in both places
    {
        let mut provider_lock = provider_state.0.lock().map_err(|e| e.to_string())?;
        *provider_lock = Some(provider);
    }
    
    {
        let manager = backup_manager.0.lock().await;
        manager.set_provider(provider_type.clone(), &credentials.data).await?;
    }
    
    // Restore encryption key if enabled
    let manager = backup_manager.0.lock().await;
    let config = manager.get_config()?;
    if config.encryption.enabled {
        let key = EncryptionKey::generate();
        let mut key_lock = encryption_key_state.0.lock().map_err(|e| e.to_string())?;
        *key_lock = Some(key);
    }
    
    Ok(())
}

/// Update the backup configuration
#[tauri::command]
pub async fn set_backup_config(
    backup_manager: State<'_, BackupManagerState>,
    config: BackupConfig,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.set_config(config)?;
    manager.save_config()
}

/// Save the current backup configuration to disk
#[tauri::command]
pub async fn save_backup_config(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.save_config()
}

/// Load backup configuration from disk
#[tauri::command]
pub async fn load_backup_config(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.load_config()
}

/// Update backup scope configuration
#[tauri::command]
pub async fn set_backup_scope(
    backup_manager: State<'_, BackupManagerState>,
    scope: BackupScope,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.set_backup_scope(scope)
}

/// Update bandwidth configuration
#[tauri::command]
pub async fn set_bandwidth_config(
    backup_manager: State<'_, BackupManagerState>,
    bandwidth: BandwidthConfig,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.set_bandwidth_config(bandwidth)
}

/// Update schedule configuration
#[tauri::command]
pub async fn set_schedule_config(
    backup_manager: State<'_, BackupManagerState>,
    schedule: ScheduleConfig,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.set_schedule_config(schedule)
}

/// Connect to a cloud provider
#[tauri::command]
pub async fn connect_cloud_provider(
    backup_manager: State<'_, BackupManagerState>,
    provider_state: State<'_, BackupProviderState>,
    encryption_key_state: State<'_, EncryptionKeyState>,
    provider_type: BackupProviderType,
    credentials_json: String,
) -> Result<(), String> {
    // Create provider instance
    let mut provider = BackupProviderFactory::create(provider_type.clone())?;

    // Authenticate
    provider.authenticate(&credentials_json).await?;

    // Test connection
    provider.test_connection().await?;

    // Store provider in BackupProviderState (for start_backup check)
    {
        let mut provider_lock = provider_state.0.lock().map_err(|e| e.to_string())?;
        *provider_lock = Some(provider);
    } // Drop provider_lock before await

    // Also store provider in BackupManager (for actual backup operations)
    {
        let manager = backup_manager.0.lock().await;
        manager.set_provider(provider_type.clone(), &credentials_json).await?;
    }

    // Save credentials to OS keychain for auto-reconnect (do this before moving provider_type)
    {
        use crate::credential_store::{CredentialStore, Credentials, ProviderType as CredProviderType};
        
        let cred_provider_type = match &provider_type {
            BackupProviderType::Ftp => CredProviderType::Ftp,
            BackupProviderType::Ssh => CredProviderType::Ssh,
            BackupProviderType::AwsS3 => CredProviderType::AwsS3,
            BackupProviderType::GoogleDrive => CredProviderType::GoogleDrive,
            BackupProviderType::Dropbox => CredProviderType::Dropbox,
        };
        
        let store = CredentialStore::new();
        let credentials = Credentials {
            provider: cred_provider_type,
            username: "default".to_string(), // Use a fixed username for now
            data: credentials_json.clone(),
        };
        
        store.store_credentials(&credentials)
            .map_err(|e| format!("Failed to save credentials: {}", e))?;
    }
    
    // Update backup manager config
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.provider_type = provider_type;
    manager.set_config(config)?;
    manager.save_config()?;

    // Generate and store encryption key if encryption is enabled
    let config = manager.get_config()?;
    if config.encryption.enabled {
        let key = EncryptionKey::generate();
        let mut key_lock = encryption_key_state.0.lock().map_err(|e| e.to_string())?;
        *key_lock = Some(key);
    }

    Ok(())
}

/// Start backup processing
#[tauri::command]
pub async fn start_backup(
    app_handle: AppHandle,
    backup_manager: State<'_, BackupManagerState>,
    backup_worker: State<'_, BackupWorkerState>,
    provider_state: State<'_, BackupProviderState>,
    encryption_key_state: State<'_, EncryptionKeyState>,
) -> Result<(), String> {
    // Check if worker is already running
    {
        let worker = backup_worker.0.lock().map_err(|e| e.to_string())?;
        if worker.is_running() {
            return Err("Backup is already in progress".to_string());
        }
    } // Drop worker guard before await

    // Check if provider is configured in BackupManager (the actual provider used for backups)
    {
        let manager = backup_manager.0.lock().await;
        if !manager.has_provider().await? {
            return Err(
                "No backup provider configured. Please connect a backup provider first.\n\n\
                Go to Settings > Backup and click 'Connect Provider' to set up your backup destination.".to_string()
            );
        }
    }

    // Check for metered connection
    let manager = backup_manager.0.lock().await;
    if manager.should_pause_for_metered()? {
        return Err("Backup paused: metered connection detected".to_string());
    }
    drop(manager);

    // Auto-detect photos that need backing up
    {
        let manager = backup_manager.0.lock().await;
        
        // Load all photos from the database
        let db = crate::database::Database::new()?;
        let photos = db.get_photos(&crate::database::PhotoFilters::default())?;
        let photo_paths: Vec<String> = photos.iter().map(|p| p.path.clone()).collect();
        
        if photo_paths.is_empty() {
            return Err("No photos found to backup. Please scan your photo directory first.".to_string());
        }
        
        // Detect which photos need backing up
        let added_count = manager.detect_changes(&photo_paths)?;
        
        if added_count == 0 {
            return Err("All photos are already backed up. No new photos to backup.".to_string());
        }
        
        eprintln!("Added {} photos to backup queue", added_count);
    }
    
    // Get encryption key if enabled
    let encryption_key = {
        let key_lock = encryption_key_state.0.lock().map_err(|e| e.to_string())?;
        key_lock.clone()
    }; // Drop key_lock

    // Start the worker
    {
        let worker = backup_worker.0.lock().map_err(|e| e.to_string())?;
        worker.start(
            app_handle,
            Arc::clone(&backup_manager.0),
            Arc::clone(&provider_state.0),
            encryption_key,
        )?;
    }

    Ok(())
}

/// Pause backup processing
#[tauri::command]
pub async fn pause_backup(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.pause_backup()
}

/// Get current backup status
#[tauri::command]
pub async fn get_backup_status(
    backup_manager: State<'_, BackupManagerState>,
) -> Result<BackupStatus, String> {
    let manager = backup_manager.0.lock().await;
    manager.get_status()
}

/// Add a photo to the backup queue
#[tauri::command]
pub async fn add_to_backup_queue(
    backup_manager: State<'_, BackupManagerState>,
    local_path: String,
    remote_path: String,
    size: u64,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.add_to_queue(local_path, remote_path, size)
}

/// Get the number of items in the backup queue
#[tauri::command]
pub async fn get_backup_queue_size(backup_manager: State<'_, BackupManagerState>) -> Result<usize, String> {
    let manager = backup_manager.0.lock().await;
    manager.queue_size()
}

/// Clear the backup queue
#[tauri::command]
pub async fn clear_backup_queue(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.clear_queue()
}

/// Check if a file needs to be backed up (new or modified)
#[tauri::command]
pub async fn needs_backup(
    backup_manager: State<'_, BackupManagerState>,
    file_path: String,
) -> Result<bool, String> {
    let manager = backup_manager.0.lock().await;
    manager.needs_backup(&file_path)
}

/// Detect new and modified photos and add them to the backup queue
/// Returns the number of photos added to the queue
#[tauri::command]
pub async fn detect_backup_changes(
    backup_manager: State<'_, BackupManagerState>,
    photo_paths: Vec<String>,
) -> Result<usize, String> {
    let manager = backup_manager.0.lock().await;
    manager.detect_changes(&photo_paths)
}

/// Load backup state from disk
#[tauri::command]
pub async fn load_backup_state(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.load_backup_state()
}

/// Save backup state to disk
#[tauri::command]
pub async fn save_backup_state(backup_manager: State<'_, BackupManagerState>) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    manager.save_backup_state()
}

/// Restore photos from cloud backup
///
/// # Arguments
/// * `remote_paths` - List of remote paths to restore
/// * `local_dir` - Local directory where files should be restored
///
/// # Returns
/// * `Ok(Vec<String>)` - List of local paths where files were restored
#[tauri::command]
pub async fn restore_photos(
    app_handle: AppHandle,
    backup_manager: State<'_, BackupManagerState>,
    remote_paths: Vec<String>,
    local_dir: String,
) -> Result<Vec<String>, String> {
    use std::path::PathBuf;
    
    let local_path = PathBuf::from(&local_dir);
    
    // Validate local directory path
    if local_dir.is_empty() {
        return Err("Local directory path cannot be empty".to_string());
    }
    
    // Emit progress start event
    app_handle
        .emit("restore-progress", serde_json::json!({
            "status": "started",
            "total": remote_paths.len(),
            "completed": 0
        }))
        .ok();
    
    // Call restore_photos without holding the lock across await
    let manager = backup_manager.0.lock().await;
    let result = manager.restore_photos(remote_paths.clone(), &local_path).await;
    drop(manager); // Explicitly drop the guard
    
    let app_handle_clone = app_handle.clone();
    
    match &result {
        Ok(restored_paths) => {
            // Emit completion event
            app_handle_clone
                .emit("restore-progress", serde_json::json!({
                    "status": "completed",
                    "total": remote_paths.len(),
                    "completed": restored_paths.len(),
                    "paths": restored_paths
                }))
                .ok();
        }
        Err(e) => {
            // Emit error event
            app_handle_clone
                .emit("restore-progress", serde_json::json!({
                    "status": "error",
                    "error": e
                }))
                .ok();
        }
    }
    
    result
}

/// List available backups from cloud storage
///
/// # Arguments
/// * `prefix` - Optional prefix to filter backups (e.g., "photos/")
///
/// # Returns
/// * `Ok(Vec<CloudFile>)` - List of available backup files
#[tauri::command]
pub async fn list_available_backups(
    backup_manager: State<'_, BackupManagerState>,
    prefix: String,
) -> Result<Vec<crate::backup_provider::CloudFile>, String> {
    // Get the manager and call list_available_backups directly
    let manager = backup_manager.0.lock().await;
    let result = manager.list_available_backups(&prefix).await;
    drop(manager); // Explicitly drop the guard
    result
}

/// Add a provider to the backup configuration
#[tauri::command]
pub async fn add_backup_provider(
    backup_manager: State<'_, BackupManagerState>,
    provider_type: BackupProviderType,
    is_primary: bool,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.add_provider(provider_type, is_primary);
    manager.set_config(config)?;
    manager.save_config()
}

/// Set a provider as the primary backup destination
#[tauri::command]
pub async fn set_primary_backup_provider(
    backup_manager: State<'_, BackupManagerState>,
    provider_type: BackupProviderType,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.set_primary_provider(&provider_type)?;
    manager.set_config(config)?;
    manager.save_config()
}

/// Enable or disable a backup provider
#[tauri::command]
pub async fn set_backup_provider_enabled(
    backup_manager: State<'_, BackupManagerState>,
    provider_type: BackupProviderType,
    enabled: bool,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.set_provider_enabled(&provider_type, enabled)?;
    manager.set_config(config)?;
    manager.save_config()
}

/// Get list of configured providers
#[tauri::command]
pub async fn get_backup_providers(
    backup_manager: State<'_, BackupManagerState>,
) -> Result<Vec<crate::backup_manager::ProviderConfig>, String> {
    let manager = backup_manager.0.lock().await;
    let config = manager.get_config()?;
    Ok(config.providers.clone())
}

/// Enable or disable automatic backup
#[tauri::command]
pub async fn set_auto_backup_enabled(
    backup_manager: State<'_, BackupManagerState>,
    enabled: bool,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.schedule.auto_backup = enabled;
    manager.set_config(config)?;
    manager.save_config()
}

/// Set automatic backup interval in hours
#[tauri::command]
pub async fn set_auto_backup_interval(
    backup_manager: State<'_, BackupManagerState>,
    interval_hours: u32,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.schedule.interval_hours = interval_hours;
    manager.set_config(config)?;
    manager.save_config()
}

/// Trigger automatic backup check - scans for new/modified photos and adds them to queue
#[tauri::command]
pub async fn trigger_auto_backup(
    app_handle: AppHandle,
    backup_manager: State<'_, BackupManagerState>,
    photo_paths: Vec<String>,
) -> Result<usize, String> {
    // Check if auto backup is enabled
    let manager = backup_manager.0.lock().await;
    let config = manager.get_config()?;
    
    if !config.schedule.auto_backup {
        return Err("Automatic backup is not enabled".to_string());
    }
    
    // Detect changes and add to queue
    let added = manager.detect_changes(&photo_paths)?;
    
    // Emit event to notify frontend
    app_handle
        .emit("auto-backup-triggered", serde_json::json!({
            "photos_added": added,
            "timestamp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        }))
        .ok();
    
    Ok(added)
}

/// Set maximum number of parallel uploads
#[tauri::command]
pub async fn set_max_parallel_uploads(
    backup_manager: State<'_, BackupManagerState>,
    max_parallel: usize,
) -> Result<(), String> {
    if max_parallel == 0 || max_parallel > 10 {
        return Err("Max parallel uploads must be between 1 and 10".to_string());
    }
    
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.max_parallel_uploads = max_parallel;
    manager.set_config(config)?;
    manager.save_config()
}

/// Enable or disable compression
#[tauri::command]
pub async fn set_compression_enabled(
    backup_manager: State<'_, BackupManagerState>,
    enabled: bool,
) -> Result<(), String> {
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.backup_scope.compress = enabled;
    manager.set_config(config)?;
    manager.save_config()
}

/// Set compression level (0-9)
#[tauri::command]
pub async fn set_compression_level(
    backup_manager: State<'_, BackupManagerState>,
    level: u32,
) -> Result<(), String> {
    if level > 9 {
        return Err("Compression level must be between 0 and 9".to_string());
    }
    
    let manager = backup_manager.0.lock().await;
    let mut config = manager.get_config()?;
    config.backup_scope.compression_level = level;
    manager.set_config(config)?;
    manager.save_config()
}
