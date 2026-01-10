use crate::cache;
use crate::thumbnail_service::ThumbnailService;
use tauri::{Emitter, Window, State};
use std::sync::Mutex;

/// Shared state for the thumbnail service
pub struct ThumbnailServiceState {
    pub service: Mutex<Option<ThumbnailService>>,
}

/// Gets the cached thumbnail path if it exists (non-blocking, doesn't generate)
#[tauri::command]
pub fn get_cached_thumbnail_command(photo_path: String) -> Result<Option<String>, String> {
    use std::time::Instant;
    let start = Instant::now();
    eprintln!("[RUST-PERF] get_cached_thumbnail_command called for: {}", photo_path);
    
    let result = cache::get_cached_thumbnail(&photo_path);
    
    eprintln!("[RUST-PERF] get_cached_thumbnail_command completed in: {:?}", start.elapsed());
    result
}

/// Gets or generates a thumbnail for a photo (async to avoid blocking)
#[tauri::command]
pub async fn get_thumbnail_command(photo_path: String) -> Result<String, String> {
    // Spawn blocking task for CPU-intensive thumbnail generation
    tokio::task::spawn_blocking(move || {
        cache::get_or_generate_thumbnail(&photo_path)
    })
    .await
    .map_err(|e| format!("Failed to generate thumbnail: {}", e))?
}

/// Gets cache statistics
#[tauri::command]
pub fn get_cache_stats_command() -> Result<cache::CacheStats, String> {
    cache::get_cache_stats()
}

/// Clears the thumbnail cache
#[tauri::command]
pub fn clear_cache_command() -> Result<(), String> {
    cache::clear_cache()
}

/// Start background thumbnail generation service
/// 
/// # Arguments
/// * `photo_paths` - List of photo paths to process
/// * `display_order` - Optional indices specifying the order to process photos (prioritizes visible photos first)
/// * `app_handle` - Tauri application handle for emitting events
/// * `state` - Shared state for the thumbnail service
#[tauri::command]
pub fn start_thumbnail_service_command(
    photo_paths: Vec<String>,
    display_order: Option<Vec<usize>>,
    app_handle: tauri::AppHandle,
    state: State<ThumbnailServiceState>,
) -> Result<(), String> {
    let mut service_lock = state.service.lock().unwrap();
    
    // Create or reuse the service
    let service = if let Some(existing_service) = service_lock.as_ref() {
        // Check if already running
        if existing_service.is_running() {
            return Err("Thumbnail service is already running".to_string());
        }
        existing_service.clone()
    } else {
        // Create new service
        let new_service = ThumbnailService::new(app_handle);
        *service_lock = Some(new_service.clone());
        new_service
    };
    
    drop(service_lock); // Release lock before starting
    
    service.start(photo_paths, display_order);
    Ok(())
}

/// Stop the background thumbnail generation service
#[tauri::command]
pub fn stop_thumbnail_service_command(
    state: State<ThumbnailServiceState>,
) -> Result<(), String> {
    let service_lock = state.service.lock().unwrap();
    
    if let Some(service) = service_lock.as_ref() {
        service.stop();
        Ok(())
    } else {
        Err("Thumbnail service not initialized".to_string())
    }
}

/// Check if the thumbnail service is currently running
#[tauri::command]
pub fn is_thumbnail_service_running_command(
    state: State<ThumbnailServiceState>,
) -> Result<bool, String> {
    let service_lock = state.service.lock().unwrap();
    
    if let Some(service) = service_lock.as_ref() {
        Ok(service.is_running())
    } else {
        Ok(false)
    }
}

/// Detect photos that are missing thumbnails
/// This is used for resume capability - on app restart, we can detect
/// which photos still need thumbnails and resume processing
#[tauri::command]
pub fn detect_missing_thumbnails_command(
    photo_paths: Vec<String>,
) -> Result<Vec<String>, String> {
    Ok(ThumbnailService::detect_missing_thumbnails(&photo_paths))
}

/// Batch generates thumbnails for multiple photos with progress reporting
#[tauri::command]
pub async fn batch_generate_thumbnails_command(
    photo_paths: Vec<String>,
    window: Window,
) -> Result<Vec<cache::ThumbnailResult>, String> {
    // Spawn blocking task for CPU-intensive work
    let results = tokio::task::spawn_blocking(move || {
        cache::batch_generate_thumbnails(photo_paths, move |progress| {
            // Emit progress event to frontend
            let _ = window.emit("thumbnail-progress", progress);
        })
    })
    .await
    .map_err(|e| format!("Failed to generate thumbnails: {}", e))?;
    
    Ok(results)
}

/// Removes a thumbnail for a specific photo from the cache
#[tauri::command]
pub fn remove_thumbnail_command(photo_path: String) -> Result<bool, String> {
    cache::remove_thumbnail(&photo_path)
}

/// Removes thumbnails for multiple photos in a batch operation
#[tauri::command]
pub fn batch_remove_thumbnails_command(photo_paths: Vec<String>) -> Result<usize, String> {
    cache::batch_remove_thumbnails(&photo_paths)
}

/// Batch check for cached thumbnails (returns map of path -> thumbnail_path)
/// This is much more efficient than checking individually
#[tauri::command]
pub fn batch_check_thumbnails_command(photo_paths: Vec<String>) -> Result<std::collections::HashMap<String, Option<String>>, String> {
    let mut results = std::collections::HashMap::new();
    
    for path in photo_paths {
        let thumbnail = cache::get_cached_thumbnail(&path).unwrap_or(None);
        results.insert(path, thumbnail);
    }
    
    Ok(results)
}
