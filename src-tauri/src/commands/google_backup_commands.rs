// Google Drive backup commands for testing
use crate::backup_manager_google::GoogleBackupManager;
use crate::backup_queue::BackupQueue;
use crate::google_drive_client::DriveFile;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{Emitter, State};
use tokio::sync::Mutex;

/// State for Google backup manager
pub struct GoogleBackupManagerState(pub Arc<Mutex<GoogleBackupManager>>);

/// State for backup queue
pub struct BackupQueueState(pub Arc<Mutex<BackupQueue>>);

/// Check if Google Drive backup is connected
#[tauri::command]
pub async fn is_backup_connected(
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<bool, String> {
    let manager = manager_state.0.lock().await;
    Ok(manager.is_connected().await)
}

/// Upload a single photo to Google Drive (for testing)
#[tauri::command]
pub async fn upload_photo_to_drive(
    photo_path: String,
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<String, String> {
    let manager = manager_state.0.lock().await;
    let path = PathBuf::from(photo_path);
    manager.upload_photo(&path).await
}

/// List all backed up photos
#[tauri::command]
pub async fn list_backup_files(
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<Vec<DriveFile>, String> {
    let manager = manager_state.0.lock().await;
    manager.list_backups().await
}

/// Add photo to backup queue
#[tauri::command]
pub async fn add_photo_to_backup_queue(
    photo_path: String,
    queue_state: State<'_, BackupQueueState>,
) -> Result<(), String> {
    let mut queue = queue_state.0.lock().await;
    let path = PathBuf::from(photo_path);
    queue.add_photo(path)
}

/// Add multiple photos to backup queue
#[tauri::command]
pub async fn add_photos_to_backup_queue(
    photo_paths: Vec<String>,
    queue_state: State<'_, BackupQueueState>,
) -> Result<usize, String> {
    let mut queue = queue_state.0.lock().await;
    let mut added = 0;

    for photo_path in photo_paths {
        let path = PathBuf::from(photo_path);
        if queue.add_photo(path).is_ok() {
            added += 1;
        }
    }

    Ok(added)
}

/// Get backup queue status
#[tauri::command]
pub async fn get_backup_queue_status(
    queue_state: State<'_, BackupQueueState>,
) -> Result<usize, String> {
    let queue = queue_state.0.lock().await;
    Ok(queue.size())
}

/// Process backup queue (upload next item)
#[tauri::command]
pub async fn process_backup_queue(
    manager_state: State<'_, GoogleBackupManagerState>,
    queue_state: State<'_, BackupQueueState>,
    window: tauri::Window,
) -> Result<Option<String>, String> {
    let mut queue = queue_state.0.lock().await;
    let manager = manager_state.0.lock().await;

    if let Some(item) = queue.next_item() {
        // Emit progress event
        let _ = window.emit("backup-progress", serde_json::json!({
            "current_file": item.filename,
            "queue_size": queue.size()
        }));

        let file_id = manager.upload_photo(&item.path).await?;
        
        // Emit completion event for this file
        let _ = window.emit("backup-file-complete", serde_json::json!({
            "filename": item.filename,
            "file_id": file_id
        }));

        Ok(Some(format!("Uploaded {} (ID: {})", item.filename, file_id)))
    } else {
        // Queue is empty
        let _ = window.emit("backup-queue-empty", serde_json::json!({}));
        Ok(None)
    }
}

/// Clear Google Drive backup queue
#[tauri::command]
pub async fn clear_google_backup_queue(
    queue_state: State<'_, BackupQueueState>,
) -> Result<(), String> {
    let mut queue = queue_state.0.lock().await;
    queue.clear();
    Ok(())
}

/// Get Google backup status (simplified for MVP)
#[tauri::command]
pub async fn get_google_backup_status(
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<serde_json::Value, String> {
    let manager = manager_state.0.lock().await;
    
    // For MVP, return simple status based on connection
    if manager.is_connected().await {
        Ok(serde_json::json!({ "Idle": null }))
    } else {
        Ok(serde_json::json!({ "Error": "Not connected to Google Drive" }))
    }
}

/// Get Google backup queue size
#[tauri::command]
pub async fn get_google_backup_queue_size(
    queue_state: State<'_, BackupQueueState>,
) -> Result<usize, String> {
    let queue = queue_state.0.lock().await;
    Ok(queue.size())
}

/// Start Google backup (simplified for MVP)
#[tauri::command]
pub async fn start_google_backup(
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<(), String> {
    let manager = manager_state.0.lock().await;
    
    if !manager.is_connected().await {
        return Err("Google Drive not connected".to_string());
    }
    
    // For MVP, just return success
    // In full implementation, this would start the backup worker
    Ok(())
}

/// Pause Google backup (simplified for MVP)
#[tauri::command]
pub async fn pause_google_backup() -> Result<(), String> {
    // For MVP, just return success
    // In full implementation, this would pause the backup worker
    Ok(())
}

/// Resume Google backup (simplified for MVP)
#[tauri::command]
pub async fn resume_google_backup() -> Result<(), String> {
    // For MVP, just return success
    // In full implementation, this would resume the backup worker
    Ok(())
}

/// Download a photo from backup
#[tauri::command]
pub async fn download_backup_photo(
    file_id: String,
    local_path: String,
    manager_state: State<'_, GoogleBackupManagerState>,
) -> Result<(), String> {
    let manager = manager_state.0.lock().await;
    let path = PathBuf::from(local_path);
    manager.download_photo(&file_id, &path).await
}

/// Process entire backup queue automatically
#[tauri::command]
pub async fn process_entire_backup_queue(
    manager_state: State<'_, GoogleBackupManagerState>,
    queue_state: State<'_, BackupQueueState>,
    window: tauri::Window,
) -> Result<String, String> {
    let manager = manager_state.0.lock().await;
    let mut queue = queue_state.0.lock().await;

    if !manager.is_connected().await {
        return Err("Google Drive not connected".to_string());
    }

    let total_items = queue.size();
    if total_items == 0 {
        return Ok("No items in queue".to_string());
    }

    let mut processed = 0;
    let mut errors = Vec::new();

    // Emit start event
    let _ = window.emit("backup-started", serde_json::json!({
        "total_files": total_items
    }));

    while let Some(item) = queue.next_item() {
        // Emit progress
        let _ = window.emit("backup-progress", serde_json::json!({
            "current_file": item.filename,
            "completed_files": processed,
            "total_files": total_items,
            "progress_percent": (processed as f64 / total_items as f64 * 100.0) as u32
        }));

        match manager.upload_photo(&item.path).await {
            Ok(file_id) => {
                processed += 1;
                let _ = window.emit("backup-file-complete", serde_json::json!({
                    "filename": item.filename,
                    "file_id": file_id
                }));
            }
            Err(e) => {
                errors.push(format!("{}: {}", item.filename, e));
                let _ = window.emit("backup-file-error", serde_json::json!({
                    "filename": item.filename,
                    "error": e
                }));
            }
        }
    }

    // Emit completion event
    let _ = window.emit("backup-complete", serde_json::json!({
        "processed_files": processed,
        "total_files": total_items,
        "errors": errors.len()
    }));

    if errors.is_empty() {
        Ok(format!("Successfully backed up {} photos", processed))
    } else {
        Ok(format!("Backed up {} photos with {} errors: {}", processed, errors.len(), errors.join(", ")))
    }
}