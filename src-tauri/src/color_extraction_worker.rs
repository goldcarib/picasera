use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use crate::repository;
use crate::color_extractor;

/// Background worker for extracting colors from photos
pub struct ColorExtractionWorker {
    is_running: Arc<Mutex<bool>>,
    is_paused: Arc<Mutex<bool>>,
}

impl ColorExtractionWorker {
    /// Creates a new ColorExtractionWorker
    pub fn new() -> Self {
        ColorExtractionWorker {
            is_running: Arc::new(Mutex::new(false)),
            is_paused: Arc::new(Mutex::new(false)),
        }
    }
    
    /// Starts color extraction for photos without color data
    pub fn start(&self, app_handle: AppHandle) -> Result<(), String> {
        // Check if already running
        {
            let mut running = self.is_running.lock().unwrap();
            if *running {
                return Err("Color extraction is already running".to_string());
            }
            *running = true;
        }
        
        // Reset paused state
        {
            let mut paused = self.is_paused.lock().unwrap();
            *paused = false;
        }
        
        let is_running = Arc::clone(&self.is_running);
        let is_paused = Arc::clone(&self.is_paused);
        
        // Spawn background thread for color extraction
        thread::spawn(move || {
            if let Err(e) = Self::extract_colors_background(app_handle, is_running, is_paused) {
                eprintln!("Color extraction worker error: {}", e);
            }
        });
        
        Ok(())
    }
    
    /// Pauses color extraction
    pub fn pause(&self) -> Result<(), String> {
        let mut paused = self.is_paused.lock().unwrap();
        *paused = true;
        Ok(())
    }
    
    /// Resumes color extraction
    pub fn resume(&self, app_handle: AppHandle) -> Result<(), String> {
        let is_paused = {
            let paused = self.is_paused.lock().unwrap();
            *paused
        };
        
        if !is_paused {
            return Err("Color extraction is not paused".to_string());
        }
        
        // Unpause
        {
            let mut paused = self.is_paused.lock().unwrap();
            *paused = false;
        }
        
        // If not running, start it
        let is_running = {
            let running = self.is_running.lock().unwrap();
            *running
        };
        
        if !is_running {
            self.start(app_handle)?;
        }
        
        Ok(())
    }
    
    /// Stops color extraction gracefully
    pub fn stop(&self) -> Result<(), String> {
        let mut running = self.is_running.lock().unwrap();
        *running = false;
        Ok(())
    }
    
    /// Checks if extraction is running
    pub fn is_running(&self) -> bool {
        let running = self.is_running.lock().unwrap();
        *running
    }
    
    /// Checks if extraction is paused
    pub fn is_paused(&self) -> bool {
        let paused = self.is_paused.lock().unwrap();
        *paused
    }
    
    /// Background task that extracts colors for photos without color data
    fn extract_colors_background(
        app_handle: AppHandle,
        is_running: Arc<Mutex<bool>>,
        is_paused: Arc<Mutex<bool>>,
    ) -> Result<(), String> {
        eprintln!("Color extraction worker started");
        
        // Get photos without color data
        let photos = repository::get_photos_without_colors()?;
        let total = photos.len();
        
        if total == 0 {
            eprintln!("No photos need color extraction");
            let mut running = is_running.lock().unwrap();
            *running = false;
            
            // Emit completion event
            let _ = app_handle.emit("color-extraction-complete", ());
            return Ok(());
        }
        
        eprintln!("Starting color extraction for {} photos", total);
        
        let mut completed = 0;
        let mut error_count = 0;
        let mut consecutive_errors = 0;
        
        for photo in photos {
            // Check if we should stop
            {
                let running = is_running.lock().unwrap();
                if !*running {
                    eprintln!("Color extraction stopped by user");
                    break;
                }
            }
            
            // Check if we should pause
            loop {
                let paused = is_paused.lock().unwrap();
                if !*paused {
                    break;
                }
                drop(paused);
                
                // Sleep while paused
                thread::sleep(Duration::from_millis(100));
            }
            
            // Extract colors for this photo
            let photo_path = std::path::Path::new(&photo.path);
            match color_extractor::extract_dominant_colors(photo_path, 5) {
                Ok(colors) => {
                    // Save colors to database with retry logic
                    let mut saved = false;
                    for attempt in 1..=3 {
                        match repository::save_photo_colors(&photo.path, &colors) {
                            Ok(_) => {
                                saved = true;
                                consecutive_errors = 0;
                                break;
                            }
                            Err(e) if attempt < 3 => {
                                eprintln!("DB write failed (attempt {}): {}", attempt, e);
                                thread::sleep(Duration::from_millis(100));
                            }
                            Err(e) => {
                                eprintln!("Failed to save colors after 3 attempts: {}", e);
                                error_count += 1;
                                consecutive_errors += 1;
                            }
                        }
                    }
                    
                    if saved {
                        completed += 1;
                    }
                }
                Err(e) => {
                    eprintln!("Color extraction failed for {}: {}", photo.path, e);
                    error_count += 1;
                    consecutive_errors += 1;
                }
            }
            
            // Emit error event if too many consecutive failures
            if consecutive_errors >= 3 {
                let _ = app_handle.emit("color-extraction-error", serde_json::json!({
                    "message": "Multiple consecutive color extraction failures",
                    "count": error_count,
                }));
                consecutive_errors = 0; // Reset to avoid spamming
            }
            
            // Emit progress every 5 photos
            if completed % 5 == 0 || completed == total {
                let _ = app_handle.emit("color-extraction-progress", serde_json::json!({
                    "completed": completed,
                    "total": total,
                    "current_path": photo.path,
                }));
            }
            
            // Throttle to prevent CPU saturation (10ms delay)
            thread::sleep(Duration::from_millis(10));
        }
        
        eprintln!("Color extraction complete: {}/{} photos processed, {} errors", completed, total, error_count);
        
        // Mark as not running
        {
            let mut running = is_running.lock().unwrap();
            *running = false;
        }
        
        // Emit completion event
        let _ = app_handle.emit("color-extraction-complete", serde_json::json!({
            "completed": completed,
            "total": total,
            "errors": error_count,
        }));
        
        Ok(())
    }
}
