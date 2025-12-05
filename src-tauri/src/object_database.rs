use crate::object_detector::Detection;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// Activity tag for a photo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityTag {
    pub photo_path: String,
    pub activity_name: String,
    pub confidence: f32,
    pub is_manual: bool,
    pub created_at: i64,
}

/// Rejected activity suggestion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectedSuggestion {
    pub photo_path: String,
    pub activity_name: String,
    pub rejected_at: i64,
}

/// Object detection database
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObjectDatabase {
    pub detections: Vec<Detection>,
    pub activity_tags: Vec<ActivityTag>,
    pub rejected_suggestions: Vec<RejectedSuggestion>,
}

/// Global database instance
static DATABASE: Mutex<Option<ObjectDatabase>> = Mutex::new(None);

impl ObjectDatabase {
    /// Get the path to the object database file
    fn get_database_path() -> Result<PathBuf, String> {
        let app_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;

        let db_dir = app_dir.join("picasera");
        fs::create_dir_all(&db_dir)
            .map_err(|e| format!("Failed to create database directory: {}", e))?;

        Ok(db_dir.join("objects.json"))
    }

    /// Load the database from disk
    pub fn load() -> Result<Self, String> {
        let path = Self::get_database_path()?;

        if !path.exists() {
            return Ok(ObjectDatabase::default());
        }

        let contents = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read database: {}", e))?;

        let database: ObjectDatabase = serde_json::from_str(&contents)
            .map_err(|e| format!("Failed to parse database: {}", e))?;

        Ok(database)
    }

    /// Save the database to disk
    pub fn save(&self) -> Result<(), String> {
        let path = Self::get_database_path()?;

        // Write to temp file first
        let temp_path = path.with_extension("tmp");
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize database: {}", e))?;

        fs::write(&temp_path, json)
            .map_err(|e| format!("Failed to write database: {}", e))?;

        // Atomic rename
        fs::rename(&temp_path, &path)
            .map_err(|e| format!("Failed to save database: {}", e))?;

        Ok(())
    }

    /// Add detections for a photo
    pub fn add_detections(&mut self, photo_path: &str, detections: Vec<Detection>) {
        // Remove existing detections for this photo
        self.detections.retain(|d| d.photo_path != photo_path);

        // Add new detections
        self.detections.extend(detections);
    }

    /// Get detections for a photo
    pub fn get_detections(&self, photo_path: &str) -> Vec<Detection> {
        self.detections
            .iter()
            .filter(|d| d.photo_path == photo_path)
            .cloned()
            .collect()
    }

    /// Remove detections for a photo
    pub fn remove_detections(&mut self, photo_path: &str) {
        self.detections.retain(|d| d.photo_path != photo_path);
    }

    /// Add a manual tag
    pub fn add_manual_tag(&mut self, detection: Detection) {
        // Remove existing detection with same ID if exists
        self.detections.retain(|d| d.id != detection.id);
        self.detections.push(detection);
    }

    /// Remove a detection by ID
    pub fn remove_detection(&mut self, detection_id: &str) {
        self.detections.retain(|d| d.id != detection_id);
    }

    /// Get all unique object classes detected
    pub fn get_detected_classes(&self) -> Vec<String> {
        let mut classes: Vec<String> = self
            .detections
            .iter()
            .map(|d| d.class_name.clone())
            .collect();

        classes.sort();
        classes.dedup();
        classes
    }

    /// Filter photos by object classes (union logic)
    pub fn filter_photos_by_objects(&self, object_classes: &[String]) -> Vec<String> {
        let mut photo_paths: Vec<String> = self
            .detections
            .iter()
            .filter(|d| object_classes.contains(&d.class_name))
            .map(|d| d.photo_path.clone())
            .collect();

        photo_paths.sort();
        photo_paths.dedup();
        photo_paths
    }

    /// Get photo count for each object class
    pub fn get_class_counts(&self) -> Vec<(String, usize)> {
        let mut counts = std::collections::HashMap::new();

        for detection in &self.detections {
            *counts.entry(detection.class_name.clone()).or_insert(0) += 1;
        }

        let mut result: Vec<(String, usize)> = counts.into_iter().collect();
        result.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by count descending
        result
    }
}

/// Get or load the global database
pub fn get_database() -> Result<ObjectDatabase, String> {
    let mut db_guard = DATABASE
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if db_guard.is_none() {
        *db_guard = Some(ObjectDatabase::load()?);
    }

    Ok(db_guard.as_ref().unwrap().clone())
}

/// Update the global database
pub fn update_database<F>(f: F) -> Result<(), String>
where
    F: FnOnce(&mut ObjectDatabase),
{
    let mut db_guard = DATABASE
        .lock()
        .map_err(|e| format!("Lock error: {}", e))?;

    if db_guard.is_none() {
        *db_guard = Some(ObjectDatabase::load()?);
    }

    let db = db_guard.as_mut().unwrap();
    f(db);
    db.save()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object_detector::BoundingBox;

    #[test]
    fn test_database_creation() {
        let db = ObjectDatabase::default();
        assert_eq!(db.detections.len(), 0);
        assert_eq!(db.activity_tags.len(), 0);
    }

    #[test]
    fn test_add_and_get_detections() {
        let mut db = ObjectDatabase::default();

        let detection = Detection {
            id: "test-1".to_string(),
            photo_path: "/path/to/photo.jpg".to_string(),
            class_name: "dog".to_string(),
            class_id: 16,
            bbox: BoundingBox {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 150.0,
            },
            confidence: 0.95,
            is_manual: false,
        };

        db.add_detections("/path/to/photo.jpg", vec![detection.clone()]);

        let detections = db.get_detections("/path/to/photo.jpg");
        assert_eq!(detections.len(), 1);
        assert_eq!(detections[0].class_name, "dog");
    }

    #[test]
    fn test_filter_photos_by_objects() {
        let mut db = ObjectDatabase::default();

        let detection1 = Detection {
            id: "test-1".to_string(),
            photo_path: "/photo1.jpg".to_string(),
            class_name: "dog".to_string(),
            class_id: 16,
            bbox: BoundingBox {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            confidence: 0.9,
            is_manual: false,
        };

        let detection2 = Detection {
            id: "test-2".to_string(),
            photo_path: "/photo2.jpg".to_string(),
            class_name: "cat".to_string(),
            class_id: 15,
            bbox: BoundingBox {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            confidence: 0.85,
            is_manual: false,
        };

        db.add_detections("/photo1.jpg", vec![detection1]);
        db.add_detections("/photo2.jpg", vec![detection2]);

        let filtered = db.filter_photos_by_objects(&["dog".to_string()]);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0], "/photo1.jpg");

        let filtered_multi = db.filter_photos_by_objects(&["dog".to_string(), "cat".to_string()]);
        assert_eq!(filtered_multi.len(), 2);
    }
}
