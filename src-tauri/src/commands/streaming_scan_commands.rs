use crate::indexer::{validate_path, AsyncStreamingScanner};
use tauri::{Emitter, Window};
use std::sync::Mutex;
use tokio::task::AbortHandle;

/// Global state to track active scan operations
static ACTIVE_SCAN: Mutex<Option<AbortHandle>> = Mutex::new(None);

/// Starts an async streaming scan that returns immediately and emits events
/// This replaces the blocking scan_directory_command
#[tauri::command]
pub async fn start_scan_command(path: String, window: Window) -> Result<(), String> {
    // Validate the path first
    let validated_path = validate_path(&path)?;
    
    // Cancel any existing scan
    cancel_scan_command().await?;
    
    // Create the async scanner
    let scanner = AsyncStreamingScanner::new(window.clone())
        .with_chunk_size(30); // Use 30 files per chunk for good balance
    
    // Spawn the scanning task
    let scan_task = tokio::spawn(async move {
        match scanner.scan_directory_streaming(&validated_path).await {
            Ok(photos) => {
                // Save photos to database
                if let Err(e) = crate::repository::save_index(&photos) {
                    eprintln!("Failed to save photos to database: {}", e);
                    let _ = window.emit("scan-error", serde_json::json!({
                        "error": format!("Failed to save photos: {}", e)
                    }));
                    return;
                }

                // Load existing ratings and tags from database
                let mut updated_photos = photos;
                if let Ok(db) = crate::database::Database::new() {
                    for photo in &mut updated_photos {
                        if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
                            photo.rating = existing_photo.rating;
                            photo.tags = existing_photo.tags;
                        }
                    }
                }

                // Emit final scan complete with all photos
                let _ = window.emit("scan-complete", serde_json::json!({
                    "total_photos": updated_photos.len(),
                    "photos": updated_photos
                }));

                // Start background color extraction
                tokio::spawn(async move {
                    crate::commands::color_commands::auto_start_color_extraction(updated_photos, window).await;
                });
            }
            Err(e) => {
                eprintln!("Scan failed: {}", e);
                let _ = window.emit("scan-error", serde_json::json!({
                    "error": e
                }));
            }
        }
    });

    // Store the abort handle
    {
        let mut active_scan = ACTIVE_SCAN.lock().unwrap();
        *active_scan = Some(scan_task.abort_handle());
    }

    // Return immediately - scanning continues in background
    Ok(())
}

/// Cancels the currently running scan operation
#[tauri::command]
pub async fn cancel_scan_command() -> Result<(), String> {
    let abort_handle = {
        let mut active_scan = ACTIVE_SCAN.lock().unwrap();
        active_scan.take()
    };

    if let Some(handle) = abort_handle {
        handle.abort();
        
        // Give the task a moment to clean up
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // Note: We don't emit scan-cancelled here because the Window is not available
        // The frontend should handle the cancellation by listening for task completion
        eprintln!("Scan operation cancelled");
    }

    Ok(())
}

/// Gets the status of the current scan operation
#[tauri::command]
pub fn get_scan_status() -> Result<bool, String> {
    let active_scan = ACTIVE_SCAN.lock().unwrap();
    Ok(active_scan.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cancel_scan_command() {
        // Test that cancel_scan_command doesn't fail when no scan is active
        let result = cancel_scan_command().await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_get_scan_status() {
        // Test that get_scan_status returns false when no scan is active
        let result = get_scan_status();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }
}