use crate::color_extractor;
use crate::color_extraction_worker::ColorExtractionWorker;
use crate::models::{Photo, RgbColor};
use crate::repository;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Window};
use serde::{Serialize, Deserialize};

/// Status of color extraction worker
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorExtractionStatus {
    pub is_running: bool,
    pub is_paused: bool,
    pub photos_without_colors: usize,
}

// Global worker instance
lazy_static::lazy_static! {
    static ref COLOR_WORKER: Arc<Mutex<ColorExtractionWorker>> = 
        Arc::new(Mutex::new(ColorExtractionWorker::new()));
}

/// Extract colors for a single photo
#[tauri::command]
pub fn extract_photo_colors(path: String) -> Result<Vec<RgbColor>, String> {
    let photo_path = Path::new(&path);
    
    if !photo_path.exists() {
        return Err(format!("Photo not found: {}", path));
    }
    
    color_extractor::extract_dominant_colors(photo_path, 5)
}

/// Re-index all photos to extract color data for those missing it
/// Uses streaming approach to avoid UI freezing - processes photos one by one with progress events
#[tauri::command]
pub async fn reindex_colors(window: Window) -> Result<usize, String> {
    // Get photos without color data from database
    let photos_to_process = repository::get_photos_without_colors()?;
    
    let total = photos_to_process.len();
    
    if total == 0 {
        return Ok(0);
    }
    
    eprintln!("🎨 Starting streaming color extraction for {} photos...", total);
    
    // Emit start event
    let _ = window.emit("color-reindex-progress", serde_json::json!({
        "processed": 0,
        "total": total,
        "current_path": "",
        "updated": 0,
    }));
    
    let mut updated_count = 0;
    
    // Process photos one by one to avoid UI freezing
    for (index, photo) in photos_to_process.iter().enumerate() {
        let path = Path::new(&photo.path);
        
        if !path.exists() {
            eprintln!("Photo not found, skipping: {}", photo.path);
            continue;
        }
        
        // Extract colors using optimized thumbnail-based approach
        match color_extractor::extract_dominant_colors(path, 5) {
            Ok(colors) => {
                // Save colors to database immediately
                if let Err(e) = repository::save_photo_colors(&photo.path, &colors) {
                    eprintln!("Failed to save colors for {}: {}", photo.path, e);
                } else {
                    updated_count += 1;
                }
            }
            Err(e) => {
                eprintln!("Failed to extract colors for {}: {}", photo.path, e);
            }
        }
        
        // Emit progress every photo (since we're processing one at a time)
        let _ = window.emit("color-reindex-progress", serde_json::json!({
            "processed": index + 1,
            "total": total,
            "current_path": &photo.path,
            "updated": updated_count,
        }));
        
        // Small delay to prevent overwhelming the UI
        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
    }
    
    eprintln!("✓ Color extraction complete: {} photos processed, {} updated", total, updated_count);
    
    // Emit completion
    let _ = window.emit("color-reindex-complete", serde_json::json!({
        "total": total,
        "updated": updated_count,
    }));
    
    Ok(updated_count)
}

/// Filter photos by color similarity
#[tauri::command]
pub fn filter_photos_by_color(
    photos: Vec<Photo>,
    target_color: RgbColor,
    threshold: f32,
) -> Result<Vec<Photo>, String> {
    let filtered: Vec<Photo> = photos
        .into_iter()
        .filter(|photo| {
            if let Some(colors) = &photo.dominant_colors {
                color_extractor::matches_color(colors, &target_color, threshold)
            } else {
                false
            }
        })
        .collect();
    
    Ok(filtered)
}

/// Get color statistics for the entire library
#[tauri::command]
pub fn get_color_statistics(photos: Vec<Photo>) -> Result<Vec<(RgbColor, usize)>, String> {
    use std::collections::HashMap;
    
    let mut color_counts: HashMap<String, (RgbColor, usize)> = HashMap::new();
    
    for photo in photos {
        if let Some(colors) = photo.dominant_colors {
            for color in colors {
                let key = format!("{},{},{}", color.r, color.g, color.b);
                color_counts
                    .entry(key)
                    .and_modify(|(_, count)| *count += 1)
                    .or_insert((color, 1));
            }
        }
    }
    
    let mut stats: Vec<(RgbColor, usize)> = color_counts
        .into_values()
        .collect();
    
    // Sort by frequency
    stats.sort_by(|a, b| b.1.cmp(&a.1));
    
    // Return top 20 colors
    Ok(stats.into_iter().take(20).collect())
}

/// Get the status of the color extraction worker
#[tauri::command]
pub fn get_color_extraction_status() -> Result<ColorExtractionStatus, String> {
    let worker = COLOR_WORKER.lock().unwrap();
    let photos_without_colors = repository::get_photos_without_colors()?.len();
    
    Ok(ColorExtractionStatus {
        is_running: worker.is_running(),
        is_paused: worker.is_paused(),
        photos_without_colors,
    })
}

/// Start color extraction for photos without color data
#[tauri::command]
pub fn start_color_extraction(app_handle: AppHandle) -> Result<(), String> {
    let worker = COLOR_WORKER.lock().unwrap();
    worker.start(app_handle)
}

/// Pause color extraction
#[tauri::command]
pub fn pause_color_extraction() -> Result<(), String> {
    let worker = COLOR_WORKER.lock().unwrap();
    worker.pause()
}

/// Resume color extraction
#[tauri::command]
pub fn resume_color_extraction(app_handle: AppHandle) -> Result<(), String> {
    let worker = COLOR_WORKER.lock().unwrap();
    worker.resume(app_handle)
}

/// Stop color extraction
#[tauri::command]
pub fn stop_color_extraction() -> Result<(), String> {
    let worker = COLOR_WORKER.lock().unwrap();
    worker.stop()
}

/// Get count of photos without color data
#[tauri::command]
pub fn get_photos_without_colors_count() -> Result<usize, String> {
    let photos = repository::get_photos_without_colors()?;
    Ok(photos.len())
}

/// Clear all color data and trigger re-extraction
#[tauri::command]
pub fn clear_all_colors_and_reextract(app_handle: AppHandle) -> Result<usize, String> {
    // Clear all existing color data
    let cleared_count = repository::clear_all_colors()?;
    
    eprintln!("Cleared {} color entries from database", cleared_count);
    
    // Start color extraction for all photos
    let worker = COLOR_WORKER.lock().unwrap();
    worker.start(app_handle)?;
    
    Ok(cleared_count)
}

/// Auto-start color extraction after scan (DISABLED to prevent UI freezing)
/// This is called automatically after a directory scan completes
pub async fn auto_start_color_extraction(photos: Vec<Photo>, window: Window) {
    // TEMPORARILY DISABLED: Auto color extraction was causing UI freezing
    // Users can manually start color extraction from Settings > Color Filtering
    
    let photos_without_colors = photos
        .iter()
        .filter(|p| p.dominant_colors.is_none())
        .count();
    
    if photos_without_colors > 0 {
        eprintln!("🎨 Skipping auto color extraction for {} photos to prevent UI freezing", photos_without_colors);
        eprintln!("   Users can manually start color extraction from Settings > Color Filtering");
        
        // Emit a notification that color extraction is available
        let _ = window.emit("color-extraction-available", serde_json::json!({
            "photos_without_colors": photos_without_colors,
        }));
    }
}
