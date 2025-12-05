/// Performance testing utilities for thumbnail optimization
/// 
/// This module provides tools to measure and validate performance targets:
/// - Thumbnail generation time
/// - Batch processing performance
/// - Memory usage during operations
/// - Cache operations speed
/// 
/// Performance Targets (from design.md):
/// - Thumbnail Generation: < 50ms per thumbnail (average)
/// - Cache Lookup: < 1ms per lookup
/// - Batch Generation (100 photos): < 5 seconds on modern hardware
/// - Memory Usage: < 500MB for thumbnail generation
/// - Startup Time: < 500ms to display first screen of cached thumbnails

use std::time::{Duration, Instant};
use std::path::{Path, PathBuf};
use std::fs;
use image::DynamicImage;

/// Performance test result
#[derive(Debug, Clone)]
pub struct PerformanceResult {
    pub test_name: String,
    pub duration: Duration,
    pub operations: usize,
    pub avg_time_ms: f64,
    pub passed: bool,
    pub target_ms: f64,
}

impl PerformanceResult {
    pub fn print(&self) {
        let status = if self.passed { "✓ PASS" } else { "✗ FAIL" };
        println!(
            "{} {}: {:.2}ms avg ({} ops, {:.2}ms total) - Target: {:.2}ms",
            status,
            self.test_name,
            self.avg_time_ms,
            self.operations,
            self.duration.as_secs_f64() * 1000.0,
            self.target_ms
        );
    }
}

/// Creates test images in a temporary directory
pub fn create_test_images(count: usize, width: u32, height: u32) -> Result<Vec<PathBuf>, String> {
    let temp_dir = std::env::temp_dir().join("picasero_perf_test");
    
    if temp_dir.exists() {
        fs::remove_dir_all(&temp_dir)
            .map_err(|e| format!("Failed to clean test directory: {}", e))?;
    }
    
    fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Failed to create test directory: {}", e))?;
    
    let mut paths = Vec::with_capacity(count);
    
    for i in 0..count {
        let path = temp_dir.join(format!("test_image_{}.jpg", i));
        
        // Create a simple test image with some variation
        let img = DynamicImage::new_rgb8(width, height);
        img.save(&path)
            .map_err(|e| format!("Failed to save test image: {}", e))?;
        
        paths.push(path);
    }
    
    Ok(paths)
}

/// Cleans up test images
pub fn cleanup_test_images() -> Result<(), String> {
    let temp_dir = std::env::temp_dir().join("picasero_perf_test");
    
    if temp_dir.exists() {
        fs::remove_dir_all(&temp_dir)
            .map_err(|e| format!("Failed to clean test directory: {}", e))?;
    }
    
    Ok(())
}

/// Test 1: Single thumbnail generation performance
/// Target: < 50ms per thumbnail (average)
pub fn test_single_thumbnail_generation(count: usize) -> Result<PerformanceResult, String> {
    use crate::cache::thumbnail_cache::{get_or_generate_thumbnail, clear_cache};
    
    println!("\n=== Test 1: Single Thumbnail Generation ===");
    println!("Creating {} test images...", count);
    
    let test_images = create_test_images(count, 1920, 1080)?;
    
    // Clear cache to ensure we're generating, not loading
    clear_cache()?;
    
    println!("Generating thumbnails...");
    let start = Instant::now();
    
    for path in &test_images {
        get_or_generate_thumbnail(path.to_str().unwrap())?;
    }
    
    let duration = start.elapsed();
    let avg_time_ms = duration.as_secs_f64() * 1000.0 / count as f64;
    let target_ms = 50.0;
    let passed = avg_time_ms < target_ms;
    
    let result = PerformanceResult {
        test_name: "Single Thumbnail Generation".to_string(),
        duration,
        operations: count,
        avg_time_ms,
        passed,
        target_ms,
    };
    
    result.print();
    
    Ok(result)
}

/// Test 2: Cache lookup performance
/// Target: < 1ms per lookup
pub fn test_cache_lookup_performance(count: usize) -> Result<PerformanceResult, String> {
    use crate::cache::thumbnail_cache::{get_cached_thumbnail, get_or_generate_thumbnail};
    
    println!("\n=== Test 2: Cache Lookup Performance ===");
    println!("Creating {} test images...", count);
    
    let test_images = create_test_images(count, 1920, 1080)?;
    
    // Generate thumbnails first
    println!("Pre-generating thumbnails...");
    for path in &test_images {
        get_or_generate_thumbnail(path.to_str().unwrap())?;
    }
    
    // Now test cache lookup speed
    println!("Testing cache lookups...");
    let start = Instant::now();
    
    for path in &test_images {
        let _ = get_cached_thumbnail(path.to_str().unwrap())?;
    }
    
    let duration = start.elapsed();
    let avg_time_ms = duration.as_secs_f64() * 1000.0 / count as f64;
    let target_ms = 1.0;
    let passed = avg_time_ms < target_ms;
    
    let result = PerformanceResult {
        test_name: "Cache Lookup".to_string(),
        duration,
        operations: count,
        avg_time_ms,
        passed,
        target_ms,
    };
    
    result.print();
    
    Ok(result)
}

/// Test 3: Batch generation performance
/// Target: < 5 seconds for 100 photos
pub fn test_batch_generation_performance() -> Result<PerformanceResult, String> {
    use crate::cache::thumbnail_cache::{batch_generate_thumbnails, clear_cache};
    
    println!("\n=== Test 3: Batch Generation Performance ===");
    let count = 100;
    println!("Creating {} test images...", count);
    
    let test_images = create_test_images(count, 1920, 1080)?;
    let photo_paths: Vec<String> = test_images
        .iter()
        .map(|p| p.to_str().unwrap().to_string())
        .collect();
    
    // Clear cache to ensure we're generating
    clear_cache()?;
    
    println!("Batch generating {} thumbnails...", count);
    let start = Instant::now();
    
    let _results = batch_generate_thumbnails(photo_paths, |_progress| {
        // Progress callback - no-op for performance test
    });
    
    let duration = start.elapsed();
    let target_ms = 5000.0; // 5 seconds
    let passed = duration.as_millis() < target_ms as u128;
    
    let result = PerformanceResult {
        test_name: "Batch Generation (100 photos)".to_string(),
        duration,
        operations: count,
        avg_time_ms: duration.as_secs_f64() * 1000.0 / count as f64,
        passed,
        target_ms,
    };
    
    result.print();
    
    Ok(result)
}

/// Test 4: Large library performance (10,000+ photos simulation)
/// This tests cache operations at scale
pub fn test_large_library_cache_operations() -> Result<PerformanceResult, String> {
    use crate::cache::thumbnail_cache::{get_cached_thumbnail, get_or_generate_thumbnail};
    
    println!("\n=== Test 4: Large Library Cache Operations ===");
    let count = 1000; // Use 1000 for practical testing
    println!("Creating {} test images...", count);
    
    let test_images = create_test_images(count, 1920, 1080)?;
    
    // Generate thumbnails
    println!("Generating thumbnails...");
    for path in &test_images {
        get_or_generate_thumbnail(path.to_str().unwrap())?;
    }
    
    // Test rapid cache lookups (simulating scrolling)
    println!("Testing rapid cache lookups (simulating scrolling)...");
    let start = Instant::now();
    
    // Simulate scrolling through the library 3 times
    for _ in 0..3 {
        for path in &test_images {
            let _ = get_cached_thumbnail(path.to_str().unwrap())?;
        }
    }
    
    let duration = start.elapsed();
    let total_ops = count * 3;
    let avg_time_ms = duration.as_secs_f64() * 1000.0 / total_ops as f64;
    let target_ms = 1.0; // Should maintain < 1ms per lookup even at scale
    let passed = avg_time_ms < target_ms;
    
    let result = PerformanceResult {
        test_name: format!("Large Library Cache Ops ({} photos x 3)", count),
        duration,
        operations: total_ops,
        avg_time_ms,
        passed,
        target_ms,
    };
    
    result.print();
    
    Ok(result)
}

/// Test 5: Cache statistics performance
/// Ensure cache stats can be retrieved quickly
pub fn test_cache_stats_performance() -> Result<PerformanceResult, String> {
    use crate::cache::thumbnail_cache::{get_cache_stats, get_or_generate_thumbnail};
    
    println!("\n=== Test 5: Cache Statistics Performance ===");
    let count = 100;
    println!("Creating {} test images...", count);
    
    let test_images = create_test_images(count, 1920, 1080)?;
    
    // Generate thumbnails
    println!("Generating thumbnails...");
    for path in &test_images {
        get_or_generate_thumbnail(path.to_str().unwrap())?;
    }
    
    // Test cache stats retrieval
    println!("Testing cache stats retrieval...");
    let iterations = 100;
    let start = Instant::now();
    
    for _ in 0..iterations {
        let _ = get_cache_stats()?;
    }
    
    let duration = start.elapsed();
    let avg_time_ms = duration.as_secs_f64() * 1000.0 / iterations as f64;
    let target_ms = 10.0; // Should be very fast
    let passed = avg_time_ms < target_ms;
    
    let result = PerformanceResult {
        test_name: "Cache Statistics Retrieval".to_string(),
        duration,
        operations: iterations,
        avg_time_ms,
        passed,
        target_ms,
    };
    
    result.print();
    
    Ok(result)
}

/// Test 6: Memory efficiency test
/// Verify that batch operations don't cause excessive memory usage
pub fn test_memory_efficiency() -> Result<(), String> {
    println!("\n=== Test 6: Memory Efficiency ===");
    println!("Note: This test requires manual observation of memory usage");
    println!("Run with a memory profiler to verify < 500MB usage during batch generation");
    
    // This is a placeholder - actual memory testing requires external tools
    // or platform-specific APIs
    
    println!("✓ Memory efficiency test requires external profiling tools");
    println!("  Recommended: Run 'cargo build --release' and monitor with:");
    println!("  - Windows: Task Manager");
    println!("  - macOS: Activity Monitor");
    println!("  - Linux: htop or /usr/bin/time -v");
    
    Ok(())
}

/// Run all performance tests
pub fn run_all_performance_tests() -> Result<Vec<PerformanceResult>, String> {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║     Thumbnail Optimization Performance Test Suite     ║");
    println!("╚════════════════════════════════════════════════════════╝");
    
    let mut results = Vec::new();
    
    // Test 1: Single thumbnail generation
    match test_single_thumbnail_generation(50) {
        Ok(result) => results.push(result),
        Err(e) => eprintln!("Test 1 failed: {}", e),
    }
    
    // Test 2: Cache lookup performance
    match test_cache_lookup_performance(100) {
        Ok(result) => results.push(result),
        Err(e) => eprintln!("Test 2 failed: {}", e),
    }
    
    // Test 3: Batch generation
    match test_batch_generation_performance() {
        Ok(result) => results.push(result),
        Err(e) => eprintln!("Test 3 failed: {}", e),
    }
    
    // Test 4: Large library operations
    match test_large_library_cache_operations() {
        Ok(result) => results.push(result),
        Err(e) => eprintln!("Test 4 failed: {}", e),
    }
    
    // Test 5: Cache stats
    match test_cache_stats_performance() {
        Ok(result) => results.push(result),
        Err(e) => eprintln!("Test 5 failed: {}", e),
    }
    
    // Test 6: Memory efficiency (manual)
    let _ = test_memory_efficiency();
    
    // Cleanup
    println!("\nCleaning up test files...");
    cleanup_test_images()?;
    
    // Summary
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║                    Test Summary                        ║");
    println!("╚════════════════════════════════════════════════════════╝");
    
    let passed = results.iter().filter(|r| r.passed).count();
    let total = results.len();
    
    println!("\nPassed: {}/{}", passed, total);
    
    if passed == total {
        println!("✓ All performance tests passed!");
    } else {
        println!("✗ Some performance tests failed. Review results above.");
    }
    
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_and_cleanup_test_images() {
        let result = create_test_images(5, 400, 300);
        assert!(result.is_ok());
        
        let paths = result.unwrap();
        assert_eq!(paths.len(), 5);
        
        // Verify files exist
        for path in &paths {
            assert!(path.exists());
        }
        
        // Cleanup
        let cleanup_result = cleanup_test_images();
        assert!(cleanup_result.is_ok());
        
        // Verify files are deleted
        for path in &paths {
            assert!(!path.exists());
        }
    }
}
