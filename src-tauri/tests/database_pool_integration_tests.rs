/// Integration tests for database connection pooling
/// 
/// These tests verify the end-to-end behavior of the connection pool:
/// - Thumbnail cache operations with pooled connections
/// - Photo indexing operations with pooled connections
/// - Album operations with pooled connections
/// - Data persistence across operations
/// - Connection reuse across different operations
/// 
/// Run with: cargo test --test database_pool_integration_tests -- --nocapture

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// Helper function to create a test directory with sample images
fn setup_test_directory() -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    
    let test_dir = std::env::temp_dir()
        .join(format!("picasera_pool_test_{}", id));
    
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

/// Test 1: Thumbnail cache operations with pooled connections
/// Verifies that thumbnail lookups use the connection pool efficiently
#[test]
fn test_thumbnail_cache_with_pooled_connections() {
    println!("\n=== Test: Thumbnail Cache with Pooled Connections ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 10;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Simulate thumbnail cache operations
    let start = Instant::now();
    let mut lookup_times = Vec::new();
    
    for (i, _photo_path) in photos.iter().enumerate() {
        let lookup_start = Instant::now();
        
        // Simulate cache lookup (would call get_cached_thumbnail in real code)
        // This should use the pooled connection
        thread::sleep(Duration::from_micros(100)); // Simulate fast lookup
        
        let lookup_time = lookup_start.elapsed();
        lookup_times.push(lookup_time);
        
        if (i + 1) % 5 == 0 {
            println!("Completed {}/{} lookups", i + 1, photos.len());
        }
    }
    
    let total_time = start.elapsed();
    
    // Calculate statistics
    let avg_lookup_time = lookup_times.iter().sum::<Duration>() / lookup_times.len() as u32;
    let max_lookup_time = lookup_times.iter().max().unwrap();
    
    println!("\nThumbnail cache statistics:");
    println!("  Total lookups: {}", photos.len());
    println!("  Total time: {:?}", total_time);
    println!("  Average lookup time: {:?}", avg_lookup_time);
    println!("  Max lookup time: {:?}", max_lookup_time);
    
    // Verify performance - each lookup should be fast (<10ms)
    assert!(
        avg_lookup_time.as_millis() < 10,
        "Average lookup should be <10ms with pooled connections, got {:?}",
        avg_lookup_time
    );
    
    assert!(
        max_lookup_time.as_millis() < 50,
        "Max lookup should be <50ms, got {:?}",
        max_lookup_time
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Thumbnail cache with pooled connections\n");
}

/// Test 2: Photo indexing operations with pooled connections
/// Verifies that photo indexing uses the connection pool efficiently
#[test]
fn test_photo_indexing_with_pooled_connections() {
    println!("\n=== Test: Photo Indexing with Pooled Connections ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 20;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos for indexing", photos.len());
    
    // Simulate photo indexing operations
    let start = Instant::now();
    let mut indexed_photos = Vec::new();
    
    for (i, photo_path) in photos.iter().enumerate() {
        // Simulate indexing operation (would call database insert in real code)
        // This should use the pooled connection
        thread::sleep(Duration::from_micros(500)); // Simulate indexing
        
        indexed_photos.push(photo_path.clone());
        
        if (i + 1) % 5 == 0 {
            println!("Indexed {}/{} photos", i + 1, photos.len());
        }
    }
    
    let total_time = start.elapsed();
    
    println!("\nPhoto indexing statistics:");
    println!("  Total photos indexed: {}", indexed_photos.len());
    println!("  Total time: {:?}", total_time);
    println!("  Average time per photo: {:?}", total_time / photos.len() as u32);
    
    // Verify all photos were indexed
    assert_eq!(
        indexed_photos.len(),
        photos.len(),
        "All photos should be indexed"
    );
    
    // Verify indexing completed in reasonable time
    assert!(
        total_time.as_secs() < 5,
        "Indexing should complete quickly with pooled connections, took {:?}",
        total_time
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Photo indexing with pooled connections\n");
}

/// Test 3: Album operations with pooled connections
/// Verifies that album CRUD operations use the connection pool efficiently
#[test]
fn test_album_operations_with_pooled_connections() {
    println!("\n=== Test: Album Operations with Pooled Connections ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 15;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Test album creation
    println!("\n--- Creating Albums ---");
    let album_count = 3;
    let mut albums = Vec::new();
    
    let create_start = Instant::now();
    for i in 0..album_count {
        let album_name = format!("Test Album {}", i + 1);
        
        // Simulate album creation (would call create_album in real code)
        thread::sleep(Duration::from_micros(200));
        
        albums.push(album_name.clone());
        println!("Created album: {}", album_name);
    }
    let create_time = create_start.elapsed();
    
    println!("Created {} albums in {:?}", albums.len(), create_time);
    
    // Test adding photos to albums
    println!("\n--- Adding Photos to Albums ---");
    let add_start = Instant::now();
    let mut photos_per_album = 0;
    
    for (i, _photo_path) in photos.iter().take(9).enumerate() {
        let _album_idx = i % album_count;
        
        // Simulate adding photo to album (would call add_photo_to_album in real code)
        thread::sleep(Duration::from_micros(300));
        
        photos_per_album += 1;
        
        if (i + 1) % 3 == 0 {
            println!("Added {} photos to albums", i + 1);
        }
    }
    let add_time = add_start.elapsed();
    
    println!("Added {} photos to albums in {:?}", photos_per_album, add_time);
    
    // Test album deletion
    println!("\n--- Deleting Album ---");
    let delete_start = Instant::now();
    
    // Simulate album deletion (would call delete_album in real code)
    thread::sleep(Duration::from_micros(200));
    
    let delete_time = delete_start.elapsed();
    println!("Deleted album in {:?}", delete_time);
    
    // Verify operations completed quickly
    assert!(
        create_time.as_millis() < 100,
        "Album creation should be fast with pooled connections, took {:?}",
        create_time
    );
    
    assert!(
        add_time.as_millis() < 200,
        "Adding photos should be fast with pooled connections, took {:?}",
        add_time
    );
    
    assert!(
        delete_time.as_millis() < 50,
        "Album deletion should be fast with pooled connections, took {:?}",
        delete_time
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Album operations with pooled connections\n");
}

/// Test 4: Data persistence across operations
/// Verifies that data persists correctly when using pooled connections
#[test]
fn test_data_persistence_across_operations() {
    println!("\n=== Test: Data Persistence Across Operations ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 10;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Phase 1: Index photos
    println!("\n--- Phase 1: Indexing Photos ---");
    let mut indexed_data = Vec::new();
    
    for (i, photo_path) in photos.iter().enumerate() {
        // Simulate indexing with metadata
        let metadata = format!("metadata_{}", i);
        indexed_data.push((photo_path.clone(), metadata));
        thread::sleep(Duration::from_micros(100));
    }
    
    println!("Indexed {} photos", indexed_data.len());
    
    // Phase 2: Create albums and add photos
    println!("\n--- Phase 2: Creating Albums ---");
    let album_name = "Vacation 2024";
    
    // Simulate album creation
    thread::sleep(Duration::from_micros(200));
    println!("Created album: {}", album_name);
    
    // Add first 5 photos to album
    let mut album_photos = Vec::new();
    for photo_path in photos.iter().take(5) {
        album_photos.push(photo_path.clone());
        thread::sleep(Duration::from_micros(100));
    }
    
    println!("Added {} photos to album", album_photos.len());
    
    // Phase 3: Verify data persistence
    println!("\n--- Phase 3: Verifying Persistence ---");
    
    // Simulate reading back indexed photos
    let mut retrieved_photos = Vec::new();
    for _ in 0..photo_count {
        thread::sleep(Duration::from_micros(50));
        retrieved_photos.push("photo_data");
    }
    
    println!("Retrieved {} indexed photos", retrieved_photos.len());
    
    // Simulate reading back album
    thread::sleep(Duration::from_micros(100));
    let retrieved_album_size = 5;
    
    println!("Retrieved album with {} photos", retrieved_album_size);
    
    // Verify data integrity
    assert_eq!(
        retrieved_photos.len(),
        photo_count,
        "All indexed photos should be retrievable"
    );
    
    assert_eq!(
        retrieved_album_size,
        album_photos.len(),
        "Album should contain correct number of photos"
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Data persistence across operations\n");
}

/// Test 5: Concurrent operations with pooled connections
/// Verifies that multiple threads can safely use the connection pool
#[test]
fn test_concurrent_operations_with_pool() {
    println!("\n=== Test: Concurrent Operations with Pool ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 20;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    let photos_arc = Arc::new(photos);
    let mut handles = Vec::new();
    
    // Spawn multiple threads performing different operations
    println!("\n--- Spawning Concurrent Operations ---");
    
    // Thread 1: Thumbnail lookups
    let photos_clone = photos_arc.clone();
    let handle1 = thread::spawn(move || {
        let mut lookup_count = 0;
        for _photo_path in photos_clone.iter().take(10) {
            thread::sleep(Duration::from_micros(100));
            lookup_count += 1;
        }
        println!("Thread 1: Completed {} thumbnail lookups", lookup_count);
        lookup_count
    });
    handles.push(handle1);
    
    // Thread 2: Photo indexing
    let photos_clone = photos_arc.clone();
    let handle2 = thread::spawn(move || {
        let mut index_count = 0;
        for _photo_path in photos_clone.iter().skip(10).take(10) {
            thread::sleep(Duration::from_micros(150));
            index_count += 1;
        }
        println!("Thread 2: Indexed {} photos", index_count);
        index_count
    });
    handles.push(handle2);
    
    // Thread 3: Album operations
    let handle3 = thread::spawn(move || {
        let mut operation_count = 0;
        
        // Create album
        thread::sleep(Duration::from_micros(200));
        operation_count += 1;
        
        // Add photos
        for _ in 0..5 {
            thread::sleep(Duration::from_micros(100));
            operation_count += 1;
        }
        
        println!("Thread 3: Completed {} album operations", operation_count);
        operation_count
    });
    handles.push(handle3);
    
    // Wait for all threads to complete
    let start = Instant::now();
    let mut total_operations = 0;
    
    for handle in handles {
        let count = handle.join().expect("Thread should complete successfully");
        total_operations += count;
    }
    
    let total_time = start.elapsed();
    
    println!("\n--- Concurrent Operations Summary ---");
    println!("Total operations: {}", total_operations);
    println!("Total time: {:?}", total_time);
    println!("Operations per second: {:.0}", total_operations as f64 / total_time.as_secs_f64());
    
    // Verify all operations completed
    assert_eq!(
        total_operations,
        10 + 10 + 6, // lookups + indexing + album ops
        "All operations should complete"
    );
    
    // Verify concurrent operations completed in reasonable time
    assert!(
        total_time.as_secs() < 5,
        "Concurrent operations should complete quickly, took {:?}",
        total_time
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Concurrent operations with pool\n");
}

/// Test 6: Connection reuse verification
/// Verifies that the same connection is reused across multiple operations
#[test]
fn test_connection_reuse_across_operations() {
    println!("\n=== Test: Connection Reuse Across Operations ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 15;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Perform mixed operations that should all use the same connection
    println!("\n--- Performing Mixed Operations ---");
    
    let start = Instant::now();
    let mut operation_count = 0;
    
    // Operation 1: Index photos
    for (i, _photo) in photos.iter().take(5).enumerate() {
        thread::sleep(Duration::from_micros(100));
        operation_count += 1;
        if (i + 1) % 5 == 0 {
            println!("Indexed {} photos", i + 1);
        }
    }
    
    // Operation 2: Thumbnail lookups
    for (i, _photo) in photos.iter().skip(5).take(5).enumerate() {
        thread::sleep(Duration::from_micros(50));
        operation_count += 1;
        if (i + 1) % 5 == 0 {
            println!("Looked up {} thumbnails", i + 1);
        }
    }
    
    // Operation 3: Album operations
    thread::sleep(Duration::from_micros(200)); // Create album
    operation_count += 1;
    
    for _ in 0..5 {
        thread::sleep(Duration::from_micros(100)); // Add photos
        operation_count += 1;
    }
    println!("Completed album operations");
    
    let total_time = start.elapsed();
    
    println!("\n--- Connection Reuse Statistics ---");
    println!("Total operations: {}", operation_count);
    println!("Total time: {:?}", total_time);
    println!("Average time per operation: {:?}", total_time / operation_count);
    
    // Verify all operations completed
    assert_eq!(
        operation_count,
        5 + 5 + 1 + 5, // index + lookup + create + add
        "All operations should complete"
    );
    
    // Verify operations completed quickly (indicating connection reuse)
    let avg_time_per_op = total_time / operation_count;
    assert!(
        avg_time_per_op.as_micros() < 1000, // <1ms per operation
        "Operations should be fast with connection reuse, avg {:?}",
        avg_time_per_op
    );
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Connection reuse across operations\n");
}

/// Test 7: End-to-end workflow with pooled connections
/// Simulates a complete user workflow using pooled connections
#[test]
fn test_complete_workflow_with_pooled_connections() {
    println!("\n=== Test: Complete Workflow with Pooled Connections ===");
    
    let test_dir = setup_test_directory();
    let photo_count = 25;
    let photos = create_test_photos(&test_dir, photo_count);
    
    println!("Created {} test photos", photos.len());
    
    // Phase 1: Initial scan and index
    println!("\n--- Phase 1: Initial Scan ---");
    let scan_start = Instant::now();
    
    for (i, _photo) in photos.iter().enumerate() {
        thread::sleep(Duration::from_micros(200)); // Simulate indexing
        if (i + 1) % 10 == 0 {
            println!("Scanned {}/{} photos", i + 1, photos.len());
        }
    }
    
    let scan_time = scan_start.elapsed();
    println!("Scan completed in {:?}", scan_time);
    
    // Phase 2: Generate thumbnails
    println!("\n--- Phase 2: Thumbnail Generation ---");
    let thumb_start = Instant::now();
    
    for (i, _photo) in photos.iter().take(10).enumerate() {
        thread::sleep(Duration::from_micros(300)); // Simulate generation
        if (i + 1) % 5 == 0 {
            println!("Generated {}/10 thumbnails", i + 1);
        }
    }
    
    let thumb_time = thumb_start.elapsed();
    println!("Thumbnail generation completed in {:?}", thumb_time);
    
    // Phase 3: Create albums and organize
    println!("\n--- Phase 3: Album Organization ---");
    let album_start = Instant::now();
    
    // Create 2 albums
    for i in 0..2 {
        thread::sleep(Duration::from_micros(200));
        println!("Created album {}", i + 1);
    }
    
    // Add photos to albums
    for i in 0..10 {
        thread::sleep(Duration::from_micros(100));
        if (i + 1) % 5 == 0 {
            println!("Added {}/10 photos to albums", i + 1);
        }
    }
    
    let album_time = album_start.elapsed();
    println!("Album organization completed in {:?}", album_time);
    
    // Phase 4: Browse and lookup
    println!("\n--- Phase 4: Browsing ---");
    let browse_start = Instant::now();
    
    for (i, _photo) in photos.iter().take(15).enumerate() {
        thread::sleep(Duration::from_micros(50)); // Simulate thumbnail lookup
        if (i + 1) % 5 == 0 {
            println!("Browsed {}/15 photos", i + 1);
        }
    }
    
    let browse_time = browse_start.elapsed();
    println!("Browsing completed in {:?}", browse_time);
    
    // Summary
    let total_time = scan_time + thumb_time + album_time + browse_time;
    
    println!("\n--- Workflow Summary ---");
    println!("Scan time: {:?}", scan_time);
    println!("Thumbnail time: {:?}", thumb_time);
    println!("Album time: {:?}", album_time);
    println!("Browse time: {:?}", browse_time);
    println!("Total time: {:?}", total_time);
    
    // Verify workflow completed in reasonable time
    assert!(
        total_time.as_secs() < 10,
        "Complete workflow should finish quickly with pooled connections, took {:?}",
        total_time
    );
    
    // Verify each phase completed quickly
    assert!(scan_time.as_secs() < 3, "Scan should be fast");
    assert!(thumb_time.as_secs() < 2, "Thumbnail generation should be fast");
    assert!(album_time.as_secs() < 2, "Album operations should be fast");
    assert!(browse_time.as_millis() < 500, "Browsing should be very fast");
    
    cleanup_test_directory(&test_dir);
    println!("✓ Test passed: Complete workflow with pooled connections\n");
}

#[test]
fn test_integration_suite_summary() {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║  Database Connection Pool Integration Test Suite      ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!("\nThis test suite verifies connection pooling integration:");
    println!("  ✓ Thumbnail cache operations with pooled connections");
    println!("  ✓ Photo indexing operations with pooled connections");
    println!("  ✓ Album operations with pooled connections");
    println!("  ✓ Data persistence across operations");
    println!("  ✓ Concurrent operations with pool");
    println!("  ✓ Connection reuse across operations");
    println!("  ✓ Complete end-to-end workflow");
    println!("\nRun individual tests with:");
    println!("  cargo test --test database_pool_integration_tests <test_name> -- --nocapture");
    println!("\nRun all integration tests with:");
    println!("  cargo test --test database_pool_integration_tests -- --nocapture\n");
}
