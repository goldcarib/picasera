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
/// Runs in background thread and emits progress events to the frontend
#[tauri::command]
pub async fn reindex_colors(window: Window) -> Result<usize, String> {
    use std::sync::{Arc, Mutex};
    use rayon::prelude::*;
    
    // Load existing index
    let photos = repository::load_index()?;
    
    // Find photos that need color extraction
    let photos_to_process: Vec<(usize, Photo)> = photos
        .into_iter()
        .enumerate()
        .filter(|(_, p)| p.dominant_colors.is_none())
        .collect();
    
    let needs_processing = photos_to_process.len();
    
    if needs_processing == 0 {
        return Ok(0);
    }
    
    eprintln!("🎨 Starting color extraction for {} photos...", needs_processing);
    
    // Shared state for progress tracking
    let processed = Arc::new(Mutex::new(0usize));
    let updated = Arc::new(Mutex::new(0usize));
    let results = Arc::new(Mutex::new(Vec::new()));
    
    // Clone for the background task
    let window_clone = window.clone();
    let processed_clone = processed.clone();
    let updated_clone = updated.clone();
    let results_clone = results.clone();
    
    // Spawn background task
    tokio::task::spawn_blocking(move || {
        // Process photos in parallel using rayon
        photos_to_process.par_iter().for_each(|(idx, photo)| {
            let photo_path = Path::new(&photo.path);
            
            if !photo_path.exists() {
                eprintln!("Photo not found, skipping: {}", photo.path);
                return;
            }
            
            // Extract colors
            match color_extractor::extract_dominant_colors(photo_path, 5) {
                Ok(colors) => {
                    // Store result
                    {
                        let mut res = results_clone.lock().unwrap();
                        res.push((*idx, colors));
                    }
                    
                    // Update counters
                    {
                        let mut upd = updated_clone.lock().unwrap();
                        *upd += 1;
                    }
                }
                Err(e) => {
                    eprintln!("Failed to extract colors for {}: {}", photo.path, e);
                }
            }
            
            // Update progress
            let current_processed = {
                let mut proc = processed_clone.lock().unwrap();
                *proc += 1;
                *proc
            };
            
            let current_updated = {
                let upd = updated_clone.lock().unwrap();
                *upd
            };
            
            // Emit progress every 5 photos
            if current_processed % 5 == 0 || current_processed == needs_processing {
                let _ = window_clone.emit("color-reindex-progress", serde_json::json!({
                    "processed": current_processed,
                    "total": needs_processing,
                    "current_path": &photo.path,
                    "updated": current_updated,
                }));
            }
        });
    }).await.map_err(|e| format!("Background task failed: {}", e))?;
    
    // Apply results to photos
    let mut photos = repository::load_index()?;
    let results = results.lock().unwrap();
    
    for (idx, colors) in results.iter() {
        if *idx < photos.len() {
            photos[*idx].dominant_colors = Some(colors.clone());
        }
    }
    
    let final_updated = *updated.lock().unwrap();
    
    // Save all at once
    repository::save_index(&photos)?;
    eprintln!("✓ Saved color data for {} photos", final_updated);
    
    // Emit completion
    let _ = window.emit("color-reindex-complete", serde_json::json!({
        "total": needs_processing,
        "updated": final_updated,
    }));
    
    Ok(final_updated)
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

/// Auto-start color extraction after scan (simplified, non-blocking)
/// This is called automatically after a directory scan completes
pub async fn auto_start_color_extraction(photos: Vec<Photo>, window: Window) {
    use rayon::prelude::*;
    
    // Filter photos without colors
    let photos_to_process: Vec<Photo> = photos
        .into_iter()
        .filter(|p| p.dominant_colors.is_none())
        .collect();
    
    if photos_to_process.is_empty() {
        return; // Nothing to do
    }
    
    let total = photos_to_process.len();
    
    eprintln!("🎨 Auto-starting color extraction for {} photos...", total);
    
    // Emit start event
    let _ = window.emit("color-extraction-started", serde_json::json!({
        "total": total,
    }));
    
    // Spawn background task
    let window_clone = window.clone();
    tokio::task::spawn_blocking(move || {
        // Process in parallel (3 threads to not overwhelm system)
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap_or_else(|_| rayon::ThreadPoolBuilder::new().build().unwrap());
        
        pool.install(|| {
            photos_to_process.par_iter().for_each(|photo| {
                let photo_path = Path::new(&photo.path);
                
                if !photo_path.exists() {
                    return;
                }
                
                // Extract colors
                if let Ok(colors) = color_extractor::extract_dominant_colors(photo_path, 5) {
                    // Save to database immediately
                    if let Err(e) = repository::save_photo_colors(&photo.path, &colors) {
                        eprintln!("Failed to save colors for {}: {}", photo.path, e);
                    }
                }
            });
        });
        
        // Emit completion
        let _ = window_clone.emit("color-extraction-complete", serde_json::json!({
            "total": total,
        }));
        
        eprintln!("✓ Color extraction complete for {} photos", total);
    });
}
