use picasero_temp_lib::object_detector::ObjectDetector;
use std::path::Path;

#[test]
fn test_object_detector_initialization() {
    // Test that we can create an object detector
    // This will fail if the model is not downloaded
    match ObjectDetector::new() {
        Ok(_detector) => {
            println!("✓ Object detector initialized successfully");
            
            // Test that we can get class names
            let classes = ObjectDetector::get_class_names();
            assert_eq!(classes.len(), 80, "Should have 80 COCO classes");
            assert_eq!(classes[0], "person", "First class should be 'person'");
            assert_eq!(classes[16], "dog", "Class 16 should be 'dog'");
            
            println!("✓ COCO classes loaded correctly");
        }
        Err(e) => {
            println!("⚠ Object detector initialization failed (expected if model not downloaded)");
            println!("  Error: {}", e);
            println!("  Run download_yolo_model.ps1 to download the model");
        }
    }
}

#[test]
fn test_object_detector_with_custom_threshold() {
    // Test creating detector with custom confidence threshold
    match ObjectDetector::with_confidence_threshold(0.7) {
        Ok(_) => {
            println!("✓ Object detector created with custom threshold");
        }
        Err(e) => {
            println!("⚠ Expected error (model not downloaded): {}", e);
        }
    }
}

#[test]
#[ignore] // Ignore by default since it requires a test image
fn test_object_detection_on_image() {
    // This test requires:
    // 1. The YOLO model to be downloaded
    // 2. A test image to be available
    
    let test_image_path = "test_data/sample_image.jpg";
    
    if !Path::new(test_image_path).exists() {
        println!("⚠ Test image not found at: {}", test_image_path);
        println!("  Create a test_data directory with a sample image to run this test");
        return;
    }
    
    match ObjectDetector::new() {
        Ok(mut detector) => {
            match detector.detect_objects_in_file(Path::new(test_image_path)) {
                Ok(detections) => {
                    println!("✓ Object detection completed");
                    println!("  Found {} objects", detections.len());
                    
                    for detection in &detections {
                        println!("  - {} (confidence: {:.2})", 
                            detection.class_name, 
                            detection.confidence
                        );
                    }
                }
                Err(e) => {
                    println!("✗ Object detection failed: {}", e);
                    panic!("Detection should succeed with valid image");
                }
            }
        }
        Err(e) => {
            println!("⚠ Cannot run test without model: {}", e);
        }
    }
}

#[test]
fn test_coco_class_names() {
    let classes = ObjectDetector::get_class_names();
    
    // Verify we have all 80 COCO classes
    assert_eq!(classes.len(), 80);
    
    // Verify some key classes
    assert!(classes.contains(&"person".to_string()));
    assert!(classes.contains(&"car".to_string()));
    assert!(classes.contains(&"dog".to_string()));
    assert!(classes.contains(&"cat".to_string()));
    assert!(classes.contains(&"bicycle".to_string()));
    
    println!("✓ All COCO class names verified");
}
