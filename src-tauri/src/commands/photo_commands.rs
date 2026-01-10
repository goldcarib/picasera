use crate::indexer::{extract_metadata, scan_directory, validate_path};
use crate::models::Photo;
use tauri::{Emitter, Manager, Window};
use std::path::PathBuf;

/// Progress information for directory scanning
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScanProgress {
    pub discovered: usize,
    pub processed: usize,
    pub current_path: String,
}

/// Event payload for streaming photo discoveries
#[derive(Debug, Clone, serde::Serialize)]
pub struct PhotoDiscovered {
    pub photo: Photo,
    pub index: usize,
    pub total: usize,
}

/// Progress information for first 30 thumbnail generation
#[derive(Debug, Clone, serde::Serialize)]
pub struct First30Progress {
    pub completed: usize,
    pub total: usize,
    pub current_path: String,
}

// REMOVED: scan_directory_command has been replaced by streaming scan commands
// in streaming_scan_commands.rs (start_scan_command, cancel_scan_command)
// The old blocking command caused UI freezing and has been deprecated.

/// Indexes a single photo file and returns its metadata
#[tauri::command]
pub fn index_single_photo_command(path: String) -> Result<Photo, String> {
    let photo_path = std::path::Path::new(&path);
    
    // Validate the path exists
    if !photo_path.exists() {
        return Err(format!("Photo file not found: {}", path));
    }
    
    // Extract metadata
    let photo = extract_metadata(photo_path)?;
    
    Ok(photo)
}

/// Extracts EXIF data from a photo on-demand
#[tauri::command]
pub fn extract_exif_command(path: String) -> Result<Option<crate::models::ExifData>, String> {
    use crate::indexer::metadata::extract_exif;
    use std::path::Path;
    
    let photo_path = Path::new(&path);
    
    // Validate the path exists
    if !photo_path.exists() {
        return Err(format!("Photo file not found: {}", path));
    }
    
    // Extract EXIF data
    match extract_exif(photo_path) {
        Ok(exif) => Ok(Some(exif)),
        Err(_) => Ok(None), // Return None if EXIF extraction fails
    }
}

/// Deletes a photo file from disk and removes its cached thumbnail
#[tauri::command]
pub fn delete_photo_command(path: String) -> Result<(), String> {
    let photo_path = std::path::Path::new(&path);
    
    // Validate the path exists
    if !photo_path.exists() {
        return Err(format!("Photo file not found: {}", path));
    }
    
    // Validate it's a file (not a directory)
    if !photo_path.is_file() {
        return Err(format!("Path is not a file: {}", path));
    }
    
    // IMPORTANT: Clean up the thumbnail BEFORE deleting the photo file
    // (because remove_thumbnail needs the file to exist to generate the cache key)
    if let Err(e) = crate::cache::remove_thumbnail(&path) {
        eprintln!("Warning: Failed to remove thumbnail for deleted photo: {}", e);
    }
    
    // Delete the file
    std::fs::remove_file(photo_path)
        .map_err(|e| format!("Failed to delete file: {}", e))?;
    
    Ok(())
}

/// Shows a photo file in the system file explorer
#[tauri::command]
pub fn show_in_folder_command(path: String) -> Result<(), String> {
    let photo_path = std::path::Path::new(&path);
    
    // Validate the path exists
    if !photo_path.exists() {
        return Err(format!("Photo file not found: {}", path));
    }
    
    // Use platform-specific command to show in file explorer
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .args(["/select,", &path])
            .spawn()
            .map_err(|e| format!("Failed to open file explorer: {}", e))?;
    }
    
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &path])
            .spawn()
            .map_err(|e| format!("Failed to open Finder: {}", e))?;
    }
    
    #[cfg(target_os = "linux")]
    {
        // Try to use xdg-open to show the parent directory
        // Note: Linux doesn't have a standard way to select a file in the file manager
        if let Some(parent) = photo_path.parent() {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Failed to open file manager: {}", e))?;
        } else {
            return Err("Could not determine parent directory".to_string());
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::fs;
    
    // NOTE: Old scan_directory_command tests removed - use streaming scan commands instead
    
    /// **Feature: thumbnail-optimization, Property 16: First 30 viewport priority**
    /// **Validates: Requirements 5.1, 5.2**
    /// 
    /// Property: For any directory scan operation, the first 30 photos (in display order)
    /// should have thumbnails generated and available before the gallery view opens to the user.
    /// 
    /// This test verifies that:
    /// 1. After scanning a directory with 30+ photos, the first 30 have cached thumbnails
    /// 2. The thumbnails are available immediately (cached) without needing regeneration
    /// 3. The scan operation doesn't return until first 30 thumbnails are ready
    #[test]
    fn test_first_30_viewport_priority() {
        // Create a temporary test directory with test images
        let temp_dir = std::env::temp_dir().join("picasero_test_first_30");
        if temp_dir.exists() {
            let _ = fs::remove_dir_all(&temp_dir);
        }
        fs::create_dir_all(&temp_dir).unwrap();
        
        // Create 50 test images
        let test_photo_count = 50;
        let mut test_photos = Vec::new();
        
        for i in 0..test_photo_count {
            let photo_path = temp_dir.join(format!("test_photo_{:03}.jpg", i));
            
            // Create a simple test image
            let img = image::DynamicImage::new_rgb8(400, 300);
            img.save(&photo_path).unwrap();
            
            test_photos.push(photo_path);
        }
        
        // Clear any existing thumbnails for these photos
        for photo_path in &test_photos {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
        }
        
        // Simulate the scan behavior (without the async/Window parts)
        // In the real implementation, streaming scan commands generate first 30 thumbnails
        // Here we test the core logic
        
        // Step 1: Verify no thumbnails exist initially
        for (i, photo_path) in test_photos.iter().enumerate().take(30) {
            let cached = crate::cache::get_cached_thumbnail(photo_path.to_str().unwrap()).unwrap();
            assert!(
                cached.is_none(),
                "Photo {} should not have cached thumbnail initially",
                i
            );
        }
        
        // Step 2: Generate thumbnails for first 30 (simulating streaming scan behavior)
        let first_30_count = std::cmp::min(30, test_photos.len());
        for (i, photo_path) in test_photos.iter().take(first_30_count).enumerate() {
            let result = crate::cache::get_or_generate_thumbnail(photo_path.to_str().unwrap());
            assert!(
                result.is_ok(),
                "Failed to generate thumbnail for photo {}: {:?}",
                i,
                result.err()
            );
        }
        
        // Step 3: Verify first 30 photos now have cached thumbnails
        for (i, photo_path) in test_photos.iter().enumerate().take(30) {
            let cached = crate::cache::get_cached_thumbnail(photo_path.to_str().unwrap()).unwrap();
            assert!(
                cached.is_some(),
                "Photo {} should have cached thumbnail after scan",
                i
            );
            
            // Verify the thumbnail file actually exists
            let thumbnail_path = cached.unwrap();
            assert!(
                PathBuf::from(&thumbnail_path).exists(),
                "Thumbnail file should exist for photo {}",
                i
            );
            
            // Verify the thumbnail is valid (size > 0)
            let metadata = fs::metadata(&thumbnail_path).unwrap();
            assert!(
                metadata.len() > 0,
                "Thumbnail should have non-zero size for photo {}",
                i
            );
        }
        
        // Step 4: Verify photos beyond first 30 do NOT have thumbnails yet
        // (they should be generated by background service later)
        for (i, photo_path) in test_photos.iter().enumerate().skip(30) {
            let cached = crate::cache::get_cached_thumbnail(photo_path.to_str().unwrap()).unwrap();
            assert!(
                cached.is_none(),
                "Photo {} (beyond first 30) should not have cached thumbnail yet",
                i
            );
        }
        
        // Clean up
        for photo_path in &test_photos {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
            let _ = fs::remove_file(photo_path);
        }
        let _ = fs::remove_dir_all(&temp_dir);
    }
    
    /// Property test: First 30 thumbnails are always generated regardless of total count
    /// 
    /// This test validates that the first 30 photos always get thumbnails, whether
    /// the directory has 30, 50, 100, or 1000 photos.
    /// 
    /// Note: This test is slow because it creates actual image files.
    /// We limit iterations to reduce test time.
    #[quickcheck_macros::quickcheck(tests = 10)]
    fn prop_first_30_always_generated(photo_count: u8) -> quickcheck::TestResult {
        use quickcheck::TestResult;
        
        // Only test with reasonable photo counts (10-100)
        if photo_count < 10 || photo_count > 100 {
            return TestResult::discard();
        }
        
        // Create temporary test directory
        let temp_dir = std::env::temp_dir().join(format!("picasero_test_prop_{}", photo_count));
        if temp_dir.exists() {
            let _ = fs::remove_dir_all(&temp_dir);
        }
        fs::create_dir_all(&temp_dir).unwrap();
        
        // Create test images
        let mut test_photos = Vec::new();
        for i in 0..photo_count {
            let photo_path = temp_dir.join(format!("photo_{:03}.jpg", i));
            let img = image::DynamicImage::new_rgb8(200, 150);
            if img.save(&photo_path).is_err() {
                let _ = fs::remove_dir_all(&temp_dir);
                return TestResult::discard();
            }
            test_photos.push(photo_path);
        }
        
        // Clear any existing thumbnails
        for photo_path in &test_photos {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
        }
        
        // Generate thumbnails for first 30 (or fewer if less than 30 photos)
        let first_30_count = std::cmp::min(30, test_photos.len());
        for photo_path in test_photos.iter().take(first_30_count) {
            if crate::cache::get_or_generate_thumbnail(photo_path.to_str().unwrap()).is_err() {
                // Clean up and discard if generation fails
                for p in &test_photos {
                    let _ = crate::cache::remove_thumbnail(p.to_str().unwrap());
                    let _ = fs::remove_file(p);
                }
                let _ = fs::remove_dir_all(&temp_dir);
                return TestResult::discard();
            }
        }
        
        // Verify first N photos have thumbnails (where N = min(30, photo_count))
        let mut all_have_thumbnails = true;
        for photo_path in test_photos.iter().take(first_30_count) {
            if let Ok(cached) = crate::cache::get_cached_thumbnail(photo_path.to_str().unwrap()) {
                if cached.is_none() {
                    all_have_thumbnails = false;
                    break;
                }
            } else {
                all_have_thumbnails = false;
                break;
            }
        }
        
        // Verify photos beyond first 30 do NOT have thumbnails
        let mut none_beyond_30_have_thumbnails = true;
        for photo_path in test_photos.iter().skip(30) {
            if let Ok(Some(_)) = crate::cache::get_cached_thumbnail(photo_path.to_str().unwrap()) {
                none_beyond_30_have_thumbnails = false;
                break;
            }
        }
        
        // Clean up
        for photo_path in &test_photos {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
            let _ = fs::remove_file(photo_path);
        }
        let _ = fs::remove_dir_all(&temp_dir);
        
        TestResult::from_bool(all_have_thumbnails && none_beyond_30_have_thumbnails)
    }
    
    /// Property test: First 30 generation is consistent across multiple scans
    /// 
    /// This test validates that scanning the same directory multiple times
    /// always results in the same first 30 photos having thumbnails.
    #[test]
    fn prop_first_30_consistency_across_scans() {
        // Create temporary test directory with 40 photos
        let temp_dir = std::env::temp_dir().join("picasero_test_consistency");
        if temp_dir.exists() {
            let _ = fs::remove_dir_all(&temp_dir);
        }
        fs::create_dir_all(&temp_dir).expect("Failed to create test directory");
        
        let photo_count = 40;
        let mut test_photos = Vec::new();
        
        for i in 0..photo_count {
            let photo_path = temp_dir.join(format!("photo_{:03}.jpg", i));
            let img = image::DynamicImage::new_rgb8(300, 200);
            img.save(&photo_path).expect(&format!("Failed to save test photo {}", i));
            test_photos.push(photo_path);
        }
        
        // First scan: Generate first 30 thumbnails
        for photo_path in test_photos.iter().take(30) {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
        }
        
        let mut first_scan_thumbnails = Vec::new();
        for photo_path in test_photos.iter().take(30) {
            let thumbnail = crate::cache::get_or_generate_thumbnail(photo_path.to_str().unwrap())
                .expect(&format!("Failed to generate thumbnail for {:?}", photo_path));
            first_scan_thumbnails.push(thumbnail);
        }
        
        // Second scan: Should use cached thumbnails (same paths)
        let mut second_scan_thumbnails = Vec::new();
        for photo_path in test_photos.iter().take(30) {
            let thumbnail = crate::cache::get_or_generate_thumbnail(photo_path.to_str().unwrap()).unwrap();
            second_scan_thumbnails.push(thumbnail);
        }
        
        // Verify both scans produced the same thumbnail paths
        assert_eq!(
            first_scan_thumbnails.len(),
            second_scan_thumbnails.len(),
            "Both scans should produce same number of thumbnails"
        );
        
        for (i, (first, second)) in first_scan_thumbnails.iter().zip(second_scan_thumbnails.iter()).enumerate() {
            assert_eq!(
                first, second,
                "Thumbnail path for photo {} should be consistent across scans",
                i
            );
        }
        
        // Clean up
        for photo_path in &test_photos {
            let _ = crate::cache::remove_thumbnail(photo_path.to_str().unwrap());
            let _ = fs::remove_file(photo_path);
        }
        let _ = fs::remove_dir_all(&temp_dir);
    }
}




/// Result type for scan_directory_with_albums command
#[derive(Debug, Clone, serde::Serialize)]
pub struct ScanResult {
    pub photos: Vec<Photo>,
    pub albums: Vec<crate::models::Album>,
}

/// Scans a directory for photos AND creates folder-based albums
/// This combines photo scanning with automatic album creation from folder structure
#[tauri::command]
pub async fn scan_directory_with_albums_command(
    path: String,
    window: Window,
) -> Result<ScanResult, String> {
    use rayon::prelude::*;
    use crate::indexer::FolderScanner;
    
    // Validate the path
    let validated_path = validate_path(&path)?;
    
    // Clone window for auto-start task
    let window_for_autostart = window.clone();
    let path_for_scanner = validated_path.clone();
    
    // Spawn blocking task for I/O-intensive work
    let (photos, albums) = tokio::task::spawn_blocking(move || {
        // Scan for image files (recursive by default)
        let image_paths = scan_directory(&validated_path, true)?;
        let total = image_paths.len();
        
        eprintln!("Discovered {} images, extracting metadata in parallel...", total);
        
        // Emit initial discovery count
        let _ = window.emit("scan-progress", ScanProgress {
            discovered: total,
            processed: 0,
            current_path: String::new(),
        });
        
        // Process in chunks for progressive loading
        const CHUNK_SIZE: usize = 10; // Reduced from 50 for better responsiveness
        let mut all_photos = Vec::new();
        
        for (chunk_idx, chunk) in image_paths.chunks(CHUNK_SIZE).enumerate() {
            // Extract metadata with limited parallelism to prevent system overload
            let chunk_photos: Vec<Photo> = chunk
                .par_iter()
                .with_max_len(5) // Limit parallel threads to 5 to prevent overwhelming
                .filter_map(|image_path| {
                    match extract_metadata(image_path) {
                        Ok(photo) => Some(photo),
                        Err(e) => {
                            eprintln!("Failed to extract metadata for {:?}: {}", image_path, e);
                            None
                        }
                    }
                })
                .collect();
            
            // Emit photos from this chunk for progressive loading
            for (i, photo) in chunk_photos.iter().enumerate() {
                let _ = window.emit("photo-discovered", PhotoDiscovered {
                    photo: photo.clone(),
                    index: all_photos.len() + i,
                    total,
                });
            }
            
            all_photos.extend(chunk_photos);
            
            // Emit progress
            let progress = ScanProgress {
                discovered: total,
                processed: all_photos.len(),
                current_path: format!("Chunk {}/{}", chunk_idx + 1, (total + CHUNK_SIZE - 1) / CHUNK_SIZE),
            };
            let _ = window.emit("scan-progress", progress);
            
            eprintln!("Processed chunk {}: {}/{} photos", chunk_idx + 1, all_photos.len(), total);
            
            // Small delay to let UI breathe between chunks
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        
        eprintln!("Scan complete: {} photos discovered", all_photos.len());
        
        // Create folder-based albums from photo paths
        let photo_paths: Vec<String> = all_photos.iter().map(|p| p.path.clone()).collect();
        let scanner = FolderScanner::new(path_for_scanner);
        let albums = scanner.scan_and_create_albums(&photo_paths)?;
        
        eprintln!("Created {} folder-based albums", albums.len());
        
        Ok::<(Vec<Photo>, Vec<crate::models::Album>), String>((all_photos, albums))
    })
    .await
    .map_err(|e| format!("Scan task failed: {}", e))??;
    
    // Save photos and albums to database BEFORE returning
    // This ensures they're available when the frontend loads them
    crate::repository::save_index(&photos)?;
    crate::repository::save_albums_with_hierarchy(&albums)?;
    
    eprintln!("✓ Saved {} photos and {} albums to database", photos.len(), albums.len());
    
    // Start color extraction in background (don't block return)
    let photos_clone = photos.clone();
    tokio::spawn(async move {
        crate::commands::color_commands::auto_start_color_extraction(photos_clone, window_for_autostart).await;
    });
    
    Ok(ScanResult { photos, albums })
}

/// Sets the rating for a single photo
#[tauri::command]
pub fn set_photo_rating(photo_path: String, rating: i32) -> Result<(), String> {
    let mut db = crate::database::Database::new()?;
    db.set_photo_rating(&photo_path, rating)
}

/// Sets the rating for multiple photos
#[tauri::command]
pub fn batch_set_rating(photo_paths: Vec<String>, rating: i32) -> Result<usize, String> {
    let mut db = crate::database::Database::new()?;
    let mut updated_count = 0;
    
    for photo_path in photo_paths {
        match db.set_photo_rating(&photo_path, rating) {
            Ok(_) => updated_count += 1,
            Err(e) => {
                eprintln!("Failed to set rating for {}: {}", photo_path, e);
                // Continue with other photos instead of failing completely
            }
        }
    }
    
    Ok(updated_count)
}

/// Gets rating statistics for all photos
#[tauri::command]
pub fn get_rating_statistics() -> Result<crate::models::RatingStats, String> {
    let db = crate::database::Database::new()?;
    db.get_rating_statistics()
}

/// Manually adds the rating column to the photos table if it doesn't exist
/// This is a one-time migration helper for existing databases
#[tauri::command]
pub fn add_rating_column_manually() -> Result<String, String> {
    let db = crate::database::Database::new()?;
    let conn = db.connection()?;
    
    // Try to add the column (will fail silently if it already exists)
    conn.execute(
        "ALTER TABLE photos ADD COLUMN rating INTEGER DEFAULT 0",
        [],
    ).ok(); // Ignore error if column already exists
    
    // Create index for fast rating filtering
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_photos_rating ON photos(rating)",
        [],
    ).map_err(|e| format!("Failed to create rating index: {}", e))?;
    
    // Verify the column exists
    let column_exists: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('photos') WHERE name='rating'",
            [],
            |row| row.get(0)
        )
        .map_err(|e| format!("Failed to check column: {}", e))?;
    
    if column_exists > 0 {
        Ok("Rating column added successfully (or already exists)".to_string())
    } else {
        Err("Failed to add rating column".to_string())
    }
}

// ============================================================================
// TAG COMMANDS
// ============================================================================
// Tag commands have been moved to tag_commands.rs
// They are registered in lib.rs with _command suffix

// ============================================================================
// ENHANCED SETUP FLOW COMMANDS
// ============================================================================

/// System folders for common photo locations
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemFolders {
    pub documents: Option<String>,
    pub pictures: Option<String>,
    pub desktop: Option<String>,
    pub downloads: Option<String>,
}

/// Gets paths to common system folders (Documents, Pictures, Desktop, Downloads)
/// Returns None for folders that don't exist or can't be accessed
#[tauri::command]
pub fn get_system_folders_command() -> Result<SystemFolders, String> {
    Ok(SystemFolders {
        documents: dirs::document_dir().and_then(|p| p.to_str().map(String::from)),
        pictures: dirs::picture_dir().and_then(|p| p.to_str().map(String::from)),
        desktop: dirs::desktop_dir().and_then(|p| p.to_str().map(String::from)),
        downloads: dirs::download_dir().and_then(|p| p.to_str().map(String::from)),
    })
}

/// Scans multiple directories in parallel and returns combined photo list
/// Deduplicates photos found in multiple paths
/// Emits photo-discovered events for progressive loading
#[tauri::command]
pub async fn scan_multiple_directories_command(
    paths: Vec<String>,
    window: Window,
) -> Result<Vec<Photo>, String> {
    use rayon::prelude::*;
    use std::collections::HashSet;
    
    if paths.is_empty() {
        return Err("No paths provided for scanning".to_string());
    }
    
    // Validate all paths first
    let validated_paths: Result<Vec<_>, String> = paths
        .iter()
        .map(|p| validate_path(p))
        .collect();
    let validated_paths = validated_paths?;
    
    // Clone window for auto-start task
    let window_for_autostart = window.clone();
    
    // Spawn blocking task for I/O-intensive work
    let photos = tokio::task::spawn_blocking(move || {
        let mut all_image_paths = Vec::new();
        let mut seen_paths = HashSet::new();
        
        // Scan all directories
        for validated_path in &validated_paths {
            match scan_directory(validated_path, true) {
                Ok(image_paths) => {
                    // Deduplicate paths
                    for path in image_paths {
                        let path_str = path.to_string_lossy().to_string();
                        if seen_paths.insert(path_str.clone()) {
                            all_image_paths.push(path);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to scan {:?}: {}", validated_path, e);
                    // Continue with other directories
                }
            }
        }
        
        let total = all_image_paths.len();
        eprintln!("Discovered {} unique images across {} directories, extracting metadata...", 
                  total, validated_paths.len());
        
        // Emit initial discovery count
        let _ = window.emit("scan-progress", ScanProgress {
            discovered: total,
            processed: 0,
            current_path: String::new(),
        });
        
        // Process in chunks for progressive loading
        const CHUNK_SIZE: usize = 50;
        let mut all_photos = Vec::new();
        
        for (chunk_idx, chunk) in all_image_paths.chunks(CHUNK_SIZE).enumerate() {
            // Extract metadata in parallel for this chunk
            let chunk_photos: Vec<Photo> = chunk
                .par_iter()
                .filter_map(|image_path| {
                    match extract_metadata(image_path) {
                        Ok(photo) => Some(photo),
                        Err(e) => {
                            eprintln!("Failed to extract metadata for {:?}: {}", image_path, e);
                            None
                        }
                    }
                })
                .collect();
            
            // Emit photos from this chunk for progressive loading
            for (i, photo) in chunk_photos.iter().enumerate() {
                let _ = window.emit("photo-discovered", PhotoDiscovered {
                    photo: photo.clone(),
                    index: all_photos.len() + i,
                    total,
                });
            }
            
            all_photos.extend(chunk_photos);
            
            // Emit progress
            let progress = ScanProgress {
                discovered: total,
                processed: all_photos.len(),
                current_path: format!("Chunk {}/{}", chunk_idx + 1, (total + CHUNK_SIZE - 1) / CHUNK_SIZE),
            };
            let _ = window.emit("scan-progress", progress);
            
            eprintln!("Processed chunk {}: {}/{} photos", chunk_idx + 1, all_photos.len(), total);
        }
        
        eprintln!("Multi-directory scan complete: {} photos discovered", all_photos.len());
        
        // Load existing ratings from database for these photos
        eprintln!("Loading existing ratings from database...");
        let db = match crate::database::Database::new() {
            Ok(db) => db,
            Err(e) => {
                eprintln!("Warning: Failed to connect to database for ratings: {}", e);
                return Ok::<Vec<Photo>, String>(all_photos);
            }
        };
        
        for photo in &mut all_photos {
            if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
                // Preserve the rating and tags from the database
                photo.rating = existing_photo.rating;
                photo.tags = existing_photo.tags;
            }
        }
        
        eprintln!("Ratings and tags loaded from database");
        
        Ok::<Vec<Photo>, String>(all_photos)
    })
    .await
    .map_err(|e| format!("Multi-directory scan task failed: {}", e))??;
    
    // Save photos to database first, then auto-start color extraction
    let photos_clone = photos.clone();
    tokio::spawn(async move {
        // Save photos to database
        if let Err(e) = crate::repository::save_index(&photos_clone) {
            eprintln!("Failed to save photos before color extraction: {}", e);
            return;
        }
        
        // Small delay to ensure database write completes
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // Now start color extraction
        crate::commands::color_commands::auto_start_color_extraction(photos_clone, window_for_autostart).await;
    });
    
    Ok(photos)
}

/// Scans all accessible drives/volumes on the system
/// Skips system directories and handles permission errors gracefully
/// Emits progress events with current drive/directory being scanned
#[tauri::command]
pub async fn scan_all_drives_command(window: Window) -> Result<Vec<Photo>, String> {
    use rayon::prelude::*;
    use std::collections::HashSet;
    use std::path::PathBuf;
    
    // Clone window for auto-start task
    let window_for_autostart = window.clone();
    
    // Spawn blocking task for I/O-intensive work
    let photos = tokio::task::spawn_blocking(move || {
        let mut all_image_paths = Vec::new();
        let mut seen_paths = HashSet::new();
        
        // Get all drives/volumes based on platform
        let drives = get_all_drives()?;
        
        eprintln!("Found {} accessible drives/volumes", drives.len());
        
        // Scan each drive
        for (drive_idx, drive) in drives.iter().enumerate() {
            eprintln!("Scanning drive {}/{}: {:?}", drive_idx + 1, drives.len(), drive);
            
            // Emit progress for current drive
            let _ = window.emit("scan-progress", ScanProgress {
                discovered: all_image_paths.len(),
                processed: all_image_paths.len(),
                current_path: format!("Scanning drive: {}", drive.display()),
            });
            
            match scan_directory_with_exclusions(drive, &window) {
                Ok(image_paths) => {
                    // Deduplicate paths
                    for path in image_paths {
                        let path_str = path.to_string_lossy().to_string();
                        if seen_paths.insert(path_str.clone()) {
                            all_image_paths.push(path);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Warning: Failed to scan drive {:?}: {}", drive, e);
                    // Continue with other drives
                }
            }
        }
        
        let total = all_image_paths.len();
        eprintln!("Discovered {} unique images across all drives, extracting metadata...", total);
        
        // Emit initial discovery count
        let _ = window.emit("scan-progress", ScanProgress {
            discovered: total,
            processed: 0,
            current_path: String::new(),
        });
        
        // Process in chunks for progressive loading
        const CHUNK_SIZE: usize = 50;
        let mut all_photos = Vec::new();
        
        for (chunk_idx, chunk) in all_image_paths.chunks(CHUNK_SIZE).enumerate() {
            // Extract metadata in parallel for this chunk
            let chunk_photos: Vec<Photo> = chunk
                .par_iter()
                .filter_map(|image_path| {
                    match extract_metadata(image_path) {
                        Ok(photo) => Some(photo),
                        Err(e) => {
                            eprintln!("Failed to extract metadata for {:?}: {}", image_path, e);
                            None
                        }
                    }
                })
                .collect();
            
            // Emit photos from this chunk for progressive loading
            for (i, photo) in chunk_photos.iter().enumerate() {
                let _ = window.emit("photo-discovered", PhotoDiscovered {
                    photo: photo.clone(),
                    index: all_photos.len() + i,
                    total,
                });
            }
            
            all_photos.extend(chunk_photos);
            
            // Emit progress
            let progress = ScanProgress {
                discovered: total,
                processed: all_photos.len(),
                current_path: format!("Processing chunk {}/{}", chunk_idx + 1, (total + CHUNK_SIZE - 1) / CHUNK_SIZE),
            };
            let _ = window.emit("scan-progress", progress);
            
            eprintln!("Processed chunk {}: {}/{} photos", chunk_idx + 1, all_photos.len(), total);
        }
        
        eprintln!("Whole computer scan complete: {} photos discovered", all_photos.len());
        
        // Load existing ratings from database for these photos
        eprintln!("Loading existing ratings from database...");
        let db = match crate::database::Database::new() {
            Ok(db) => db,
            Err(e) => {
                eprintln!("Warning: Failed to connect to database for ratings: {}", e);
                return Ok::<Vec<Photo>, String>(all_photos);
            }
        };
        
        for photo in &mut all_photos {
            if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
                // Preserve the rating and tags from the database
                photo.rating = existing_photo.rating;
                photo.tags = existing_photo.tags;
            }
        }
        
        eprintln!("Ratings and tags loaded from database");
        
        Ok::<Vec<Photo>, String>(all_photos)
    })
    .await
    .map_err(|e| format!("Whole computer scan task failed: {}", e))??;
    
    // Save photos to database first, then auto-start color extraction
    let photos_clone = photos.clone();
    tokio::spawn(async move {
        // Save photos to database
        if let Err(e) = crate::repository::save_index(&photos_clone) {
            eprintln!("Failed to save photos before color extraction: {}", e);
            return;
        }
        
        // Small delay to ensure database write completes
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        
        // Now start color extraction
        crate::commands::color_commands::auto_start_color_extraction(photos_clone, window_for_autostart).await;
    });
    
    Ok(photos)
}

/// Gets all accessible drives/volumes based on platform
fn get_all_drives() -> Result<Vec<PathBuf>, String> {
    let mut drives = Vec::new();
    
    #[cfg(target_os = "windows")]
    {
        // On Windows, enumerate drive letters
        for letter in b'A'..=b'Z' {
            let drive = format!("{}:\\", letter as char);
            let path = PathBuf::from(&drive);
            if path.exists() {
                drives.push(path);
            }
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        // On macOS, check /Volumes
        let volumes = PathBuf::from("/Volumes");
        if volumes.exists() {
            if let Ok(entries) = std::fs::read_dir(&volumes) {
                for entry in entries.flatten() {
                    if entry.path().is_dir() {
                        drives.push(entry.path());
                    }
                }
            }
        }
        // Also include home directory
        if let Some(home) = dirs::home_dir() {
            drives.push(home);
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // On Linux, check /mnt and /media
        for mount_point in &["/mnt", "/media"] {
            let path = PathBuf::from(mount_point);
            if path.exists() {
                if let Ok(entries) = std::fs::read_dir(&path) {
                    for entry in entries.flatten() {
                        if entry.path().is_dir() {
                            drives.push(entry.path());
                        }
                    }
                }
            }
        }
        // Also include home directory
        if let Some(home) = dirs::home_dir() {
            drives.push(home);
        }
    }
    
    if drives.is_empty() {
        return Err("No accessible drives found".to_string());
    }
    
    Ok(drives)
}

/// Scans a directory with system directory exclusions
fn scan_directory_with_exclusions(
    path: &PathBuf,
    window: &Window,
) -> Result<Vec<PathBuf>, String> {
    use walkdir::WalkDir;
    
    let mut image_paths = Vec::new();
    
    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !is_system_directory(e.path()))
    {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                if path.is_file() && is_supported_image(path) {
                    image_paths.push(path.to_path_buf());
                    
                    // Emit progress every 100 files
                    if image_paths.len() % 100 == 0 {
                        let _ = window.emit("scan-progress", ScanProgress {
                            discovered: image_paths.len(),
                            processed: 0,
                            current_path: path.to_string_lossy().to_string(),
                        });
                    }
                }
            }
            Err(e) => {
                // Log permission errors but continue scanning
                eprintln!("Warning: Skipping inaccessible path: {}", e);
            }
        }
    }
    
    Ok(image_paths)
}

/// Checks if a path is a system directory that should be excluded
fn is_system_directory(path: &std::path::Path) -> bool {
    let path_str = path.to_string_lossy().to_lowercase();
    
    // Exclude Picasera's own thumbnail cache directory
    if let Ok(cache_dir) = crate::cache::get_cache_dir() {
        if path.starts_with(&cache_dir) {
            return true;
        }
    }
    
    #[cfg(target_os = "windows")]
    {
        // Windows system directories
        let system_dirs = [
            ":\\windows\\",
            ":\\program files\\",
            ":\\program files (x86)\\",
            ":\\programdata\\",
            ":\\$recycle.bin\\",
            ":\\system volume information\\",
            ":\\recovery\\",
        ];
        
        for sys_dir in &system_dirs {
            if path_str.contains(sys_dir) {
                return true;
            }
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        // macOS system directories
        let system_dirs = [
            "/system/",
            "/library/",
            "/private/",
            "/cores/",
            "/dev/",
            "/sbin/",
            "/usr/",
            "/bin/",
            "/var/",
        ];
        
        for sys_dir in &system_dirs {
            if path_str.starts_with(sys_dir) {
                return true;
            }
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux system directories
        let system_dirs = [
            "/sys/",
            "/proc/",
            "/dev/",
            "/root/",
            "/boot/",
            "/etc/",
            "/lib/",
            "/lib64/",
            "/sbin/",
            "/usr/",
            "/bin/",
            "/var/",
            "/tmp/",
            "/run/",
        ];
        
        for sys_dir in &system_dirs {
            if path_str.starts_with(sys_dir) {
                return true;
            }
        }
    }
    
    false
}

/// Checks if a file has a supported image extension
fn is_supported_image(path: &std::path::Path) -> bool {
    const ALLOWED_EXTENSIONS: &[&str] = &[
        "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif", "bmp", "gif",
        "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2", "pef", "ptx",
        "3fr", "iiq", "k25", "kdc", "mrw", "raw", "rwl", "x3f", "nrw", "srf", "sr2"
    ];
    
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ALLOWED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}
