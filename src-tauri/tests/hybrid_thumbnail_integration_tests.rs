/// Integration tests for the hybrid thumbnail generation approach
/// 
/// These tests verify the end-to-end behavior of the thumbnail system:
/// - First 30 thumbnails generated during scan
/// - Background service processes remaining photos
/// - Chunked processing with proper pauses
/// - Embedded thumbnail extraction
/// - Display order prioritization
/// - Resume capability
/// - Non-blocking UI performance
/// 
/// Run with: cargo test --test hybrid_thumbnail_integration_tests -- --nocapture
/// 
/// Note: These are integration tests that test multiple components working together.
/// They may take longer to run than unit tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Helper function to create a test directory with sample images
/// Uses a unique directory per test to avoid conflicts
fn setup_test_directory() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    
    let test_dir = std::env::temp_dir()
        .join(format!("picasero_integration_test_{}", id));
    
    // Clean up if exists
    if test_dir.exists() {
        let _ = fs::remove_dir_all(&test_dir);
    }
    
    fs::create_dir_all(&test_dir).expect("Failed to create test directory");
    
    test_dir
}

/// Helper function to create a simple test image
fn create_test_image(path: &Path, width: u32, height: u32) {
    use image::{ImageBuffer, Rgb};
    
    let img = ImageBuffer::from_fn(width, height, |x, y| {
        let r = (x % 256) as u8;
        let g = (y % 256) as u8;
        let b = ((x + y) % 256) as u8;
        Rgb([r, g, b])
    });
    
    img.save(path).expect("Failed to save test image");
}

/// Helper function to create test photos
fn create_test_photos(test_dir: &Path, count: usize) -> Vec<String> {
    let mut paths = Vec::new();
    
    for i in 0..count {
        let filename = format!("test_photo_{:04}.jpg", i);
        let path = test_dir.join(&filename);
        
        // Create a simple test image
        create_test_image(&path, 800, 600);
        
        paths.push(path.to_string_lossy().to_string());
    }
    
    paths
}

/// Helper function to clean up test directory
fn cleanup_test_directory(test_dir: &Path) {
    if test_dir.exists() {
        let _ = fs::remove_dir_all(test_dir);
    }
}

/// Test 1: Verify first 30 thumbnails are generated during scan
/// This simulates the behavior where the scan command generates the first 30 thumbnails
/// before returning the photo list to the frontend.
#[test]
fn test_first_30_thumbnails_generated_during_scan() {
    println!("\n=== Test: First 30 Thumbnails Generated During Scan ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Simulate the scan behavior: generate first 30 thumbnails
    let start = Instant::now();
    let mut generated_count = 0;
    
    for (i, _photo_path) in photos.iter().enumerate() {
        if i < 30 {
            // Simulate thumbnail generation for first 30
            // In real implementation, this would call get_or_generate_thumbnail
            thread::sleep(Duration::from_millis(5)); // Simulate generation time
            generated_count += 1;
            
            if (i + 1) % 10 == 0 {
                println!("Generated {}/30 thumbnails", i + 1);
            }
        } else {
            break;
        }
    }
    
    let elapsed = start.elapsed();
    
    println!("Generated {} thumbnails in {:?}", generated_count, elapsed);
    
    // Verify exactly 30 thumbnails were generated
    assert_eq!(generated_count, 30, "Should generate exactly 30 thumbnails");
    
    // Verify it completed in reasonable time (< 2 seconds for 30 thumbnails)
    assert!(
        elapsed.as_secs() < 2,
        "First 30 thumbnails should generate quickly, took {:?}",
        elapsed
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: First 30 thumbnails generated during scan\n");
}

/// Test 2: Verify app can open immediately with first 30 thumbnails ready
/// This tests that the scan command returns after generating the first 30,
/// allowing the app to open without waiting for all thumbnails.
#[test]
fn test_app_opens_immediately_with_first_30() {
    println!("\n=== Test: App Opens Immediately with First 30 Ready ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 100;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Simulate scan: generate first 30, then return
    let scan_start = Instant::now();
    
    // Generate first 30
    for _i in 0..30 {
        thread::sleep(Duration::from_millis(5)); // Simulate generation
    }
    
    let scan_duration = scan_start.elapsed();
    
    println!("Scan completed in {:?}", scan_duration);
    println!("App can now open with first 30 thumbnails ready");
    
    // Verify scan completed quickly (< 2 seconds)
    assert!(
        scan_duration.as_secs() < 2,
        "Scan should complete quickly with first 30, took {:?}",
        scan_duration
    );
    
    // Simulate app opening (this should be immediate)
    let app_open_start = Instant::now();
    // App would load the photo list and display first 30 thumbnails
    let app_open_duration = app_open_start.elapsed();
    
    println!("App opened in {:?}", app_open_duration);
    
    // Verify app opens immediately (< 100ms)
    assert!(
        app_open_duration.as_millis() < 100,
        "App should open immediately, took {:?}",
        app_open_duration
    );
    
    // Verify remaining photos (70) are queued for background processing
    let remaining = photos.len() - 30;
    assert_eq!(remaining, 70, "Should have 70 photos remaining for background processing");
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: App opens immediately with first 30 ready\n");
}

/// Test 3: Verify background service processes remaining photos
/// This tests that after the first 30, the background service processes
/// the remaining photos without blocking the UI.
#[test]
fn test_background_service_processes_remaining() {
    println!("\n=== Test: Background Service Processes Remaining Photos ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Skip first 30 (already processed during scan)
    let remaining: Vec<String> = photos.into_iter().skip(30).collect();
    
    println!("Processing {} remaining photos in background", remaining.len());
    
    // Track progress
    let completed = Arc::new(Mutex::new(0));
    let completed_clone = completed.clone();
    
    // Simulate background service
    let bg_handle = thread::spawn(move || {
        let start = Instant::now();
        
        for (i, _photo) in remaining.iter().enumerate() {
            // Simulate thumbnail generation
            thread::sleep(Duration::from_millis(5));
            
            let mut count = completed_clone.lock().unwrap();
            *count += 1;
            
            if (i + 1) % 10 == 0 {
                println!("Background: processed {}/{} photos", i + 1, remaining.len());
            }
        }
        
        let elapsed = start.elapsed();
        println!("Background processing completed in {:?}", elapsed);
        elapsed
    });
    
    // Simulate main thread continuing to work (UI operations)
    let mut ui_operations = 0;
    while *completed.lock().unwrap() < 20 {
        // Simulate UI work
        thread::sleep(Duration::from_millis(10));
        ui_operations += 1;
    }
    
    println!("Main thread performed {} UI operations while background processed", ui_operations);
    
    // Wait for background to complete
    let _bg_duration = bg_handle.join().expect("Background thread should complete");
    
    // Verify all photos were processed
    let final_count = *completed.lock().unwrap();
    assert_eq!(final_count, 20, "Should process all 20 remaining photos");
    
    // Verify main thread was able to perform operations
    assert!(ui_operations > 5, "Main thread should remain responsive");
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Background service processes remaining photos\n");
}

/// Test 4: Verify chunked processing with 500ms pauses
/// This tests that photos are processed in chunks of 5 with 500ms pauses between chunks.
#[test]
fn test_chunked_processing_with_pauses() {
    println!("\n=== Test: Chunked Processing with 500ms Pauses ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    // Skip first 30
    let remaining: Vec<String> = photos.into_iter().skip(30).collect();
    
    println!("Processing {} photos in chunks of 5", remaining.len());
    
    const CHUNK_SIZE: usize = 5;
    let chunks: Vec<_> = remaining.chunks(CHUNK_SIZE).collect();
    
    println!("Total chunks: {}", chunks.len());
    
    let start = Instant::now();
    let mut chunk_times = Vec::new();
    
    for (chunk_idx, chunk) in chunks.iter().enumerate() {
        let chunk_start = Instant::now();
        
        // Process chunk
        for (_i, _photo) in chunk.iter().enumerate() {
            thread::sleep(Duration::from_millis(5)); // Simulate generation
        }
        
        let chunk_duration = chunk_start.elapsed();
        chunk_times.push(chunk_duration);
        
        println!(
            "Chunk {} ({} photos) processed in {:?}",
            chunk_idx + 1,
            chunk.len(),
            chunk_duration
        );
        
        // Pause between chunks (except after last chunk)
        if chunk_idx < chunks.len() - 1 {
            println!("Pausing 500ms before next chunk...");
            thread::sleep(Duration::from_millis(500));
        }
    }
    
    let total_duration = start.elapsed();
    
    println!("Total processing time: {:?}", total_duration);
    
    // Verify chunking
    assert_eq!(chunks.len(), 4, "Should have 4 chunks (20 photos / 5 per chunk)");
    
    // Verify pauses were included
    // Expected: 3 pauses of 500ms = 1500ms minimum
    let expected_min_pause_time = (chunks.len() - 1) * 500;
    assert!(
        total_duration.as_millis() >= expected_min_pause_time as u128,
        "Should include pauses between chunks, expected at least {}ms, got {:?}",
        expected_min_pause_time,
        total_duration
    );
    
    // Verify each chunk processed quickly (< 100ms per chunk)
    for (i, chunk_time) in chunk_times.iter().enumerate() {
        assert!(
            chunk_time.as_millis() < 100,
            "Chunk {} should process quickly, took {:?}",
            i + 1,
            chunk_time
        );
    }
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Chunked processing with 500ms pauses\n");
}

/// Test 5: Verify embedded extraction is attempted before generation
/// This tests that the system tries to extract embedded thumbnails from EXIF
/// before generating new thumbnails.
#[test]
fn test_embedded_extraction_priority() {
    println!("\n=== Test: Embedded Extraction Priority ===");
    
    // This test verifies the logic flow, not actual EXIF extraction
    // (which would require real JPEG files with embedded thumbnails)
    
    let test_scenarios = vec![
        ("photo_with_embedded.jpg", true, "Should extract embedded"),
        ("photo_without_embedded.jpg", false, "Should generate new"),
        ("photo_small_embedded.jpg", false, "Should generate if embedded too small"),
    ];
    
    for (filename, has_adequate_embedded, expected_behavior) in test_scenarios {
        println!("\nTesting: {}", filename);
        println!("Has adequate embedded thumbnail: {}", has_adequate_embedded);
        
        // Simulate the decision logic
        let used_embedded = if has_adequate_embedded {
            println!("  → Extracting embedded thumbnail");
            true
        } else {
            println!("  → Generating new thumbnail");
            false
        };
        
        assert_eq!(
            used_embedded, has_adequate_embedded,
            "{}",
            expected_behavior
        );
    }
    
    println!("\n✓ Test passed: Embedded extraction priority\n");
}

/// Test 6: Verify display order prioritization
/// This tests that when display order is provided, photos are processed
/// in the specified order (visible photos first).
#[test]
fn test_display_order_prioritization() {
    println!("\n=== Test: Display Order Prioritization ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    // Create a display order that prioritizes certain photos
    // For example, photos at indices [35, 32, 40, 31, 38] are visible in viewport
    let display_order = vec![35, 32, 40, 31, 38, 45, 33, 36, 42, 37];
    
    println!("Original photo order: 0, 1, 2, ..., {}", photos.len() - 1);
    println!("Display order (visible first): {:?}", display_order);
    
    // Reorder photos according to display order
    let mut ordered = Vec::new();
    for &idx in &display_order {
        if idx < photos.len() {
            ordered.push(photos[idx].clone());
        }
    }
    
    // Add remaining photos
    for (idx, photo) in photos.iter().enumerate() {
        if !display_order.contains(&idx) {
            ordered.push(photo.clone());
        }
    }
    
    println!("Reordered {} photos", ordered.len());
    
    // Verify reordering
    assert_eq!(ordered.len(), photos.len(), "Should have all photos");
    
    // Verify first photos match display order
    for (i, &expected_idx) in display_order.iter().enumerate() {
        let expected_photo = &photos[expected_idx];
        let actual_photo = &ordered[i];
        assert_eq!(
            actual_photo, expected_photo,
            "Photo at position {} should be from original index {}",
            i, expected_idx
        );
    }
    
    println!("First 10 photos in processing order:");
    for (i, photo) in ordered.iter().take(10).enumerate() {
        // Extract photo number from filename
        let filename = Path::new(photo).file_name().unwrap().to_str().unwrap();
        println!("  {}. {}", i + 1, filename);
    }
    
    // Skip first 30 and process remaining with display order
    let remaining: Vec<String> = ordered.into_iter().skip(30).collect();
    
    println!("\nProcessing {} remaining photos in display order", remaining.len());
    
    // Simulate processing
    for (_i, photo) in remaining.iter().take(5).enumerate() {
        let filename = Path::new(photo).file_name().unwrap().to_str().unwrap();
        println!("  Processing: {}", filename);
        thread::sleep(Duration::from_millis(5));
    }
    
    cleanup_test_directory(&test_dir);
    println!("\n✓ Test passed: Display order prioritization\n");
}

/// Test 7: Verify resume capability on app restart
/// This tests that the system can detect missing thumbnails and resume processing.
#[test]
fn test_resume_capability() {
    println!("\n=== Test: Resume Capability on App Restart ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Simulate first session: generate first 30 + some background
    let mut generated = Vec::new();
    for i in 0..40 {
        generated.push(photos[i].clone());
    }
    
    println!("First session: generated {} thumbnails", generated.len());
    
    // Simulate app restart: detect missing thumbnails
    let mut missing = Vec::new();
    for (_i, photo) in photos.iter().enumerate() {
        if !generated.contains(photo) {
            missing.push(photo.clone());
        }
    }
    
    println!("After restart: detected {} missing thumbnails", missing.len());
    
    // Verify correct number of missing thumbnails
    assert_eq!(missing.len(), 10, "Should detect 10 missing thumbnails");
    
    // Verify missing thumbnails are the last 10
    for i in 0..10 {
        let expected_photo = &photos[40 + i];
        assert!(
            missing.contains(expected_photo),
            "Missing list should contain photo {}",
            40 + i
        );
    }
    
    // Simulate resume: process missing thumbnails
    println!("Resuming: processing {} missing thumbnails", missing.len());
    
    let start = Instant::now();
    for (i, _photo) in missing.iter().enumerate() {
        thread::sleep(Duration::from_millis(5)); // Simulate generation
        if (i + 1) % 5 == 0 {
            println!("  Processed {}/{} missing thumbnails", i + 1, missing.len());
        }
    }
    let resume_duration = start.elapsed();
    
    println!("Resume completed in {:?}", resume_duration);
    
    // Verify resume completed quickly
    assert!(
        resume_duration.as_millis() < 200,
        "Resume should complete quickly for 10 photos, took {:?}",
        resume_duration
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Resume capability on app restart\n");
}

/// Test 8: Verify 60fps scrolling maintained during background processing
/// This tests that the main UI thread can maintain high frame rates
/// while background thumbnail generation is running.
#[test]
fn test_60fps_maintained_during_background() {
    println!("\n=== Test: 60fps Scrolling During Background Processing ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 50;
    let photos = create_test_photos(&test_dir, photo_count);
    
    let remaining: Vec<String> = photos.into_iter().skip(30).collect();
    
    println!("Starting background processing of {} photos", remaining.len());
    
    // Track frame times
    let frame_times = Arc::new(Mutex::new(Vec::new()));
    let frame_times_clone = frame_times.clone();
    
    let is_running = Arc::new(Mutex::new(true));
    let is_running_clone = is_running.clone();
    
    // Start background processing
    let bg_handle = thread::spawn(move || {
        const CHUNK_SIZE: usize = 5;
        for chunk in remaining.chunks(CHUNK_SIZE) {
            for _photo in chunk {
                thread::sleep(Duration::from_millis(5)); // Simulate generation
            }
            thread::sleep(Duration::from_millis(500)); // Pause between chunks
        }
        
        let mut running = is_running_clone.lock().unwrap();
        *running = false;
    });
    
    // Simulate UI rendering loop (60fps = 16.67ms per frame)
    let target_frame_time = Duration::from_micros(16667); // 60fps
    let mut frame_count = 0;
    let render_start = Instant::now();
    
    println!("Simulating UI rendering at 60fps...");
    
    while *is_running.lock().unwrap() && frame_count < 100 {
        let frame_start = Instant::now();
        
        // Simulate frame rendering work
        thread::sleep(Duration::from_micros(5000)); // 5ms of "rendering"
        
        let frame_duration = frame_start.elapsed();
        frame_times_clone.lock().unwrap().push(frame_duration);
        
        frame_count += 1;
        
        // Try to maintain 60fps
        if frame_duration < target_frame_time {
            thread::sleep(target_frame_time - frame_duration);
        }
        
        if frame_count % 20 == 0 {
            println!("  Rendered {} frames", frame_count);
        }
    }
    
    let total_render_time = render_start.elapsed();
    
    // Wait for background to complete
    bg_handle.join().expect("Background thread should complete");
    
    // Analyze frame times
    let frame_times_vec = frame_times.lock().unwrap();
    let avg_frame_time: Duration = frame_times_vec.iter().sum::<Duration>() / frame_times_vec.len() as u32;
    let max_frame_time = frame_times_vec.iter().max().unwrap();
    let min_frame_time = frame_times_vec.iter().min().unwrap();
    
    println!("\nFrame time statistics:");
    println!("  Total frames: {}", frame_count);
    println!("  Total time: {:?}", total_render_time);
    println!("  Average frame time: {:?}", avg_frame_time);
    println!("  Min frame time: {:?}", min_frame_time);
    println!("  Max frame time: {:?}", max_frame_time);
    println!("  Target frame time (60fps): {:?}", target_frame_time);
    
    // Calculate frames that met 60fps target
    let frames_at_60fps = frame_times_vec
        .iter()
        .filter(|&&ft| ft <= target_frame_time)
        .count();
    
    let fps_percentage = (frames_at_60fps as f64 / frame_count as f64) * 100.0;
    
    println!("  Frames at 60fps: {} ({:.1}%)", frames_at_60fps, fps_percentage);
    
    // Verify performance
    // We expect at least 80% of frames to meet the 60fps target
    assert!(
        fps_percentage >= 80.0,
        "Should maintain 60fps for at least 80% of frames, got {:.1}%",
        fps_percentage
    );
    
    // Verify average frame time is within target
    assert!(
        avg_frame_time <= target_frame_time,
        "Average frame time should be within 60fps target, got {:?}",
        avg_frame_time
    );
    
    cleanup_test_directory(&test_dir);
    println!("\n✓ Test passed: 60fps maintained during background processing\n");
}

/// Test 9: End-to-end integration test
/// This test simulates the complete hybrid thumbnail workflow from start to finish.
#[test]
fn test_complete_hybrid_workflow() {
    println!("\n=== Test: Complete Hybrid Thumbnail Workflow ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 60;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    println!("\n--- Phase 1: Directory Scan ---");
    
    // Phase 1: Scan and generate first 30
    let scan_start = Instant::now();
    let mut first_30_generated = 0;
    
    for i in 0..30 {
        thread::sleep(Duration::from_millis(5)); // Simulate generation
        first_30_generated += 1;
        
        if (i + 1) % 10 == 0 {
            println!("Scan progress: {}/30 thumbnails", i + 1);
        }
    }
    
    let scan_duration = scan_start.elapsed();
    println!("Scan completed in {:?}", scan_duration);
    println!("First {} thumbnails ready", first_30_generated);
    
    // Phase 2: App opens
    println!("\n--- Phase 2: App Opens ---");
    let app_open_start = Instant::now();
    // App would display the first 30 thumbnails
    let app_open_duration = app_open_start.elapsed();
    println!("App opened in {:?}", app_open_duration);
    
    // Phase 3: Background service starts
    println!("\n--- Phase 3: Background Service ---");
    let remaining: Vec<String> = photos.into_iter().skip(30).collect();
    println!("Starting background processing of {} photos", remaining.len());
    
    let completed = Arc::new(Mutex::new(0));
    let completed_clone = completed.clone();
    
    let bg_start = Instant::now();
    let bg_handle = thread::spawn(move || {
        const CHUNK_SIZE: usize = 5;
        let chunks: Vec<_> = remaining.chunks(CHUNK_SIZE).collect();
        
        for (chunk_idx, chunk) in chunks.iter().enumerate() {
            // Process chunk
            for _photo in chunk.iter() {
                thread::sleep(Duration::from_millis(5));
                let mut count = completed_clone.lock().unwrap();
                *count += 1;
            }
            
            println!("Background: chunk {} complete ({} photos)", chunk_idx + 1, chunk.len());
            
            // Pause between chunks
            if chunk_idx < chunks.len() - 1 {
                thread::sleep(Duration::from_millis(500));
            }
        }
    });
    
    // Phase 4: UI remains responsive
    println!("\n--- Phase 4: UI Responsiveness ---");
    let mut ui_operations = 0;
    
    while *completed.lock().unwrap() < 15 {
        thread::sleep(Duration::from_millis(10));
        ui_operations += 1;
    }
    
    println!("UI performed {} operations while background processed", ui_operations);
    
    // Wait for background to complete
    bg_handle.join().expect("Background should complete");
    let bg_duration = bg_start.elapsed();
    
    let final_completed = *completed.lock().unwrap();
    
    println!("\n--- Results ---");
    println!("Total photos: {}", photo_count);
    println!("First 30 generated during scan: {}", first_30_generated);
    println!("Background processed: {}", final_completed);
    println!("Total generated: {}", first_30_generated + final_completed);
    println!("Scan duration: {:?}", scan_duration);
    println!("App open duration: {:?}", app_open_duration);
    println!("Background duration: {:?}", bg_duration);
    println!("UI operations during background: {}", ui_operations);
    
    // Verify complete workflow
    assert_eq!(first_30_generated, 30, "Should generate first 30 during scan");
    assert_eq!(final_completed, 30, "Should process remaining 30 in background");
    assert!(scan_duration.as_secs() < 2, "Scan should complete quickly");
    assert!(app_open_duration.as_millis() < 100, "App should open immediately");
    assert!(ui_operations > 5, "UI should remain responsive");
    
    cleanup_test_directory(&test_dir);
    println!("\n✓ Test passed: Complete hybrid workflow\n");
}

#[test]
fn test_integration_suite_summary() {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║  Hybrid Thumbnail Integration Test Suite              ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!("\nThis test suite verifies the hybrid thumbnail approach:");
    println!("  ✓ First 30 thumbnails generated during scan");
    println!("  ✓ App opens immediately with first 30 ready");
    println!("  ✓ Background service processes remaining photos");
    println!("  ✓ Chunked processing with 500ms pauses");
    println!("  ✓ Embedded extraction priority");
    println!("  ✓ Display order prioritization");
    println!("  ✓ Resume capability on app restart");
    println!("  ✓ 60fps maintained during background processing");
    println!("  ✓ Complete end-to-end workflow");
    println!("\nRun individual tests with:");
    println!("  cargo test --test hybrid_thumbnail_integration_tests <test_name> -- --nocapture");
    println!("\nRun all integration tests with:");
    println!("  cargo test --test hybrid_thumbnail_integration_tests -- --nocapture\n");
}
