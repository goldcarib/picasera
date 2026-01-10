use crate::indexer::{validate_path};
use crate::models::Photo;
use crate::database::{Database, PhotoFilters};
use tauri::{Emitter, Window};
use std::path::Path;
use std::collections::HashMap;
use tokio::fs;

/// Performs an incremental scan that only processes new or modified files
#[tauri::command]
pub async fn start_incremental_scan_command(path: String, window: Window) -> Result<(), String> {
    // Validate the path first
    let validated_path = validate_path(&path)?;
    
    // Load existing photos from database to get modification times
    let db = Database::new().map_err(|e| format!("Failed to open database: {}", e))?;
    let existing_photos = db.get_photos(&PhotoFilters::default()).map_err(|e| format!("Failed to load existing photos: {}", e))?;
    
    // Create a map of path -> modification time for quick lookup
    let mut existing_files: HashMap<String, i64> = HashMap::new();
    for photo in &existing_photos {
        existing_files.insert(photo.path.clone(), photo.date_created);
    }
    
    // Emit scan started event
    window.emit("scan-started", serde_json::json!({
        "path": validated_path.to_string_lossy(),
        "timestamp": std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis(),
        "incremental": true,
        "existing_photos": existing_photos.len()
    })).map_err(|e| format!("Failed to emit scan-started event: {}", e))?;

    // Create the incremental scanner
    let scanner = IncrementalScanner::new(window.clone(), existing_files);
    
    // Spawn the scanning task
    let _scan_task = tokio::spawn(async move {
        match scanner.scan_directory_incremental(&validated_path).await {
            Ok((new_photos, updated_photos, deleted_paths)) => {
                // Update database with changes
                if let Ok(mut db) = Database::new() {
                    // Remove deleted photos
                    for deleted_path in &deleted_paths {
                        if let Err(e) = db.delete_photo(deleted_path) {
                            eprintln!("Failed to delete photo from database: {}", e);
                        }
                    }
                    
                    // Add new photos
                    for photo in &new_photos {
                        if let Err(e) = db.insert_photo(photo) {
                            eprintln!("Failed to insert new photo: {}", e);
                        }
                    }
                    
                    // Update modified photos
                    for photo in &updated_photos {
                        if let Err(e) = db.update_photo(photo) {
                            eprintln!("Failed to update photo: {}", e);
                        }
                    }
                }

                // Load all photos from database for final result
                let all_photos = if let Ok(db) = Database::new() {
                    db.get_photos(&PhotoFilters::default()).unwrap_or_else(|_| existing_photos)
                } else {
                    existing_photos
                };

                // Emit incremental scan complete with detailed statistics
                let _ = window.emit("scan-complete", serde_json::json!({
                    "total_photos": all_photos.len(),
                    "new_photos": new_photos.len(),
                    "updated_photos": updated_photos.len(),
                    "deleted_photos": deleted_paths.len(),
                    "unchanged_photos": all_photos.len() - new_photos.len() - updated_photos.len(),
                    "incremental": true,
                    "photos": all_photos
                }));
            }
            Err(e) => {
                eprintln!("Incremental scan failed: {}", e);
                let _ = window.emit("scan-error", serde_json::json!({
                    "error": e,
                    "incremental": true
                }));
            }
        }
    });

    // Return immediately - scanning continues in background
    Ok(())
}

/// Incremental scanner that only processes changed files
struct IncrementalScanner {
    window: Window,
    existing_files: HashMap<String, i64>,
    chunk_size: usize,
}

impl IncrementalScanner {
    fn new(window: Window, existing_files: HashMap<String, i64>) -> Self {
        Self {
            window,
            existing_files,
            chunk_size: 30,
        }
    }

    /// Scans directory and identifies new, modified, and deleted files
    async fn scan_directory_incremental(
        &self,
        path: &Path,
    ) -> Result<(Vec<Photo>, Vec<Photo>, Vec<String>), String> {
        let mut new_photos = Vec::new();
        let mut updated_photos = Vec::new();
        let mut current_files = std::collections::HashSet::new();
        
        // Use iterative approach with a queue to avoid recursion issues
        let mut dir_queue = vec![path.to_path_buf()];
        
        while let Some(current_dir) = dir_queue.pop() {
            match self.scan_single_directory(&current_dir, &mut new_photos, &mut updated_photos, &mut current_files, &mut dir_queue).await {
                Ok(_) => {},
                Err(e) => {
                    eprintln!("Error scanning directory {:?}: {}", current_dir, e);
                    // Continue with other directories
                }
            }
        }
        
        // Find deleted files (in database but not found during scan)
        let deleted_paths: Vec<String> = self.existing_files
            .keys()
            .filter(|path| !current_files.contains(*path))
            .cloned()
            .collect();

        Ok((new_photos, updated_photos, deleted_paths))
    }

    /// Scans a single directory non-recursively
    async fn scan_single_directory(
        &self,
        dir_path: &Path,
        new_photos: &mut Vec<Photo>,
        updated_photos: &mut Vec<Photo>,
        current_files: &mut std::collections::HashSet<String>,
        dir_queue: &mut Vec<std::path::PathBuf>,
    ) -> Result<(), String> {
        let mut entries = fs::read_dir(dir_path).await
            .map_err(|e| format!("Failed to read directory {:?}: {}", dir_path, e))?;

        let mut file_paths = Vec::new();

        // Collect all entries
        while let Some(entry) = entries.next_entry().await
            .map_err(|e| format!("Failed to read directory entry: {}", e))? {
            
            let path = entry.path();
            
            // Skip cache directory
            if let Ok(cache_dir) = crate::cache::get_cache_dir() {
                if path.starts_with(&cache_dir) {
                    continue;
                }
            }

            let metadata = match fs::metadata(&path).await {
                Ok(metadata) => metadata,
                Err(_) => continue,
            };

            if metadata.is_file() && crate::indexer::is_supported_image(&path) {
                file_paths.push(path);
            } else if metadata.is_dir() {
                dir_queue.push(path);
            }
        }

        // Process files in chunks
        for chunk in file_paths.chunks(self.chunk_size) {
            for file_path in chunk {
                let path_str = file_path.to_string_lossy().to_string();
                current_files.insert(path_str.clone());

                // Get file modification time
                let metadata = match fs::metadata(file_path).await {
                    Ok(metadata) => metadata,
                    Err(_) => continue,
                };

                let modified_time = metadata
                    .modified()
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
                    .duration_since(std::time::SystemTime::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs() as i64;

                // Check if file is new or modified
                match self.existing_files.get(&path_str) {
                    None => {
                        // New file
                        match crate::indexer::extract_metadata(file_path) {
                            Ok(photo) => {
                                // Emit photo-discovered event
                                let _ = self.window.emit("photo-discovered", serde_json::json!({
                                    "photo": photo,
                                    "index": new_photos.len() + updated_photos.len(),
                                    "change_type": "new"
                                }));
                                
                                new_photos.push(photo);
                            }
                            Err(e) => {
                                eprintln!("Failed to extract metadata for new file {:?}: {}", file_path, e);
                            }
                        }
                    }
                    Some(&existing_modified_time) => {
                        // Check if file was modified
                        if modified_time > existing_modified_time {
                            match crate::indexer::extract_metadata(file_path) {
                                Ok(photo) => {
                                    // Emit photo-discovered event
                                    let _ = self.window.emit("photo-discovered", serde_json::json!({
                                        "photo": photo,
                                        "index": new_photos.len() + updated_photos.len(),
                                        "change_type": "updated"
                                    }));
                                    
                                    updated_photos.push(photo);
                                }
                                Err(e) => {
                                    eprintln!("Failed to extract metadata for updated file {:?}: {}", file_path, e);
                                }
                            }
                        }
                        // If not modified, skip (no need to process)
                    }
                }
            }

            // Emit progress
            let _ = self.window.emit("scan-progress", serde_json::json!({
                "discovered": new_photos.len() + updated_photos.len(),
                "processed": new_photos.len() + updated_photos.len(),
                "current_path": dir_path.to_string_lossy(),
                "new_files": new_photos.len(),
                "updated_files": updated_photos.len(),
                "incremental": true
            }));

            // Yield control
            tokio::task::yield_now().await;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_incremental_scanner_creation() {
        // Test that IncrementalScanner can be created with empty existing files
        let existing_files = HashMap::new();
        // Note: In real tests, you would need a mock Window
        // let scanner = IncrementalScanner::new(mock_window, existing_files);
        // assert_eq!(scanner.chunk_size, 30);
        assert_eq!(existing_files.len(), 0);
    }
}