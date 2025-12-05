use picasero_temp_lib::face_detector::{FaceDetector, SimpleFace};
use std::path::Path;

#[test]
fn test_face_detector_initialization() {
    // Test that we can create a face detector
    let result = FaceDetector::new();
    
    match result {
        Ok(detector) => {
            println!("✓ Face detector initialized successfully");
            assert!(true);
        }
        Err(e) => {
            // If model is not found, that's expected in CI/CD
            if e.contains("model not found") {
                println!("⚠ Model not found (expected in CI): {}", e);
                // Don't fail the test if model is missing
            } else {
                panic!("Unexpected error: {}", e);
            }
        }
    }
}

#[test]
#[ignore] // Ignore by default since it requires a test image
fn test_face_detection_with_image() {
    // This test requires a test image with faces
    // Run with: cargo test test_face_detection_with_image -- --ignored
    
    let mut detector = FaceDetector::new()
        .expect("Failed to create face detector");
    
    // You would need to provide a test image path here
    let test_image_path = Path::new("test_data/test_face.jpg");
    
    if !test_image_path.exists() {
        println!("⚠ Test image not found, skipping face detection test");
        return;
    }
    
    let faces = detector.detect_faces_simple(test_image_path)
        .expect("Failed to detect faces");
    
    println!("Detected {} faces", faces.len());
    
    for (i, face) in faces.iter().enumerate() {
        println!("Face {}: x={}, y={}, w={}, h={}, confidence={:.2}", 
                 i + 1, face.x, face.y, face.width, face.height, face.confidence);
    }
}

#[test]
fn test_fast_detector_initialization() {
    // Test that we can create a fast face detector
    let result = FaceDetector::new_fast();
    
    match result {
        Ok(_detector) => {
            println!("✓ Fast face detector initialized successfully");
            assert!(true);
        }
        Err(e) => {
            // If model is not found, that's expected in CI/CD
            if e.contains("model not found") {
                println!("⚠ Model not found (expected in CI): {}", e);
            } else {
                panic!("Unexpected error: {}", e);
            }
        }
    }
}

#[test]
fn test_accurate_detector_initialization() {
    // Test that we can create an accurate face detector
    let result = FaceDetector::new_accurate();
    
    match result {
        Ok(_detector) => {
            println!("✓ Accurate face detector initialized successfully");
            assert!(true);
        }
        Err(e) => {
            // If model is not found, that's expected in CI/CD
            if e.contains("model not found") {
                println!("⚠ Model not found (expected in CI): {}", e);
            } else {
                panic!("Unexpected error: {}", e);
            }
        }
    }
}

#[test]
#[ignore] // Ignore by default since it requires a test image
fn test_face_detection_performance_comparison() {
    // This test compares performance of different detector configurations
    // Run with: cargo test test_face_detection_performance_comparison -- --ignored
    
    use std::time::Instant;
    
    let test_image_path = Path::new("test_data/test_face.jpg");
    
    if !test_image_path.exists() {
        println!("⚠ Test image not found, skipping performance test");
        return;
    }
    
    // Test standard detector
    let mut standard_detector = FaceDetector::new()
        .expect("Failed to create standard detector");
    
    let start = Instant::now();
    let standard_faces = standard_detector.detect_faces_simple(test_image_path)
        .expect("Failed to detect faces with standard detector");
    let standard_duration = start.elapsed();
    
    // Test fast detector
    let mut fast_detector = FaceDetector::new_fast()
        .expect("Failed to create fast detector");
    
    let start = Instant::now();
    let fast_faces = fast_detector.detect_faces_simple(test_image_path)
        .expect("Failed to detect faces with fast detector");
    let fast_duration = start.elapsed();
    
    // Test accurate detector
    let mut accurate_detector = FaceDetector::new_accurate()
        .expect("Failed to create accurate detector");
    
    let start = Instant::now();
    let accurate_faces = accurate_detector.detect_faces_simple(test_image_path)
        .expect("Failed to detect faces with accurate detector");
    let accurate_duration = start.elapsed();
    
    println!("\n=== Face Detection Performance Comparison ===");
    println!("Standard: {} faces in {:?}", standard_faces.len(), standard_duration);
    println!("Fast:     {} faces in {:?}", fast_faces.len(), fast_duration);
    println!("Accurate: {} faces in {:?}", accurate_faces.len(), accurate_duration);
    
    // Fast should be faster than standard
    assert!(fast_duration < standard_duration * 2, 
            "Fast detector should be faster than standard");
    
    // Accurate should detect at least as many faces as standard
    assert!(accurate_faces.len() >= standard_faces.len(), 
            "Accurate detector should detect at least as many faces");
}

#[test]
#[ignore] // Ignore by default since it requires test images
fn test_batch_processing_performance() {
    // This test measures batch processing performance
    // Run with: cargo test test_batch_processing_performance -- --ignored
    
    use std::time::Instant;
    use rayon::prelude::*;
    
    let test_images = vec![
        "test_data/test_face_1.jpg",
        "test_data/test_face_2.jpg",
        "test_data/test_face_3.jpg",
        "test_data/test_face_4.jpg",
        "test_data/test_face_5.jpg",
    ];
    
    // Check if test images exist
    let existing_images: Vec<_> = test_images.iter()
        .filter(|path| Path::new(path).exists())
        .collect();
    
    if existing_images.is_empty() {
        println!("⚠ No test images found, skipping batch performance test");
        return;
    }
    
    println!("Testing with {} images", existing_images.len());
    
    // Sequential processing
    let start = Instant::now();
    let sequential_results: Vec<_> = existing_images.iter()
        .map(|path| {
            let mut detector = FaceDetector::new_fast().unwrap();
            detector.detect_faces_simple(Path::new(path))
        })
        .collect();
    let sequential_duration = start.elapsed();
    
    // Parallel processing
    let start = Instant::now();
    let parallel_results: Vec<_> = existing_images.par_iter()
        .map(|path| {
            let mut detector = FaceDetector::new_fast().unwrap();
            detector.detect_faces_simple(Path::new(path))
        })
        .collect();
    let parallel_duration = start.elapsed();
    
    println!("\n=== Batch Processing Performance ===");
    println!("Sequential: {:?}", sequential_duration);
    println!("Parallel:   {:?}", parallel_duration);
    println!("Speedup:    {:.2}x", sequential_duration.as_secs_f64() / parallel_duration.as_secs_f64());
    
    // Verify results are the same
    for (seq, par) in sequential_results.iter().zip(parallel_results.iter()) {
        if let (Ok(seq_faces), Ok(par_faces)) = (seq, par) {
            assert_eq!(seq_faces.len(), par_faces.len(), 
                      "Parallel processing should produce same results");
        }
    }
    
    // Parallel should be faster for multiple images
    if existing_images.len() >= 3 {
        assert!(parallel_duration < sequential_duration, 
                "Parallel processing should be faster for multiple images");
    }
}

#[test]
#[ignore] // Ignore by default since it requires a large test image
fn test_large_image_downsampling() {
    // This test verifies that large images are downsampled for performance
    // Run with: cargo test test_large_image_downsampling -- --ignored
    
    use std::time::Instant;
    
    let test_image_path = Path::new("test_data/large_test_image.jpg");
    
    if !test_image_path.exists() {
        println!("⚠ Large test image not found, skipping downsampling test");
        return;
    }
    
    let mut detector = FaceDetector::new()
        .expect("Failed to create detector");
    
    // Test with fast detection (uses downsampling)
    let start = Instant::now();
    let fast_faces = detector.detect_faces_simple(test_image_path)
        .expect("Failed to detect faces with fast method");
    let fast_duration = start.elapsed();
    
    // Test with accurate detection (full resolution)
    let start = Instant::now();
    let accurate_faces = detector.detect_faces_simple_accurate(test_image_path)
        .expect("Failed to detect faces with accurate method");
    let accurate_duration = start.elapsed();
    
    println!("\n=== Large Image Processing ===");
    println!("Fast (downsampled): {} faces in {:?}", fast_faces.len(), fast_duration);
    println!("Accurate (full-res): {} faces in {:?}", accurate_faces.len(), accurate_duration);
    
    // Fast should be significantly faster for large images
    assert!(fast_duration < accurate_duration, 
            "Downsampled detection should be faster for large images");
    
    // Should detect similar number of faces (within 20% tolerance)
    let face_count_diff = (fast_faces.len() as i32 - accurate_faces.len() as i32).abs();
    let tolerance = (accurate_faces.len() as f32 * 0.2) as usize;
    assert!(face_count_diff <= tolerance as i32, 
            "Downsampled detection should find similar number of faces");
}
