use crate::face_detector::FaceDetector;
use crate::face_detection_worker::FaceDetectionWorker;
use crate::models::{Face, FaceDetection, BoundingBox, FaceDatabase};
use std::path::PathBuf;
use std::fs;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use lazy_static::lazy_static;
use tauri::Window;
use serde::{Serialize, Deserialize};

// Global face database with thread-safe access
lazy_static! {
    static ref FACE_DATABASE: Arc<Mutex<FaceDatabase>> = Arc::new(Mutex::new(FaceDatabase::default()));
    static ref FACE_WORKER: Mutex<Option<FaceDetectionWorker>> = Mutex::new(None);
}

/// Detects faces in a photo and returns face detection results
/// 
/// # Arguments
/// * `photo_path` - Path to the photo file
/// 
/// # Returns
/// * `Ok(FaceDetection)` - Face detection results with bounding boxes and embeddings
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub async fn detect_faces(photo_path: String) -> Result<FaceDetection, String> {
    // Validate and canonicalize the path
    let path = PathBuf::from(&photo_path);
    
    if !path.exists() {
        return Err(format!("Photo not found: {}", photo_path));
    }
    
    // Verify it's a supported image file
    if !is_supported_image(&path) {
        return Err("Unsupported file type for face detection".to_string());
    }
    
    // Create face detector
    let mut detector = FaceDetector::new()
        .map_err(|e| format!("Failed to initialize face detector: {}", e))?;
    
    // Detect faces in the image
    let simple_faces = detector.detect_faces_simple(&path)
        .map_err(|e| format!("Face detection failed: {}", e))?;
    
    // Convert simple faces to Face structs with embeddings
    let faces: Vec<Face> = simple_faces
        .into_iter()
        .map(|simple_face| {
            // Generate a unique ID for this face
            let face_id = Uuid::new_v4().to_string();
            
            // Create bounding box
            let bbox = BoundingBox {
                x: simple_face.x,
                y: simple_face.y,
                width: simple_face.width,
                height: simple_face.height,
            };
            
            // Generate face embedding (placeholder for now - will be implemented with actual embedding extraction)
            let embedding = generate_face_embedding(&path, &bbox)
                .unwrap_or_else(|_| vec![0.0; 128]); // 128-dimensional embedding
            
            Face {
                id: face_id,
                photo_path: photo_path.clone(),
                bbox,
                confidence: simple_face.confidence as f32,
                embedding,
                person_id: None,
            }
        })
        .collect();
    
    Ok(FaceDetection {
        photo_path,
        faces,
    })
}

/// Generates a face embedding for similarity comparison
/// 
/// This is a placeholder implementation. In a production system, this would:
/// 1. Extract the face region from the image using the bounding box
/// 2. Normalize and resize the face
/// 3. Pass it through a face recognition neural network (e.g., FaceNet, ArcFace)
/// 4. Return the embedding vector
/// 
/// For now, we generate a simple embedding based on the bounding box characteristics
fn generate_face_embedding(
    _photo_path: &PathBuf,
    bbox: &BoundingBox,
) -> Result<Vec<f32>, String> {
    // Placeholder implementation: generate a simple embedding based on bbox
    // In production, this would use a proper face recognition model
    
    let mut embedding = vec![0.0f32; 128];
    
    // Use bbox properties to create a simple (non-functional) embedding
    // This is just for structure - real embeddings would come from a neural network
    embedding[0] = bbox.x as f32 / 1000.0;
    embedding[1] = bbox.y as f32 / 1000.0;
    embedding[2] = bbox.width as f32 / 100.0;
    embedding[3] = bbox.height as f32 / 100.0;
    
    // Fill rest with small random-like values based on position
    for i in 4..128 {
        embedding[i] = ((bbox.x + bbox.y + i as u32) % 100) as f32 / 100.0;
    }
    
    Ok(embedding)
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

/// Gets the path to the face database file
fn get_face_database_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let picasera_dir = app_data_dir.join("picasera");
    
    // Create directory if it doesn't exist
    if !picasera_dir.exists() {
        fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    
    Ok(picasera_dir.join("face_database.json"))
}

/// Saves the face database to disk
/// 
/// This command persists all face detections and person tags to a JSON file.
/// Uses atomic write (write to temp file, then rename) to prevent corruption.
/// 
/// # Returns
/// * `Ok(())` - Database saved successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn save_faces() -> Result<(), String> {
    let database_path = get_face_database_path()?;
    
    // Lock the database for reading
    let db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    // Serialize to JSON
    let json = serde_json::to_string_pretty(&*db)
        .map_err(|e| format!("Failed to serialize face database: {}", e))?;
    
    // Write to temp file first (atomic write)
    let temp_path = database_path.with_extension("tmp");
    fs::write(&temp_path, json)
        .map_err(|e| format!("Failed to write face database: {}", e))?;
    
    // Rename to final location (atomic on most systems)
    fs::rename(&temp_path, &database_path)
        .map_err(|e| format!("Failed to finalize face database: {}", e))?;
    
    Ok(())
}

/// Loads the face database from disk
/// 
/// This command loads all face detections and person tags from the JSON file.
/// If the file doesn't exist, returns an empty database.
/// 
/// # Returns
/// * `Ok(FaceDatabase)` - Loaded database (may be empty)
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn load_faces() -> Result<FaceDatabase, String> {
    let database_path = get_face_database_path()?;
    
    // Check if database file exists
    if !database_path.exists() {
        // Return empty database if file doesn't exist
        return Ok(FaceDatabase::default());
    }
    
    // Read file
    let json = fs::read_to_string(&database_path)
        .map_err(|e| format!("Failed to read face database: {}", e))?;
    
    // Deserialize
    let database: FaceDatabase = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse face database (may be corrupted): {}", e))?;
    
    // Update the global database
    let mut db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    *db = database.clone();
    
    Ok(database)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_is_supported_image() {
        assert!(is_supported_image(&PathBuf::from("photo.jpg")));
        assert!(is_supported_image(&PathBuf::from("photo.PNG")));
        assert!(is_supported_image(&PathBuf::from("photo.cr2")));
        assert!(!is_supported_image(&PathBuf::from("video.mp4")));
        assert!(!is_supported_image(&PathBuf::from("document.pdf")));
    }
    
    #[test]
    fn test_generate_face_embedding() {
        let bbox = BoundingBox {
            x: 100,
            y: 150,
            width: 200,
            height: 200,
        };
        
        let embedding = generate_face_embedding(&PathBuf::from("test.jpg"), &bbox).unwrap();
        
        assert_eq!(embedding.len(), 128);
        assert!(embedding[0] > 0.0); // Should have some non-zero values
    }
    
    #[test]
    fn test_get_face_database_path() {
        let result = get_face_database_path();
        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.to_string_lossy().contains("picasera"));
        assert!(path.to_string_lossy().contains("face_database.json"));
    }
    
    #[test]
    fn test_save_and_load_faces() {
        // Create a test database
        let test_face = Face {
            id: "test-face-1".to_string(),
            photo_path: "/test/photo.jpg".to_string(),
            bbox: BoundingBox {
                x: 100,
                y: 100,
                width: 50,
                height: 50,
            },
            confidence: 0.95,
            embedding: vec![0.1; 128],
            person_id: None,
        };
        
        // Update global database
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear(); // Also clear people
            db.faces.push(test_face.clone());
        }
        
        // Save
        let save_result = save_faces();
        assert!(save_result.is_ok(), "Failed to save faces: {:?}", save_result);
        
        // Clear global database
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear();
        }
        
        // Load
        let load_result = load_faces();
        assert!(load_result.is_ok(), "Failed to load faces: {:?}", load_result);
        
        let loaded_db = load_result.unwrap();
        assert_eq!(loaded_db.faces.len(), 1);
        assert_eq!(loaded_db.faces[0].id, "test-face-1");
        assert_eq!(loaded_db.faces[0].confidence, 0.95);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_identical() {
        let embedding1 = vec![1.0, 2.0, 3.0, 4.0];
        let embedding2 = vec![1.0, 2.0, 3.0, 4.0];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Identical vectors should have similarity of 1.0
        assert!((similarity - 1.0).abs() < 0.001);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_orthogonal() {
        let embedding1 = vec![1.0, 0.0, 0.0, 0.0];
        let embedding2 = vec![0.0, 1.0, 0.0, 0.0];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Orthogonal vectors should have similarity of 0.0
        assert!((similarity - 0.0).abs() < 0.001);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_similar() {
        let embedding1 = vec![1.0, 2.0, 3.0, 4.0];
        let embedding2 = vec![1.1, 2.1, 2.9, 4.1];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Similar vectors should have high similarity (close to 1.0)
        assert!(similarity > 0.99);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_different_lengths() {
        let embedding1 = vec![1.0, 2.0, 3.0];
        let embedding2 = vec![1.0, 2.0];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Different length vectors should return 0.0
        assert_eq!(similarity, 0.0);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_empty() {
        let embedding1: Vec<f32> = vec![];
        let embedding2: Vec<f32> = vec![];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Empty vectors should return 0.0
        assert_eq!(similarity, 0.0);
    }
    
    #[test]
    fn test_calculate_cosine_similarity_zero_magnitude() {
        let embedding1 = vec![0.0, 0.0, 0.0, 0.0];
        let embedding2 = vec![1.0, 2.0, 3.0, 4.0];
        
        let similarity = calculate_cosine_similarity(&embedding1, &embedding2);
        
        // Zero magnitude vector should return 0.0
        assert_eq!(similarity, 0.0);
    }
    
    #[test]
    fn test_get_similar_faces_threshold() {
        // Setup test database with multiple faces
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear();
            
            // Target face
            db.faces.push(Face {
                id: "target".to_string(),
                photo_path: "/test/target.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![1.0, 0.0, 0.0, 0.0],
                person_id: None,
            });
            
            // Very similar face (should be included)
            db.faces.push(Face {
                id: "similar".to_string(),
                photo_path: "/test/similar.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![0.99, 0.01, 0.0, 0.0],
                person_id: None,
            });
            
            // Dissimilar face (should be excluded)
            db.faces.push(Face {
                id: "different".to_string(),
                photo_path: "/test/different.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![0.0, 1.0, 0.0, 0.0],
                person_id: None,
            });
        }
        
        // Get similar faces with threshold 0.5
        let result = get_similar_faces("target".to_string(), 0.5);
        assert!(result.is_ok());
        
        let similar_faces = result.unwrap();
        
        // Should only include the similar face, not the different one
        assert_eq!(similar_faces.len(), 1);
        assert_eq!(similar_faces[0].face.id, "similar");
        assert!(similar_faces[0].similarity > 0.5);
        
        // Cleanup
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear();
        }
    }
    
    #[test]
    fn test_get_similar_faces_sorting() {
        // Setup test database with multiple faces
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear();
            
            // Target face
            db.faces.push(Face {
                id: "target".to_string(),
                photo_path: "/test/target.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![1.0, 0.0, 0.0, 0.0],
                person_id: None,
            });
            
            // Moderately similar face
            db.faces.push(Face {
                id: "moderate".to_string(),
                photo_path: "/test/moderate.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![0.7, 0.3, 0.0, 0.0],
                person_id: None,
            });
            
            // Very similar face
            db.faces.push(Face {
                id: "very_similar".to_string(),
                photo_path: "/test/very_similar.jpg".to_string(),
                bbox: BoundingBox { x: 0, y: 0, width: 100, height: 100 },
                confidence: 0.95,
                embedding: vec![0.99, 0.01, 0.0, 0.0],
                person_id: None,
            });
        }
        
        // Get similar faces with low threshold
        let result = get_similar_faces("target".to_string(), 0.1);
        assert!(result.is_ok());
        
        let similar_faces = result.unwrap();
        
        // Should be sorted by similarity (highest first)
        assert_eq!(similar_faces.len(), 2);
        assert_eq!(similar_faces[0].face.id, "very_similar");
        assert_eq!(similar_faces[1].face.id, "moderate");
        assert!(similar_faces[0].similarity > similar_faces[1].similarity);
        
        // Cleanup
        {
            let mut db = FACE_DATABASE.lock().unwrap();
            db.faces.clear();
            db.people.clear();
        }
    }
    
    #[test]
    fn test_get_similar_faces_invalid_threshold() {
        let result = get_similar_faces("target".to_string(), 1.5);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("between 0.0 and 1.0"));
        
        let result = get_similar_faces("target".to_string(), -0.5);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("between 0.0 and 1.0"));
    }
    
    #[test]
    fn test_get_similar_faces_nonexistent_face() {
        let result = get_similar_faces("nonexistent".to_string(), 0.5);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Face not found"));
    }
}

// Background Face Detection Commands

/// Starts background face detection for all photos in the library
/// 
/// This command initiates a background worker that processes photos in batches,
/// detecting faces and storing them in the face database. The process is
/// pausable, resumable, and will continue from the last processed photo.
/// 
/// Progress events are emitted as "face-detection-progress" with the current status.
/// A completion event "face-detection-complete" is emitted when finished.
/// 
/// # Returns
/// * `Ok(())` - Background detection started successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn start_face_detection_batch(window: Window) -> Result<(), String> {
    // Initialize worker if not already created
    let mut worker_guard = FACE_WORKER
        .lock()
        .map_err(|e| format!("Failed to access face detection worker: {}", e))?;
    
    if worker_guard.is_none() {
        *worker_guard = Some(FaceDetectionWorker::new(Arc::clone(&FACE_DATABASE)));
    }
    
    if let Some(worker) = worker_guard.as_ref() {
        worker.start(window)?;
    }
    
    Ok(())
}

/// Pauses the background face detection process
/// 
/// The worker will finish processing the current photo and then pause.
/// The process can be resumed later with `resume_face_detection_batch`.
/// 
/// # Returns
/// * `Ok(())` - Face detection paused successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn pause_face_detection_batch() -> Result<(), String> {
    let worker_guard = FACE_WORKER
        .lock()
        .map_err(|e| format!("Failed to access face detection worker: {}", e))?;
    
    if let Some(worker) = worker_guard.as_ref() {
        worker.pause()?;
    } else {
        return Err("Face detection worker not initialized".to_string());
    }
    
    Ok(())
}

/// Resumes the background face detection process
/// 
/// Continues face detection from where it was paused.
/// 
/// # Returns
/// * `Ok(())` - Face detection resumed successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn resume_face_detection_batch() -> Result<(), String> {
    let worker_guard = FACE_WORKER
        .lock()
        .map_err(|e| format!("Failed to access face detection worker: {}", e))?;
    
    if let Some(worker) = worker_guard.as_ref() {
        worker.resume()?;
    } else {
        return Err("Face detection worker not initialized".to_string());
    }
    
    Ok(())
}

/// Stops the background face detection process
/// 
/// The worker will finish processing the current photo and then stop.
/// Progress is saved and can be resumed later.
/// 
/// # Returns
/// * `Ok(())` - Face detection stopped successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn stop_face_detection_batch() -> Result<(), String> {
    let worker_guard = FACE_WORKER
        .lock()
        .map_err(|e| format!("Failed to access face detection worker: {}", e))?;
    
    if let Some(worker) = worker_guard.as_ref() {
        worker.stop()?;
    } else {
        return Err("Face detection worker not initialized".to_string());
    }
    
    Ok(())
}

/// Gets the current status of the background face detection process
/// 
/// # Returns
/// * `Ok(status)` - Object with `is_running` and `is_paused` booleans
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_face_detection_status() -> Result<serde_json::Value, String> {
    let worker_guard = FACE_WORKER
        .lock()
        .map_err(|e| format!("Failed to access face detection worker: {}", e))?;
    
    if let Some(worker) = worker_guard.as_ref() {
        Ok(serde_json::json!({
            "is_running": worker.is_running(),
            "is_paused": worker.is_paused(),
            "last_processed_index": worker.get_last_processed_index(),
        }))
    } else {
        Ok(serde_json::json!({
            "is_running": false,
            "is_paused": false,
            "last_processed_index": 0,
        }))
    }
}

/// Gets face detection statistics and performance metrics
/// 
/// Returns information about the face database including:
/// - Total number of faces detected
/// - Number of unique people tagged
/// - Number of untagged faces
/// - Average faces per photo
/// 
/// # Returns
/// * `Ok(stats)` - Object with face detection statistics
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_face_detection_stats() -> Result<serde_json::Value, String> {
    let db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    let total_faces = db.faces.len();
    let total_people = db.people.len();
    let untagged_faces = db.faces.iter().filter(|f| f.person_id.is_none()).count();
    let tagged_faces = total_faces - untagged_faces;
    
    // Calculate unique photos with faces
    let mut unique_photos = std::collections::HashSet::new();
    for face in &db.faces {
        unique_photos.insert(&face.photo_path);
    }
    let photos_with_faces = unique_photos.len();
    
    let avg_faces_per_photo = if photos_with_faces > 0 {
        total_faces as f32 / photos_with_faces as f32
    } else {
        0.0
    };
    
    Ok(serde_json::json!({
        "total_faces": total_faces,
        "total_people": total_people,
        "tagged_faces": tagged_faces,
        "untagged_faces": untagged_faces,
        "photos_with_faces": photos_with_faces,
        "avg_faces_per_photo": avg_faces_per_photo,
    }))
}

// Face Tagging Commands

/// Tags a face with a person's name
/// 
/// This command associates a detected face with a person. If the person doesn't exist,
/// a new Person record is created. If the person already exists, the face is associated
/// with that person and the face count is updated.
/// 
/// # Arguments
/// * `face_id` - The unique ID of the face to tag
/// * `person_name` - The name of the person (will be trimmed and validated)
/// 
/// # Returns
/// * `Ok(Person)` - The Person record (newly created or existing)
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn tag_face(face_id: String, person_name: String) -> Result<crate::models::Person, String> {
    // Validate and sanitize person name
    let person_name = person_name.trim();
    
    if person_name.is_empty() {
        return Err("Person name cannot be empty".to_string());
    }
    
    if person_name.len() > 100 {
        return Err("Person name is too long (max 100 characters)".to_string());
    }
    
    // Lock the database for writing
    let mut db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    // Find the face by ID and get its current person_id
    let face_index = db.faces.iter()
        .position(|f| f.id == face_id)
        .ok_or_else(|| format!("Face not found: {}", face_id))?;
    
    let old_person_id = db.faces[face_index].person_id.clone();
    
    // Check if person already exists (case-insensitive search)
    let existing_person_index = db.people.iter()
        .position(|p| p.name.to_lowercase() == person_name.to_lowercase());
    
    let person = if let Some(person_idx) = existing_person_index {
        // Person exists - update face association
        let person_id = db.people[person_idx].id.clone();
        
        // If face was previously tagged with a different person, decrement old person's count
        if let Some(old_id) = &old_person_id {
            if old_id != &person_id {
                if let Some(old_person) = db.people.iter_mut().find(|p| &p.id == old_id) {
                    old_person.face_count = old_person.face_count.saturating_sub(1);
                }
            }
        }
        
        // Associate face with existing person
        db.faces[face_index].person_id = Some(person_id.clone());
        
        // Increment face count if this is a new association
        if old_person_id.as_ref() != Some(&person_id) {
            db.people[person_idx].face_count += 1;
        }
        
        db.people[person_idx].clone()
    } else {
        // Person doesn't exist - create new person
        let new_person = crate::models::Person {
            id: Uuid::new_v4().to_string(),
            name: person_name.to_string(),
            face_count: 1,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
        };
        
        // If face was previously tagged with a different person, decrement old person's count
        if let Some(old_id) = &old_person_id {
            if let Some(old_person) = db.people.iter_mut().find(|p| &p.id == old_id) {
                old_person.face_count = old_person.face_count.saturating_sub(1);
            }
        }
        
        // Associate face with new person
        db.faces[face_index].person_id = Some(new_person.id.clone());
        
        // Add person to database
        db.people.push(new_person.clone());
        
        new_person
    };
    
    // Persist changes to disk
    drop(db); // Release lock before calling save_faces
    save_faces()?;
    
    Ok(person)
}

/// Gets all people in the database
/// 
/// Returns a list of all Person records, sorted by name.
/// 
/// # Returns
/// * `Ok(Vec<Person>)` - List of all people
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_all_people() -> Result<Vec<crate::models::Person>, String> {
    let db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    let mut people = db.people.clone();
    people.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    
    Ok(people)
}

/// Gets all faces tagged with a specific person
/// 
/// # Arguments
/// * `person_id` - The unique ID of the person
/// 
/// # Returns
/// * `Ok(Vec<Face>)` - List of faces tagged with this person
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_faces_by_person(person_id: String) -> Result<Vec<Face>, String> {
    let db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    let faces: Vec<Face> = db.faces.iter()
        .filter(|f| f.person_id.as_ref() == Some(&person_id))
        .cloned()
        .collect();
    
    Ok(faces)
}

/// Removes a tag from a face
/// 
/// This command disassociates a face from a person. The face detection remains,
/// but the person_id is set to None. The person's face count is decremented.
/// 
/// # Arguments
/// * `face_id` - The unique ID of the face to untag
/// 
/// # Returns
/// * `Ok(())` - Tag removed successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn remove_face_tag(face_id: String) -> Result<(), String> {
    let mut db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    // Find the face by ID and get its person_id
    let face_index = db.faces.iter()
        .position(|f| f.id == face_id)
        .ok_or_else(|| format!("Face not found: {}", face_id))?;
    
    let person_id = db.faces[face_index].person_id.clone();
    
    // If face has a person association, decrement that person's count
    if let Some(pid) = &person_id {
        if let Some(person) = db.people.iter_mut().find(|p| &p.id == pid) {
            person.face_count = person.face_count.saturating_sub(1);
        }
    }
    
    // Remove the person association
    db.faces[face_index].person_id = None;
    
    // Persist changes to disk
    drop(db); // Release lock before calling save_faces
    save_faces()?;
    
    Ok(())
}

/// Deletes a person and all their face associations
/// 
/// This command removes a person from the database and untaggs all faces
/// associated with that person. The face detections remain, but their
/// person_id is set to None.
/// 
/// # Arguments
/// * `person_id` - The unique ID of the person to delete
/// 
/// # Returns
/// * `Ok(())` - Person deleted successfully
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn delete_person(person_id: String) -> Result<(), String> {
    let mut db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    // Remove person from database
    let person_index = db.people.iter()
        .position(|p| p.id == person_id)
        .ok_or_else(|| format!("Person not found: {}", person_id))?;
    
    db.people.remove(person_index);
    
    // Remove person association from all faces
    for face in db.faces.iter_mut() {
        if face.person_id.as_ref() == Some(&person_id) {
            face.person_id = None;
        }
    }
    
    // Persist changes to disk
    drop(db); // Release lock before calling save_faces
    save_faces()?;
    
    Ok(())
}

// Face Similarity Commands

/// Calculates cosine similarity between two face embeddings
/// 
/// Cosine similarity measures the cosine of the angle between two vectors.
/// It ranges from -1 (opposite) to 1 (identical), with 0 meaning orthogonal.
/// For face embeddings, higher values indicate more similar faces.
/// 
/// # Arguments
/// * `embedding1` - First face embedding vector
/// * `embedding2` - Second face embedding vector
/// 
/// # Returns
/// * Cosine similarity score (0.0 to 1.0 for normalized embeddings)
fn calculate_cosine_similarity(embedding1: &[f32], embedding2: &[f32]) -> f32 {
    if embedding1.len() != embedding2.len() {
        return 0.0;
    }
    
    if embedding1.is_empty() {
        return 0.0;
    }
    
    // Calculate dot product
    let dot_product: f32 = embedding1.iter()
        .zip(embedding2.iter())
        .map(|(a, b)| a * b)
        .sum();
    
    // Calculate magnitudes
    let magnitude1: f32 = embedding1.iter()
        .map(|x| x * x)
        .sum::<f32>()
        .sqrt();
    
    let magnitude2: f32 = embedding2.iter()
        .map(|x| x * x)
        .sum::<f32>()
        .sqrt();
    
    // Avoid division by zero
    if magnitude1 == 0.0 || magnitude2 == 0.0 {
        return 0.0;
    }
    
    // Calculate cosine similarity
    let similarity = dot_product / (magnitude1 * magnitude2);
    
    // Clamp to [0, 1] range (in case of floating point errors)
    similarity.max(0.0).min(1.0)
}

/// Face with similarity score for sorting and filtering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarFace {
    #[serde(flatten)]
    pub face: Face,
    pub similarity: f32,
}

/// Finds faces similar to a target face based on embedding similarity
/// 
/// This command compares the target face's embedding with all other faces
/// in the database and returns faces that exceed the similarity threshold,
/// sorted by similarity score in descending order.
/// 
/// # Arguments
/// * `face_id` - The unique ID of the target face
/// * `threshold` - Minimum similarity score (0.0 to 1.0) to include in results
/// 
/// # Returns
/// * `Ok(Vec<SimilarFace>)` - List of similar faces with similarity scores, sorted by score
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_similar_faces(face_id: String, threshold: f32) -> Result<Vec<SimilarFace>, String> {
    // Validate threshold
    if threshold < 0.0 || threshold > 1.0 {
        return Err("Similarity threshold must be between 0.0 and 1.0".to_string());
    }
    
    let db = FACE_DATABASE
        .lock()
        .map_err(|e| format!("Failed to access face database: {}", e))?;
    
    // Find the target face
    let target_face = db.faces.iter()
        .find(|f| f.id == face_id)
        .ok_or_else(|| format!("Face not found: {}", face_id))?;
    
    // Calculate similarity with all other faces
    let mut similar_faces: Vec<SimilarFace> = db.faces.iter()
        .filter(|f| f.id != face_id) // Exclude the target face itself
        .map(|face| {
            let similarity = calculate_cosine_similarity(&target_face.embedding, &face.embedding);
            SimilarFace {
                face: face.clone(),
                similarity,
            }
        })
        .filter(|sf| sf.similarity >= threshold) // Apply threshold
        .collect();
    
    // Sort by similarity score in descending order (most similar first)
    similar_faces.sort_by(|a, b| {
        b.similarity.partial_cmp(&a.similarity)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    
    Ok(similar_faces)
}
