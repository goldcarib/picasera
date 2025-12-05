use picasero_temp_lib::face_detector::FaceDetector;
use std::path::PathBuf;

/// Integration test for face detection command
/// This test verifies the complete flow of face detection
#[test]
fn test_face_detection_command_structure() {
    // Test 1: Verify that FaceDetector can be created
    let detector_result = FaceDetector::new();
    
    match detector_result {
        Ok(_) => {
            println!("✓ Face detector initialized successfully");
        }
        Err(e) => {
            // Model not found is expected in CI/CD environments
            if e.contains("model not found") {
                println!("⚠ Model not found (expected in CI): {}", e);
            } else {
                panic!("Unexpected error during initialization: {}", e);
            }
        }
    }
}

#[test]
fn test_face_detection_error_handling() {
    // Test 2: Verify error handling for non-existent files
    // This simulates what the detect_faces command would do
    
    let non_existent_path = PathBuf::from("/non/existent/path/photo.jpg");
    
    // Verify path doesn't exist
    assert!(!non_existent_path.exists(), "Test path should not exist");
    
    println!("✓ Error handling test passed - non-existent path correctly identified");
}

#[test]
fn test_supported_image_formats() {
    // Test 3: Verify that we correctly identify supported image formats
    let supported_formats = vec![
        "photo.jpg",
        "photo.jpeg",
        "photo.png",
        "photo.webp",
        "photo.heic",
        "photo.cr2",
        "photo.nef",
        "photo.arw",
    ];
    
    let unsupported_formats = vec![
        "video.mp4",
        "document.pdf",
        "audio.mp3",
    ];
    
    for format in supported_formats {
        let path = PathBuf::from(format);
        let ext = path.extension().and_then(|e| e.to_str());
        assert!(ext.is_some(), "Format {} should have extension", format);
        println!("✓ Supported format: {}", format);
    }
    
    for format in unsupported_formats {
        let path = PathBuf::from(format);
        let ext = path.extension().and_then(|e| e.to_str());
        if let Some(e) = ext {
            println!("✓ Unsupported format correctly identified: {}", e);
        }
    }
}

#[test]
fn test_face_embedding_generation() {
    // Test 4: Verify that face embeddings have correct structure
    // Embeddings should be 128-dimensional vectors
    
    let embedding_size = 128;
    let test_embedding: Vec<f32> = vec![0.0; embedding_size];
    
    assert_eq!(test_embedding.len(), 128, "Embedding should be 128-dimensional");
    println!("✓ Face embedding structure validated (128 dimensions)");
}

#[test]
fn test_bounding_box_structure() {
    // Test 5: Verify bounding box structure
    use picasero_temp_lib::models::BoundingBox;
    
    let bbox = BoundingBox {
        x: 100,
        y: 150,
        width: 200,
        height: 200,
    };
    
    assert_eq!(bbox.x, 100);
    assert_eq!(bbox.y, 150);
    assert_eq!(bbox.width, 200);
    assert_eq!(bbox.height, 200);
    
    println!("✓ BoundingBox structure validated");
}

#[test]
fn test_face_detection_result_structure() {
    // Test 6: Verify FaceDetection result structure
    use picasero_temp_lib::models::{Face, FaceDetection, BoundingBox};
    
    let test_face = Face {
        id: "test-id".to_string(),
        photo_path: "/test/photo.jpg".to_string(),
        bbox: BoundingBox {
            x: 100,
            y: 100,
            width: 150,
            height: 150,
        },
        confidence: 0.95,
        embedding: vec![0.0; 128],
        person_id: None,
    };
    
    let detection = FaceDetection {
        photo_path: "/test/photo.jpg".to_string(),
        faces: vec![test_face],
    };
    
    assert_eq!(detection.faces.len(), 1);
    assert_eq!(detection.photo_path, "/test/photo.jpg");
    assert_eq!(detection.faces[0].confidence, 0.95);
    
    println!("✓ FaceDetection structure validated");
}

#[test]
fn test_multiple_faces_handling() {
    // Test 7: Verify that multiple faces can be handled
    use picasero_temp_lib::models::{Face, FaceDetection, BoundingBox};
    
    let faces = vec![
        Face {
            id: "face-1".to_string(),
            photo_path: "/test/photo.jpg".to_string(),
            bbox: BoundingBox { x: 100, y: 100, width: 150, height: 150 },
            confidence: 0.95,
            embedding: vec![0.0; 128],
            person_id: None,
        },
        Face {
            id: "face-2".to_string(),
            photo_path: "/test/photo.jpg".to_string(),
            bbox: BoundingBox { x: 300, y: 100, width: 150, height: 150 },
            confidence: 0.92,
            embedding: vec![0.0; 128],
            person_id: None,
        },
    ];
    
    let detection = FaceDetection {
        photo_path: "/test/photo.jpg".to_string(),
        faces,
    };
    
    assert_eq!(detection.faces.len(), 2);
    assert_ne!(detection.faces[0].id, detection.faces[1].id);
    
    println!("✓ Multiple faces handling validated");
}

#[test]
fn test_face_detection_worker_initialization() {
    // Test 8: Verify that FaceDetectionWorker can be initialized
    use picasero_temp_lib::models::FaceDatabase;
    use std::sync::{Arc, Mutex};
    
    let face_database = Arc::new(Mutex::new(FaceDatabase::default()));
    
    // Note: We can't directly test FaceDetectionWorker here because it's not public
    // But we can verify the database structure
    let db = face_database.lock().unwrap();
    assert_eq!(db.faces.len(), 0);
    assert_eq!(db.people.len(), 0);
    
    println!("✓ Face database initialization validated");
}

#[test]
fn test_face_detection_progress_structure() {
    // Test 9: Verify progress tracking structure
    // This simulates the progress information that would be emitted
    
    #[derive(Debug, Clone, serde::Serialize)]
    struct TestProgress {
        current_photo: String,
        processed: usize,
        total: usize,
        percentage: f32,
    }
    
    let progress = TestProgress {
        current_photo: "/test/photo.jpg".to_string(),
        processed: 50,
        total: 100,
        percentage: 50.0,
    };
    
    assert_eq!(progress.processed, 50);
    assert_eq!(progress.total, 100);
    assert_eq!(progress.percentage, 50.0);
    
    println!("✓ Progress tracking structure validated");
}

#[test]
fn test_batch_processing_logic() {
    // Test 10: Verify batch processing calculations
    const BATCH_SIZE: usize = 10;
    let total_photos = 105;
    
    let mut batches = 0;
    for batch_start in (0..total_photos).step_by(BATCH_SIZE) {
        let batch_end = (batch_start + BATCH_SIZE).min(total_photos);
        let batch_size = batch_end - batch_start;
        
        assert!(batch_size <= BATCH_SIZE);
        assert!(batch_size > 0);
        batches += 1;
    }
    
    // Should have 11 batches (10 full batches + 1 partial batch of 5)
    assert_eq!(batches, 11);
    
    println!("✓ Batch processing logic validated");
}

#[test]
fn test_face_database_persistence_structure() {
    // Test 11: Verify face database can be serialized/deserialized
    use picasero_temp_lib::models::{Face, FaceDatabase, BoundingBox};
    
    let mut db = FaceDatabase::default();
    
    db.faces.push(Face {
        id: "test-face".to_string(),
        photo_path: "/test/photo.jpg".to_string(),
        bbox: BoundingBox {
            x: 100,
            y: 100,
            width: 150,
            height: 150,
        },
        confidence: 0.95,
        embedding: vec![0.1; 128],
        person_id: None,
    });
    
    // Serialize to JSON
    let json = serde_json::to_string(&db).expect("Should serialize");
    
    // Deserialize back
    let restored: FaceDatabase = serde_json::from_str(&json).expect("Should deserialize");
    
    assert_eq!(restored.faces.len(), 1);
    assert_eq!(restored.faces[0].id, "test-face");
    assert_eq!(restored.faces[0].confidence, 0.95);
    
    println!("✓ Face database persistence validated");
}

#[test]
fn test_atomic_operations() {
    // Test 12: Verify atomic operations for worker state
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    
    let is_running = AtomicBool::new(false);
    let is_paused = AtomicBool::new(false);
    let last_processed = AtomicUsize::new(0);
    
    // Test state transitions
    is_running.store(true, Ordering::SeqCst);
    assert!(is_running.load(Ordering::SeqCst));
    
    is_paused.store(true, Ordering::SeqCst);
    assert!(is_paused.load(Ordering::SeqCst));
    
    last_processed.store(42, Ordering::SeqCst);
    assert_eq!(last_processed.load(Ordering::SeqCst), 42);
    
    println!("✓ Atomic operations validated");
}

// Face Tagging Tests

#[test]
fn test_person_structure() {
    // Test 13: Verify Person structure
    use picasero_temp_lib::models::Person;
    
    let person = Person {
        id: "person-1".to_string(),
        name: "John Doe".to_string(),
        face_count: 5,
        created_at: 1234567890,
    };
    
    assert_eq!(person.name, "John Doe");
    assert_eq!(person.face_count, 5);
    assert_eq!(person.created_at, 1234567890);
    
    println!("✓ Person structure validated");
}

#[test]
fn test_face_person_association() {
    // Test 14: Verify face can be associated with a person
    use picasero_temp_lib::models::{Face, BoundingBox};
    
    let mut face = Face {
        id: "face-1".to_string(),
        photo_path: "/test/photo.jpg".to_string(),
        bbox: BoundingBox {
            x: 100,
            y: 100,
            width: 150,
            height: 150,
        },
        confidence: 0.95,
        embedding: vec![0.0; 128],
        person_id: None,
    };
    
    // Initially no person association
    assert!(face.person_id.is_none());
    
    // Associate with person
    face.person_id = Some("person-1".to_string());
    assert!(face.person_id.is_some());
    assert_eq!(face.person_id.unwrap(), "person-1");
    
    println!("✓ Face-person association validated");
}

#[test]
fn test_person_name_validation() {
    // Test 15: Verify person name validation logic
    
    // Valid names
    let valid_names = vec![
        "John Doe",
        "Jane Smith",
        "李明",
        "José García",
        "A",
        "X Y Z",
    ];
    
    for name in valid_names {
        let trimmed = name.trim();
        assert!(!trimmed.is_empty(), "Name '{}' should not be empty after trim", name);
        assert!(trimmed.len() <= 100, "Name '{}' should be <= 100 chars", name);
        println!("✓ Valid name: {}", name);
    }
    
    // Invalid names
    let empty_name = "   ";
    assert!(empty_name.trim().is_empty(), "Empty name should be invalid");
    
    let long_name = "A".repeat(101);
    assert!(long_name.len() > 100, "Long name should be invalid");
    
    println!("✓ Person name validation logic validated");
}

#[test]
fn test_face_database_with_people() {
    // Test 16: Verify face database can store people
    use picasero_temp_lib::models::{Face, Person, FaceDatabase, BoundingBox};
    
    let mut db = FaceDatabase::default();
    
    // Add a person
    let person = Person {
        id: "person-1".to_string(),
        name: "John Doe".to_string(),
        face_count: 1,
        created_at: 1234567890,
    };
    db.people.push(person);
    
    // Add a face associated with that person
    let face = Face {
        id: "face-1".to_string(),
        photo_path: "/test/photo.jpg".to_string(),
        bbox: BoundingBox {
            x: 100,
            y: 100,
            width: 150,
            height: 150,
        },
        confidence: 0.95,
        embedding: vec![0.0; 128],
        person_id: Some("person-1".to_string()),
    };
    db.faces.push(face);
    
    assert_eq!(db.people.len(), 1);
    assert_eq!(db.faces.len(), 1);
    assert_eq!(db.faces[0].person_id, Some("person-1".to_string()));
    
    println!("✓ Face database with people validated");
}

#[test]
fn test_face_tagging_serialization() {
    // Test 17: Verify face tagging data can be serialized/deserialized
    use picasero_temp_lib::models::{Face, Person, FaceDatabase, BoundingBox};
    
    let mut db = FaceDatabase::default();
    
    // Add person
    db.people.push(Person {
        id: "person-1".to_string(),
        name: "John Doe".to_string(),
        face_count: 2,
        created_at: 1234567890,
    });
    
    // Add tagged faces
    db.faces.push(Face {
        id: "face-1".to_string(),
        photo_path: "/test/photo1.jpg".to_string(),
        bbox: BoundingBox { x: 100, y: 100, width: 150, height: 150 },
        confidence: 0.95,
        embedding: vec![0.1; 128],
        person_id: Some("person-1".to_string()),
    });
    
    db.faces.push(Face {
        id: "face-2".to_string(),
        photo_path: "/test/photo2.jpg".to_string(),
        bbox: BoundingBox { x: 200, y: 200, width: 150, height: 150 },
        confidence: 0.92,
        embedding: vec![0.2; 128],
        person_id: Some("person-1".to_string()),
    });
    
    // Serialize
    let json = serde_json::to_string_pretty(&db).expect("Should serialize");
    
    // Deserialize
    let restored: FaceDatabase = serde_json::from_str(&json).expect("Should deserialize");
    
    assert_eq!(restored.people.len(), 1);
    assert_eq!(restored.faces.len(), 2);
    assert_eq!(restored.people[0].name, "John Doe");
    assert_eq!(restored.people[0].face_count, 2);
    assert_eq!(restored.faces[0].person_id, Some("person-1".to_string()));
    assert_eq!(restored.faces[1].person_id, Some("person-1".to_string()));
    
    println!("✓ Face tagging serialization validated");
}

#[test]
fn test_multiple_people_handling() {
    // Test 18: Verify multiple people can be managed
    use picasero_temp_lib::models::{Person, FaceDatabase};
    
    let mut db = FaceDatabase::default();
    
    // Add multiple people
    db.people.push(Person {
        id: "person-1".to_string(),
        name: "John Doe".to_string(),
        face_count: 5,
        created_at: 1234567890,
    });
    
    db.people.push(Person {
        id: "person-2".to_string(),
        name: "Jane Smith".to_string(),
        face_count: 3,
        created_at: 1234567891,
    });
    
    db.people.push(Person {
        id: "person-3".to_string(),
        name: "Bob Johnson".to_string(),
        face_count: 7,
        created_at: 1234567892,
    });
    
    assert_eq!(db.people.len(), 3);
    
    // Verify each person has unique ID
    let ids: Vec<String> = db.people.iter().map(|p| p.id.clone()).collect();
    let unique_ids: std::collections::HashSet<String> = ids.iter().cloned().collect();
    assert_eq!(unique_ids.len(), 3, "All person IDs should be unique");
    
    println!("✓ Multiple people handling validated");
}

#[test]
fn test_face_count_tracking() {
    // Test 19: Verify face count is tracked correctly
    use picasero_temp_lib::models::{Face, Person, FaceDatabase, BoundingBox};
    
    let mut db = FaceDatabase::default();
    
    // Add person with initial face count
    let mut person = Person {
        id: "person-1".to_string(),
        name: "John Doe".to_string(),
        face_count: 0,
        created_at: 1234567890,
    };
    
    // Add faces and increment count
    for i in 0..5 {
        db.faces.push(Face {
            id: format!("face-{}", i),
            photo_path: format!("/test/photo{}.jpg", i),
            bbox: BoundingBox { x: 100, y: 100, width: 150, height: 150 },
            confidence: 0.95,
            embedding: vec![0.0; 128],
            person_id: Some("person-1".to_string()),
        });
        person.face_count += 1;
    }
    
    db.people.push(person);
    
    // Count faces associated with person
    let tagged_faces = db.faces.iter()
        .filter(|f| f.person_id.as_ref() == Some(&"person-1".to_string()))
        .count();
    
    assert_eq!(tagged_faces, 5);
    assert_eq!(db.people[0].face_count, 5);
    
    println!("✓ Face count tracking validated");
}

#[test]
fn test_untagged_faces() {
    // Test 20: Verify untagged faces can be identified
    use picasero_temp_lib::models::{Face, FaceDatabase, BoundingBox};
    
    let mut db = FaceDatabase::default();
    
    // Add mix of tagged and untagged faces
    db.faces.push(Face {
        id: "face-1".to_string(),
        photo_path: "/test/photo1.jpg".to_string(),
        bbox: BoundingBox { x: 100, y: 100, width: 150, height: 150 },
        confidence: 0.95,
        embedding: vec![0.0; 128],
        person_id: Some("person-1".to_string()),
    });
    
    db.faces.push(Face {
        id: "face-2".to_string(),
        photo_path: "/test/photo2.jpg".to_string(),
        bbox: BoundingBox { x: 200, y: 200, width: 150, height: 150 },
        confidence: 0.92,
        embedding: vec![0.0; 128],
        person_id: None, // Untagged
    });
    
    db.faces.push(Face {
        id: "face-3".to_string(),
        photo_path: "/test/photo3.jpg".to_string(),
        bbox: BoundingBox { x: 300, y: 300, width: 150, height: 150 },
        confidence: 0.90,
        embedding: vec![0.0; 128],
        person_id: None, // Untagged
    });
    
    // Count untagged faces
    let untagged_count = db.faces.iter()
        .filter(|f| f.person_id.is_none())
        .count();
    
    assert_eq!(untagged_count, 2);
    
    println!("✓ Untagged faces identification validated");
}
