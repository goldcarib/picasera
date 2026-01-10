# Image Preloading Memory Management Fix Design

## Overview

This design addresses a critical bug in the advanced image loading system where the `preload_adjacent` method passes the entire photo library array to the preloader instead of limiting it to adjacent images. This causes excessive memory usage as the preloader attempts to generate previews for all images in the library.

## Architecture

The fix involves modifying the `ImageLoadingManager::preload_adjacent` method to properly calculate and pass only the adjacent image paths within the configured range, rather than the entire photo library array.

### Current Problematic Flow

```
Frontend calls preloadAround(allPhotos, currentIndex, range=2)
    ↓
useTauri.preloadAdjacentImages(allPhotos, currentIndex, range)
    ↓
Rust command preload_adjacent_images(allPhotos, currentIndex) // range parameter ignored!
    ↓
ImageLoadingManager.preload_adjacent(allPhotos, currentIndex)
    ↓
preloader.preload_around(allPhotos, currentIndex, ImageSize::Thumbnail) // ALL PHOTOS!
```

### Fixed Flow

```
Frontend calls preloadAround(allPhotos, currentIndex, range=2)
    ↓
useTauri.preloadAdjacentImages(allPhotos, currentIndex, range)
    ↓
Rust command preload_adjacent_images(allPhotos, currentIndex, range)
    ↓
ImageLoadingManager.preload_adjacent_with_range(allPhotos, currentIndex, range)
    ↓
Calculate adjacentPhotos = allPhotos[start..end] where start/end based on range
    ↓
preloader.preload_around(adjacentPhotos, adjustedIndex, ImageSize::Thumbnail) // ONLY ADJACENT!
```

## Components and Interfaces

### Modified Rust Command

```rust
#[tauri::command]
pub async fn preload_adjacent_images(
    photo_paths: Vec<String>,
    current_index: usize,
    range: Option<usize>, // Add optional range parameter
) -> Result<(), String>
```

### Enhanced ImageLoadingManager

```rust
impl ImageLoadingManager {
    /// Preload adjacent images with configurable range
    pub fn preload_adjacent_with_range(
        &self, 
        photo_paths: &[String], 
        current_index: usize,
        range: usize
    ) {
        // Calculate actual range boundaries
        let start = current_index.saturating_sub(range);
        let end = std::cmp::min(current_index + range + 1, photo_paths.len());
        
        // Extract only adjacent photos
        let adjacent_photos: Vec<String> = photo_paths[start..end].to_vec();
        
        // Adjust current index for the subset
        let adjusted_index = current_index - start;
        
        let preloader = self.preloader.lock().unwrap();
        
        // Preload thumbnails for adjacent photos only
        preloader.preload_around(&adjacent_photos, adjusted_index, ImageSize::Thumbnail);
        
        // Preload previews for immediate neighbors only
        if adjusted_index > 0 {
            preloader.preload_around(&[adjacent_photos[adjusted_index - 1].clone()], 0, ImageSize::Preview);
        }
        if adjusted_index + 1 < adjacent_photos.len() {
            preloader.preload_around(&[adjacent_photos[adjusted_index + 1].clone()], 0, ImageSize::Preview);
        }
    }
}
```

## Data Models

### Enhanced Preload Configuration

```rust
#[derive(Debug, Clone)]
pub struct PreloadConfig {
    pub range: usize,           // Default: 2 (±2 images)
    pub max_concurrent: usize,  // Default: 3
    pub timeout_ms: u64,        // Default: 5000
    pub memory_limit_mb: usize, // Default: 512
    pub adaptive_range: bool,   // Default: true
}
```

### Memory Usage Tracking

```rust
#[derive(Debug, Clone)]
pub struct MemoryUsageInfo {
    pub current_usage_mb: f64,
    pub limit_mb: f64,
    pub usage_ratio: f64,
    pub adaptive_range: usize,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Range Boundary Correctness
*For any* photo library and current index, when preloading with range N, the number of photos passed to the preloader should never exceed (2×N + 1)
**Validates: Requirements 1.1, 1.3**

### Property 2: Index Boundary Safety
*For any* photo library of size L and current index I, the calculated start index should be ≥ 0 and end index should be ≤ L
**Validates: Requirements 2.2, 2.3**

### Property 3: Memory Usage Bounds
*For any* preload operation, the total memory allocated for preloaded images should not exceed the configured memory limit
**Validates: Requirements 3.1, 3.2**

### Property 4: Queue Size Limitation
*For any* navigation sequence, the preload queue size should be bounded by the configured range and not grow indefinitely
**Validates: Requirements 4.1, 4.3**

### Property 5: Range Calculation Efficiency
*For any* library size, the range calculation should complete in constant time O(1) regardless of the total number of photos
**Validates: Requirements 2.5**

## Error Handling

### Input Validation

```rust
fn validate_preload_parameters(
    photo_paths: &[String],
    current_index: usize,
    range: usize,
) -> Result<(), String> {
    if photo_paths.is_empty() {
        return Err("Photo paths cannot be empty".to_string());
    }
    
    if current_index >= photo_paths.len() {
        return Err("Current index out of bounds".to_string());
    }
    
    if range > 50 {
        return Err("Range too large, maximum is 50".to_string());
    }
    
    Ok(())
}
```

### Memory Pressure Handling

```rust
fn handle_memory_pressure(&self, usage_ratio: f64) -> usize {
    match usage_ratio {
        r if r > 0.9 => 1,                    // Critical: minimal preloading
        r if r > 0.8 => self.config.range / 3, // High: reduce significantly  
        r if r > 0.6 => self.config.range / 2, // Medium: reduce moderately
        _ => self.config.range,               // Normal: full range
    }
}
```

## Testing Strategy

### Unit Tests

- Test range calculation with various library sizes and current indices
- Test boundary conditions (start/end of library)
- Test memory pressure adaptation
- Test queue management and cleanup

### Property-Based Tests

- Generate random photo libraries and indices to test range calculation correctness
- Test memory usage bounds with various configurations
- Verify queue size limitations across different navigation patterns

### Integration Tests

- Test end-to-end preloading with real image files
- Measure actual memory usage during preloading operations
- Test navigation performance improvements
- Validate graceful degradation under memory pressure

### Performance Tests

- Benchmark range calculation performance with large libraries
- Measure memory usage reduction compared to current implementation
- Test preloading effectiveness with limited ranges
- Validate navigation smoothness with constrained preloading

## Implementation Plan

### Phase 1: Core Fix
1. Add range parameter to `preload_adjacent_images` command
2. Implement `preload_adjacent_with_range` method in ImageLoadingManager
3. Update frontend to pass range parameter correctly
4. Add input validation and error handling

### Phase 2: Memory Management
1. Implement memory usage monitoring
2. Add adaptive range calculation based on memory pressure
3. Implement queue size limitations
4. Add memory pressure logging and debugging

### Phase 3: Testing and Validation
1. Write comprehensive unit tests for range calculation
2. Implement property-based tests for correctness properties
3. Add integration tests for end-to-end validation
4. Performance testing and optimization

### Phase 4: Configuration and Monitoring
1. Add configuration options for preload behavior
2. Implement detailed logging and debugging
3. Add performance metrics and monitoring
4. Create troubleshooting documentation