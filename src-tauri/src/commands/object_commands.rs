use crate::object_database::{get_database, update_database};
use crate::object_detector::{Detection, ObjectDetector};
use std::path::PathBuf;

/// Detects objects in a photo using YOLO
/// 
/// # Arguments
/// * `photo_path` - Path to the photo file
/// 
/// # Returns
/// * `Ok(ObjectDetectionResult)` - Detection results with bounding boxes and class names
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub async fn detect_objects(photo_path: String) -> Result<serde_json::Value, String> {
    // Validate and canonicalize the path
    let path = PathBuf::from(&photo_path);
    
    if !path.exists() {
        return Err(format!("Photo not found: {}", photo_path));
    }
    
    // Create object detector
    let mut detector = ObjectDetector::new()
        .map_err(|e| format!("Failed to initialize object detector: {}", e))?;
    
    // Detect objects in the image
    let detections = detector.detect_objects_in_file(&path)
        .map_err(|e| format!("Object detection failed: {}", e))?;
    
    // Return as JSON
    Ok(serde_json::json!({
        "photo_path": photo_path,
        "detections": detections
    }))
}

/// Gets the list of all COCO object classes that can be detected
/// 
/// # Returns
/// * `Ok(Vec<String>)` - Array of 80 COCO class names
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn get_object_classes() -> Result<Vec<String>, String> {
    Ok(ObjectDetector::get_class_names())
}

/// Checks if object detection is available (model downloaded)
/// 
/// # Returns
/// * `Ok(bool)` - True if YOLO model is available, false otherwise
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn is_object_detection_available() -> Result<bool, String> {
    match ObjectDetector::new() {
        Ok(_) => Ok(true),
        Err(_) => Ok(false), // Model not found, but not an error
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_get_object_classes() {
        let result = get_object_classes();
        assert!(result.is_ok());
        
        let classes = result.unwrap();
        assert_eq!(classes.len(), 80);
        assert_eq!(classes[0], "person");
        assert_eq!(classes[16], "dog");
    }
    
    #[test]
    fn test_is_object_detection_available() {
        // This test will pass regardless of whether model is downloaded
        let result = is_object_detection_available();
        assert!(result.is_ok());
        
        let available = result.unwrap();
        println!("Object detection available: {}", available);
    }
}


// Database persistence commands

/// Save detections for a photo to the database
#[tauri::command]
pub async fn save_detections(photo_path: String, detections: Vec<Detection>) -> Result<(), String> {
    update_database(|db| {
        db.add_detections(&photo_path, detections);
    })
}

/// Load detections for a photo from the database
#[tauri::command]
pub async fn load_detections(photo_path: String) -> Result<Vec<Detection>, String> {
    let db = get_database()?;
    Ok(db.get_detections(&photo_path))
}

/// Get all detected object classes in the database
#[tauri::command]
pub async fn get_detected_classes() -> Result<Vec<String>, String> {
    let db = get_database()?;
    Ok(db.get_detected_classes())
}

/// Filter photos by object classes (union logic)
#[tauri::command]
pub async fn filter_photos_by_objects(object_classes: Vec<String>) -> Result<Vec<String>, String> {
    let db = get_database()?;
    Ok(db.filter_photos_by_objects(&object_classes))
}

/// Get photo count for each object class
#[tauri::command]
pub async fn get_object_class_counts() -> Result<Vec<(String, usize)>, String> {
    let db = get_database()?;
    Ok(db.get_class_counts())
}

/// Remove detections for a photo
#[tauri::command]
pub async fn remove_detections(photo_path: String) -> Result<(), String> {
    update_database(|db| {
        db.remove_detections(&photo_path);
    })
}

/// Add a manual object tag
#[tauri::command]
pub async fn add_manual_object_tag(detection: Detection) -> Result<(), String> {
    update_database(|db| {
        db.add_manual_tag(detection);
    })
}

/// Remove an object detection by ID
#[tauri::command]
pub async fn remove_object_tag(detection_id: String) -> Result<(), String> {
    update_database(|db| {
        db.remove_detection(&detection_id);
    })
}


// Background detection worker commands

use crate::models::Photo;
use crate::object_detection_worker::{ObjectDetectionStatus, ObjectDetectionWorker};
use std::sync::Mutex;
use tauri::{AppHandle, State};

pub struct ObjectDetectionWorkerState {
    pub worker: Mutex<Option<ObjectDetectionWorker>>,
}

#[tauri::command]
pub async fn start_object_detection_batch(
    photos: Vec<Photo>,
    app_handle: AppHandle,
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<(), String> {
    let mut worker_guard = state
        .worker
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if worker_guard.is_none() {
        *worker_guard = Some(ObjectDetectionWorker::new());
    }

    let worker = worker_guard.as_mut().unwrap();
    worker.start(photos, app_handle)
}

#[tauri::command]
pub async fn pause_object_detection_batch(
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<(), String> {
    let worker_guard = state
        .worker
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if let Some(worker) = worker_guard.as_ref() {
        worker.pause()
    } else {
        Err("Worker not initialized".to_string())
    }
}

#[tauri::command]
pub async fn resume_object_detection_batch(
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<(), String> {
    let worker_guard = state
        .worker
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if let Some(worker) = worker_guard.as_ref() {
        worker.resume()
    } else {
        Err("Worker not initialized".to_string())
    }
}

#[tauri::command]
pub async fn stop_object_detection_batch(
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<(), String> {
    let mut worker_guard = state
        .worker
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if let Some(worker) = worker_guard.as_mut() {
        worker.stop()
    } else {
        Ok(())
    }
}

#[tauri::command]
pub async fn get_object_detection_status(
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<ObjectDetectionStatus, String> {
    let worker_guard = state
        .worker
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if let Some(worker) = worker_guard.as_ref() {
        worker.get_status()
    } else {
        Ok(ObjectDetectionStatus {
            is_running: false,
            is_paused: false,
            last_processed_index: 0,
        })
    }
}


// Semantic search commands

use crate::semantic_groups;

#[tauri::command]
pub async fn search_objects_semantic(query: String) -> Result<Vec<String>, String> {
    let all_classes = ObjectDetector::get_class_names();
    Ok(semantic_groups::search_objects(&query, &all_classes))
}

#[tauri::command]
pub async fn get_semantic_groups() -> Result<Vec<String>, String> {
    Ok(semantic_groups::get_semantic_groups())
}

#[tauri::command]
pub async fn get_semantic_group_classes(group_name: String) -> Result<Vec<String>, String> {
    semantic_groups::get_group_classes(&group_name)
        .ok_or_else(|| format!("Semantic group not found: {}", group_name))
}


// Activity suggestion and tagging commands

use crate::object_database::{ActivityTag, RejectedSuggestion};

/// Activity suggestion rules based on detected objects
fn suggest_activities(detected_classes: &[String]) -> Vec<(String, f32, Vec<String>)> {
    let mut suggestions = Vec::new();
    
    // Fishing activity
    if detected_classes.iter().any(|c| c == "boat") {
        let matching: Vec<String> = detected_classes.iter()
            .filter(|c| *c == "boat" || *c == "person")
            .cloned()
            .collect();
        if !matching.is_empty() {
            suggestions.push(("fishing".to_string(), 0.7, matching));
        }
    }
    
    // Cooking activity
    let cooking_objects = ["oven", "microwave", "bowl", "knife", "spoon", "fork"];
    let cooking_matches: Vec<String> = detected_classes.iter()
        .filter(|c| cooking_objects.contains(&c.as_str()))
        .cloned()
        .collect();
    if cooking_matches.len() >= 2 {
        suggestions.push(("cooking".to_string(), 0.8, cooking_matches));
    }
    
    // Dining activity
    let dining_objects = ["dining table", "chair", "fork", "knife", "spoon", "wine glass", "cup", "bowl"];
    let dining_matches: Vec<String> = detected_classes.iter()
        .filter(|c| dining_objects.contains(&c.as_str()))
        .cloned()
        .collect();
    if dining_matches.len() >= 3 {
        suggestions.push(("dining".to_string(), 0.85, dining_matches));
    }
    
    // Sports activity
    let sports_objects = ["sports ball", "frisbee", "skateboard", "surfboard", "tennis racket", "baseball bat", "baseball glove"];
    let sports_matches: Vec<String> = detected_classes.iter()
        .filter(|c| sports_objects.contains(&c.as_str()))
        .cloned()
        .collect();
    if !sports_matches.is_empty() {
        suggestions.push(("sports".to_string(), 0.9, sports_matches));
    }
    
    // Hiking/outdoor activity
    let outdoor_objects = ["backpack", "bench", "kite"];
    let outdoor_matches: Vec<String> = detected_classes.iter()
        .filter(|c| outdoor_objects.contains(&c.as_str()) || c.as_str() == "person")
        .cloned()
        .collect();
    if outdoor_matches.len() >= 2 {
        suggestions.push(("hiking".to_string(), 0.75, outdoor_matches));
    }
    
    // Beach activity
    if detected_classes.iter().any(|c| c.as_str() == "surfboard" || c.as_str() == "umbrella") {
        let beach_matches: Vec<String> = detected_classes.iter()
            .filter(|c| c.as_str() == "surfboard" || c.as_str() == "umbrella" || c.as_str() == "person")
            .cloned()
            .collect();
        suggestions.push(("beach".to_string(), 0.8, beach_matches));
    }
    
    // Working activity
    let work_objects = ["laptop", "keyboard", "mouse", "cell phone"];
    let work_matches: Vec<String> = detected_classes.iter()
        .filter(|c| work_objects.contains(&c.as_str()))
        .cloned()
        .collect();
    if work_matches.len() >= 2 {
        suggestions.push(("working".to_string(), 0.85, work_matches));
    }
    
    // Reading activity
    if detected_classes.iter().any(|c| c.as_str() == "book") {
        let reading_matches: Vec<String> = detected_classes.iter()
            .filter(|c| c.as_str() == "book" || c.as_str() == "person")
            .cloned()
            .collect();
        suggestions.push(("reading".to_string(), 0.9, reading_matches));
    }
    
    // Watching TV/entertainment
    if detected_classes.iter().any(|c| c.as_str() == "tv" || c.as_str() == "remote") {
        let tv_matches: Vec<String> = detected_classes.iter()
            .filter(|c| c.as_str() == "tv" || c.as_str() == "remote" || c.as_str() == "couch")
            .cloned()
            .collect();
        suggestions.push(("watching".to_string(), 0.85, tv_matches));
    }
    
    // Pet care
    if detected_classes.iter().any(|c| c.as_str() == "dog" || c.as_str() == "cat") {
        let pet_matches: Vec<String> = detected_classes.iter()
            .filter(|c| c.as_str() == "dog" || c.as_str() == "cat" || c.as_str() == "person")
            .cloned()
            .collect();
        suggestions.push(("pet_care".to_string(), 0.8, pet_matches));
    }
    
    suggestions
}

#[tauri::command]
pub async fn suggest_activities_for_photo(photo_path: String) -> Result<Vec<serde_json::Value>, String> {
    let db = get_database()?;
    
    // Get detections for this photo
    let detections = db.get_detections(&photo_path);
    
    if detections.is_empty() {
        return Ok(Vec::new());
    }
    
    // Get unique detected classes
    let mut detected_classes: Vec<String> = detections.iter()
        .map(|d| d.class_name.clone())
        .collect();
    detected_classes.sort();
    detected_classes.dedup();
    
    // Get activity suggestions
    let suggestions = suggest_activities(&detected_classes);
    
    // Check for rejected suggestions
    let rejected: Vec<String> = db.rejected_suggestions.iter()
        .filter(|r| r.photo_path == photo_path)
        .map(|r| r.activity_name.clone())
        .collect();
    
    // Check for existing tags
    let existing: Vec<String> = db.activity_tags.iter()
        .filter(|t| t.photo_path == photo_path)
        .map(|t| t.activity_name.clone())
        .collect();
    
    // Filter out rejected and existing
    let filtered_suggestions: Vec<serde_json::Value> = suggestions.into_iter()
        .filter(|(name, _, _)| !rejected.contains(name) && !existing.contains(name))
        .map(|(activity_name, confidence, matching_objects)| {
            serde_json::json!({
                "activity_name": activity_name,
                "confidence": confidence,
                "matching_objects": matching_objects
            })
        })
        .collect();
    
    Ok(filtered_suggestions)
}

#[tauri::command]
pub async fn get_activity_tags_for_photo(photo_path: String) -> Result<Vec<ActivityTag>, String> {
    let db = get_database()?;
    
    let tags: Vec<ActivityTag> = db.activity_tags.iter()
        .filter(|t| t.photo_path == photo_path)
        .cloned()
        .collect();
    
    Ok(tags)
}

#[tauri::command]
pub async fn add_activity_tag(
    photo_path: String,
    activity_name: String,
    is_manual: bool
) -> Result<(), String> {
    update_database(|db| {
        // Check if tag already exists
        let exists = db.activity_tags.iter()
            .any(|t| t.photo_path == photo_path && t.activity_name == activity_name);
        
        if !exists {
            let tag = ActivityTag {
                photo_path,
                activity_name,
                confidence: if is_manual { 1.0 } else { 0.8 },
                is_manual,
                created_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
            };
            db.activity_tags.push(tag);
        }
    })
}

#[tauri::command]
pub async fn remove_activity_tag(photo_path: String, activity_name: String) -> Result<(), String> {
    update_database(|db| {
        db.activity_tags.retain(|t| {
            !(t.photo_path == photo_path && t.activity_name == activity_name)
        });
    })
}

#[tauri::command]
pub async fn reject_activity_suggestion(
    photo_path: String,
    activity_name: String
) -> Result<(), String> {
    update_database(|db| {
        // Check if already rejected
        let exists = db.rejected_suggestions.iter()
            .any(|r| r.photo_path == photo_path && r.activity_name == activity_name);
        
        if !exists {
            let rejection = RejectedSuggestion {
                photo_path,
                activity_name,
                rejected_at: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
            };
            db.rejected_suggestions.push(rejection);
        }
    })
}


#[tauri::command]
pub async fn get_activity_counts() -> Result<Vec<(String, usize)>, String> {
    let db = get_database()?;
    
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    
    for tag in &db.activity_tags {
        *counts.entry(tag.activity_name.clone()).or_insert(0) += 1;
    }
    
    let mut result: Vec<(String, usize)> = counts.into_iter().collect();
    result.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by count descending
    
    Ok(result)
}
