use crate::face_detector::FaceDetector;
use crate::models::{Face, BoundingBox, FaceDatabase};
use crate::repository::load_index;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::path::PathBuf;
use tauri::{Emitter, Window};
use uuid::Uuid;
use rayon::prelude::*;

/// Progress information for face detection
#[derive(Debug, Clone, serde::Serialize)]
pub struct FaceDetectionProgress {
    pub current_photo: String,
    pub processed: usize,
    pub total: usize,
    pub percentage: f32,
}

/// State for the background face detection worker
pub struct FaceDetectionWorker {
    is_running: Arc<AtomicBool>,
    is_paused: Arc<AtomicBool>,
    last_processed_index: Arc<AtomicUsize>,
    face_database: Arc<Mutex<FaceDatabase>>,
}

impl FaceDetectionWorker {
    /// Creates a new face detection worker
    pub fn new(face_database: Arc<Mutex<FaceDatabase>>) -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            is_paused: Arc::new(AtomicBool::new(false)),
            last_processed_index: Arc::new(AtomicUsize::new(0)),
            face_database,
        }
    }
    
    /// Starts the background face detection process
    pub fn start(&self, window: Window) -> Result<(), String> {
        // Check if already running
        if self.is_running.load(Ordering::SeqCst) {
            return Err("Face detection is already running".to_string());
        }
        
        // Mark as running
        self.is_running.store(true, Ordering::SeqCst);
        self.is_paused.store(false, Ordering::SeqCst);
        
        // Clone Arc references for the thread
        let is_running = Arc::clone(&self.is_running);
        let is_paused = Arc::clone(&self.is_paused);
        let last_processed_index = Arc::clone(&self.last_processed_index);
        let face_database = Arc::clone(&self.face_database);
        
        // Spawn background thread
        std::thread::spawn(move || {
            if let Err(e) = Self::run_detection(
                window,
                is_running,
                is_paused,
                last_processed_index,
                face_database,
            ) {
                eprintln!("Face detection error: {}", e);
            }
        });
        
        Ok(())
    }
    
    /// Pauses the face detection process
    pub fn pause(&self) -> Result<(), String> {
        if !self.is_running.load(Ordering::SeqCst) {
            return Err("Face detection is not running".to_string());
        }
        
        self.is_paused.store(true, Ordering::SeqCst);
        Ok(())
    }
    
    /// Resumes the face detection process
    pub fn resume(&self) -> Result<(), String> {
        if !self.is_running.load(Ordering::SeqCst) {
            return Err("Face detection is not running".to_string());
        }
        
        self.is_paused.store(false, Ordering::SeqCst);
        Ok(())
    }
    
    /// Stops the face detection process
    pub fn stop(&self) -> Result<(), String> {
        self.is_running.store(false, Ordering::SeqCst);
        self.is_paused.store(false, Ordering::SeqCst);
        Ok(())
    }
    
    /// Gets the current status
    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
    
    /// Gets the pause status
    pub fn is_paused(&self) -> bool {
        self.is_paused.load(Ordering::SeqCst)
    }
    
    /// Gets the last processed index
    pub fn get_last_processed_index(&self) -> usize {
        self.last_processed_index.load(Ordering::SeqCst)
    }
    
    /// Main detection loop that runs in background thread
    fn run_detection(
        window: Window,
        is_running: Arc<AtomicBool>,
        is_paused: Arc<AtomicBool>,
        last_processed_index: Arc<AtomicUsize>,
        face_database: Arc<Mutex<FaceDatabase>>,
    ) -> Result<(), String> {
        // Load photo index
        let photos = load_index()?;
        let total = photos.len();
        
        if total == 0 {
            return Ok(());
        }
        
        // Get starting index
        let start_index = last_processed_index.load(Ordering::SeqCst);
        
        // Process photos in batches with parallel processing
        // Increased batch size for better throughput
        const BATCH_SIZE: usize = 20;
        
        // Limit concurrent detections to avoid overwhelming the system
        // Use number of CPUs minus 1 to leave resources for UI
        let num_threads = num_cpus::get().saturating_sub(1).max(1);
        
        // Configure rayon thread pool for face detection
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build()
            .map_err(|e| format!("Failed to create thread pool: {}", e))?;
        
        for batch_start in (start_index..total).step_by(BATCH_SIZE) {
            // Check if we should stop
            if !is_running.load(Ordering::SeqCst) {
                break;
            }
            
            // Wait while paused
            while is_paused.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(100));
                
                // Check if stopped while paused
                if !is_running.load(Ordering::SeqCst) {
                    return Ok(());
                }
            }
            
            // Process batch in parallel
            let batch_end = (batch_start + BATCH_SIZE).min(total);
            let batch_photos: Vec<_> = photos[batch_start..batch_end].to_vec();
            
            // Process photos in parallel using rayon
            let batch_results: Vec<_> = pool.install(|| {
                batch_photos.par_iter()
                    .enumerate()
                    .filter_map(|(batch_idx, photo)| {
                        let global_idx = batch_start + batch_idx;
                        let photo_path = PathBuf::from(&photo.path);
                        
                        // Emit progress event (from main thread context)
                        let progress = FaceDetectionProgress {
                            current_photo: photo.path.clone(),
                            processed: global_idx + 1,
                            total,
                            percentage: ((global_idx + 1) as f32 / total as f32) * 100.0,
                        };
                        let _ = window.emit("face-detection-progress", &progress);
                        
                        // Skip if not a supported image
                        if !Self::is_supported_image(&photo_path) {
                            return None;
                        }
                        
                        // Check if faces already exist in database (cache check)
                        let has_cached_faces = {
                            if let Ok(db) = face_database.lock() {
                                db.faces.iter().any(|f| f.photo_path == photo.path)
                            } else {
                                false
                            }
                        };
                        
                        // Skip if already processed (embedding cache hit)
                        if has_cached_faces {
                            return None;
                        }
                        
                        // Create face detector for this thread
                        let mut detector = match FaceDetector::new() {
                            Ok(d) => d,
                            Err(e) => {
                                eprintln!("Failed to initialize face detector: {}", e);
                                return None;
                            }
                        };
                        
                        // Detect faces
                        match detector.detect_faces_simple(&photo_path) {
                            Ok(simple_faces) => {
                                if simple_faces.is_empty() {
                                    return None;
                                }
                                
                                // Convert to Face structs
                                let faces: Vec<Face> = simple_faces
                                    .into_iter()
                                    .map(|simple_face| {
                                        let face_id = Uuid::new_v4().to_string();
                                        let bbox = BoundingBox {
                                            x: simple_face.x,
                                            y: simple_face.y,
                                            width: simple_face.width,
                                            height: simple_face.height,
                                        };
                                        
                                        // Generate embedding (cached in Face struct)
                                        let embedding = Self::generate_face_embedding(&photo_path, &bbox)
                                            .unwrap_or_else(|_| vec![0.0; 128]);
                                        
                                        Face {
                                            id: face_id,
                                            photo_path: photo.path.clone(),
                                            bbox,
                                            confidence: simple_face.confidence as f32,
                                            embedding,
                                            person_id: None,
                                        }
                                    })
                                    .collect();
                                
                                Some((photo.path.clone(), faces))
                            }
                            Err(e) => {
                                eprintln!("Failed to detect faces in {}: {}", photo.path, e);
                                None
                            }
                        }
                    })
                    .collect()
            });
            
            // Add all detected faces to database in a single lock
            if !batch_results.is_empty() {
                if let Ok(mut db) = face_database.lock() {
                    for (photo_path, faces) in batch_results {
                        // Remove old faces for this photo
                        db.faces.retain(|f| f.photo_path != photo_path);
                        // Add new faces
                        db.faces.extend(faces);
                    }
                }
            }
            
            // Update last processed index to end of batch
            last_processed_index.store(batch_end.saturating_sub(1), Ordering::SeqCst);
            
            // Reduced delay between batches for better throughput
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        
        // Mark as complete
        is_running.store(false, Ordering::SeqCst);
        
        // Emit completion event
        let _ = window.emit("face-detection-complete", ());
        
        Ok(())
    }
    
    /// Checks if a file is a supported image format
    fn is_supported_image(path: &PathBuf) -> bool {
        const ALLOWED_EXTENSIONS: &[&str] = &[
            "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif",
            "bmp", "gif", "ico", "hdr", "tga",
            // RAW formats
            "cr2", "cr3", "nef", "nrw", "arw", "srf", "sr2", "dng",
            "raf", "orf", "rw2", "pef", "ptx", "3fr", "iiq",
            "k25", "kdc", "mrw", "raw", "rwl", "x3f",
        ];
        
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| {
                let lower = ext.to_lowercase();
                ALLOWED_EXTENSIONS.contains(&lower.as_str())
            })
            .unwrap_or(false)
    }
    
    /// Generates a face embedding for similarity comparison
    fn generate_face_embedding(
        _photo_path: &PathBuf,
        bbox: &BoundingBox,
    ) -> Result<Vec<f32>, String> {
        // Placeholder implementation
        let mut embedding = vec![0.0f32; 128];
        
        embedding[0] = bbox.x as f32 / 1000.0;
        embedding[1] = bbox.y as f32 / 1000.0;
        embedding[2] = bbox.width as f32 / 100.0;
        embedding[3] = bbox.height as f32 / 100.0;
        
        for i in 4..128 {
            embedding[i] = ((bbox.x + bbox.y + i as u32) % 100) as f32 / 100.0;
        }
        
        Ok(embedding)
    }
}
