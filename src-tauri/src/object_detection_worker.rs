use crate::object_database::update_database;
use crate::object_detector::ObjectDetector;
use crate::models::Photo;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

// Process photos in small batches to prevent UI freezing
const BATCH_SIZE: usize = 10;
// Delay between batches to allow UI to remain responsive
const BATCH_DELAY_MS: u64 = 100;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ObjectDetectionProgress {
    pub current_photo: String,
    pub processed: usize,
    pub total: usize,
    pub percentage: f32,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ObjectDetectionStatus {
    pub is_running: bool,
    pub is_paused: bool,
    pub last_processed_index: usize,
}

pub struct ObjectDetectionWorker {
    status: Arc<Mutex<ObjectDetectionStatus>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl ObjectDetectionWorker {
    pub fn new() -> Self {
        ObjectDetectionWorker {
            status: Arc::new(Mutex::new(ObjectDetectionStatus {
                is_running: false,
                is_paused: false,
                last_processed_index: 0,
            })),
            handle: None,
        }
    }

    pub fn start(&mut self, photos: Vec<Photo>, app_handle: AppHandle) -> Result<(), String> {
        let mut status = self
            .status
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;

        if status.is_running {
            return Err("Object detection is already running".to_string());
        }

        status.is_running = true;
        status.is_paused = false;
        drop(status);

        let status_clone = Arc::clone(&self.status);

        let handle = thread::spawn(move || {
            if let Err(e) = Self::run_detection(photos, status_clone, app_handle) {
                eprintln!("Object detection error: {}", e);
            }
        });

        self.handle = Some(handle);
        Ok(())
    }

    fn run_detection(
        photos: Vec<Photo>,
        status: Arc<Mutex<ObjectDetectionStatus>>,
        app_handle: AppHandle,
    ) -> Result<(), String> {
        let mut detector = ObjectDetector::new()?;
        let total = photos.len();

        let start_index = {
            let status_guard = status.lock().map_err(|e| format!("Lock error: {}", e))?;
            status_guard.last_processed_index
        };

        for (index, photo) in photos.iter().enumerate().skip(start_index) {
            // Check if paused or stopped
            loop {
                let status_guard = status.lock().map_err(|e| format!("Lock error: {}", e))?;

                if !status_guard.is_running {
                    return Ok(());
                }

                if !status_guard.is_paused {
                    break;
                }

                drop(status_guard);
                thread::sleep(std::time::Duration::from_millis(100));
            }

            // Check if photo already has detections (optimization)
            let already_processed = {
                use crate::object_database::get_database;
                if let Ok(db) = get_database() {
                    db.detections.iter().any(|d| d.photo_path == photo.path)
                } else {
                    false
                }
            };

            // Skip if already processed
            if already_processed {
                // Still emit progress for skipped photos
                let progress = ObjectDetectionProgress {
                    current_photo: photo.path.clone(),
                    processed: index + 1,
                    total,
                    percentage: ((index + 1) as f32 / total as f32) * 100.0,
                };
                let _ = app_handle.emit("object-detection-progress", &progress);
                
                // Update last processed index
                let mut status_guard = status.lock().map_err(|e| format!("Lock error: {}", e))?;
                status_guard.last_processed_index = index + 1;
                drop(status_guard);
                
                continue;
            }

            // Emit progress
            let progress = ObjectDetectionProgress {
                current_photo: photo.path.clone(),
                processed: index + 1,
                total,
                percentage: ((index + 1) as f32 / total as f32) * 100.0,
            };

            let _ = app_handle.emit("object-detection-progress", &progress);

            // Detect objects
            match detector.detect_objects_in_file(Path::new(&photo.path)) {
                Ok(detections) => {
                    // Save to database
                    if let Err(e) = update_database(|db| {
                        db.add_detections(&photo.path, detections);
                    }) {
                        eprintln!("Failed to save detections for {}: {}", photo.path, e);
                    }
                }
                Err(e) => {
                    eprintln!("Failed to detect objects in {}: {}", photo.path, e);
                }
            }

            // Update last processed index
            {
                let mut status_guard = status.lock().map_err(|e| format!("Lock error: {}", e))?;
                status_guard.last_processed_index = index + 1;
            }
            
            // Add delay after each batch to prevent UI freezing
            if (index + 1) % BATCH_SIZE == 0 {
                thread::sleep(Duration::from_millis(BATCH_DELAY_MS));
            }
        }

        // Mark as complete
        {
            let mut status_guard = status.lock().map_err(|e| format!("Lock error: {}", e))?;
            status_guard.is_running = false;
            status_guard.is_paused = false;
            status_guard.last_processed_index = 0;
        }

        let _ = app_handle.emit("object-detection-complete", ());

        Ok(())
    }

    pub fn pause(&self) -> Result<(), String> {
        let mut status = self
            .status
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;

        if !status.is_running {
            return Err("Object detection is not running".to_string());
        }

        status.is_paused = true;
        Ok(())
    }

    pub fn resume(&self) -> Result<(), String> {
        let mut status = self
            .status
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;

        if !status.is_running {
            return Err("Object detection is not running".to_string());
        }

        status.is_paused = false;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        {
            let mut status = self
                .status
                .lock()
                .map_err(|e| format!("Lock error: {}", e))?;

            if !status.is_running {
                return Ok(());
            }

            status.is_running = false;
            status.is_paused = false;
        }

        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }

        Ok(())
    }

    pub fn get_status(&self) -> Result<ObjectDetectionStatus, String> {
        let status = self
            .status
            .lock()
            .map_err(|e| format!("Lock error: {}", e))?;

        Ok(status.clone())
    }
}
