# Large Library Performance Optimization Design

## Overview

This design addresses the performance bottlenecks experienced when using Picasero with large photo libraries (15,000+ images). The current implementation suffers from several issues: 5+ second thumbnail cache lookups, 11+ second image loading times, memory pressure, and UI sluggishness. This design provides a comprehensive solution to achieve sub-2-second photo opening and smooth 60fps scrolling.

## Architecture

The performance optimization follows a multi-layered approach:

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend Layer                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Virtual    │  │   Memory     │  │  Progressive │  │
│  │  Scrolling   │  │ Management   │  │   Loading    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Performance Bridge
                          │
┌─────────────────────────────────────────────────────────┐
│                    Backend Layer                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  Connection  │  │   Thumbnail  │  │   Parallel   │  │
│  │    Pool      │  │    Cache     │  │  Processing  │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Frontend Components

#### 1. Virtual Gallery Grid
- **Purpose**: Render only visible items to limit DOM size
- **Interface**: 
  ```typescript
  interface VirtualGalleryProps {
    photos: Photo[];
    itemHeight: number;
    containerHeight: number;
    onItemVisible: (index: number) => void;
  }
  ```

#### 2. Memory Manager
- **Purpose**: Track and control memory usage
- **Interface**:
  ```typescript
  interface MemoryManager {
    trackImageLoad(url: string, size: number): void;
    releaseImage(url: string): void;
    getCurrentUsage(): number;
    triggerCleanup(): void;
  }
  ```

#### 3. Progressive Image Loader
- **Purpose**: Load thumbnails first, then upgrade to full resolution
- **Interface**:
  ```typescript
  interface ProgressiveLoader {
    loadImage(path: string): Promise<{
      thumbnail: string;
      fullRes: string;
    }>;
  }
  ```

### Backend Components

#### 1. Database Connection Pool
- **Purpose**: Manage database connections efficiently
- **Interface**:
  ```rust
  pub struct ConnectionPool {
    pub fn get_connection(&self) -> Result<Connection, String>;
    pub fn execute_batch<T>(&self, operations: Vec<T>) -> Result<(), String>;
  }
  ```

#### 2. Thumbnail Cache Manager
- **Purpose**: Fast indexed thumbnail lookup and generation
- **Interface**:
  ```rust
  pub struct ThumbnailCacheManager {
    pub fn get_cached_thumbnail(&self, path: &str) -> Result<Option<String>, String>;
    pub fn batch_generate(&self, paths: Vec<String>) -> Result<Vec<ThumbnailResult>, String>;
    pub fn evict_lru(&self, target_size: u64) -> Result<(), String>;
  }
  ```

#### 3. Parallel Image Processor
- **Purpose**: Process images in parallel with resource limits
- **Interface**:
  ```rust
  pub struct ParallelProcessor {
    pub fn process_batch<T>(&self, items: Vec<T>, max_concurrent: usize) -> Vec<Result<T, String>>;
    pub fn set_priority(&self, operation: Operation, priority: Priority);
  }
  ```

## Data Models

### Performance Metrics
```typescript
interface PerformanceMetrics {
  thumbnailLookupTime: number;
  imageLoadTime: number;
  memoryUsage: number;
  frameRate: number;
  cacheHitRate: number;
}
```

### Memory Pool Entry
```typescript
interface MemoryPoolEntry {
  url: string;
  size: number;
  lastAccessed: number;
  priority: 'high' | 'medium' | 'low';
}
```

### Thumbnail Cache Entry
```rust
pub struct ThumbnailCacheEntry {
    pub cache_key: String,
    pub source_path: String,
    pub size_bytes: i64,
    pub last_accessed: i64,
    pub created_at: i64,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Performance Properties

**Property 1: Viewer Opening Performance**
*For any* photo in a large library (15,000+ images), clicking to open the viewer should complete within 2 seconds
**Validates: Requirements 1.1**

**Property 2: Photo Navigation Performance**
*For any* photo navigation in the viewer, each photo should load within 1 second
**Validates: Requirements 1.2**

**Property 3: Thumbnail Cache Lookup Performance**
*For any* thumbnail cache lookup operation, completion should occur within 100ms
**Validates: Requirements 1.3**

**Property 4: Rapid Navigation Responsiveness**
*For any* sequence of rapid photo switches, system responsiveness should be maintained without lag
**Validates: Requirements 1.4**

### Memory Management Properties

**Property 5: Automatic Memory Cleanup**
*For any* situation where memory usage exceeds safe limits, the system should automatically free unused resources
**Validates: Requirements 1.5**

**Property 6: Memory Usage Bounds**
*For any* large library loading operation, memory usage should not exceed 2GB
**Validates: Requirements 4.1**

**Property 7: Image Memory Release**
*For any* image that becomes no longer visible, the system should release its image data from memory
**Validates: Requirements 4.2**

**Property 8: Bounded Image Cache**
*For any* photo navigation session, the system should maintain a bounded cache of loaded images
**Validates: Requirements 4.3**

### Thumbnail Generation Properties

**Property 9: Parallel Thumbnail Processing**
*For any* large library thumbnail generation, the system should process images in parallel batches
**Validates: Requirements 2.1**

**Property 10: Database Query Usage**
*For any* thumbnail cache lookup, the system should use indexed database queries instead of filesystem scanning
**Validates: Requirements 2.2**

**Property 11: Visible Image Prioritization**
*For any* thumbnail generation operation, visible images should be prioritized before off-screen images
**Validates: Requirements 2.3**

**Property 12: LRU Cache Eviction**
*For any* cache size overflow, the system should automatically evict least recently used thumbnails
**Validates: Requirements 2.4**

### Gallery Rendering Properties

**Property 13: Scrolling Frame Rate**
*For any* scrolling operation through a large gallery, the system should maintain 60fps performance
**Validates: Requirements 3.1**

**Property 14: Virtual Scrolling DOM Limits**
*For any* gallery rendering operation, the system should use virtual scrolling to limit DOM elements
**Validates: Requirements 3.2**

**Property 15: On-Demand Thumbnail Loading**
*For any* image coming into view, the system should load thumbnails on-demand using intersection observers
**Validates: Requirements 3.3**

**Property 16: Debounced Thumbnail Requests**
*For any* rapid scrolling operation, the system should debounce thumbnail requests to prevent overload
**Validates: Requirements 3.4**

### Startup Performance Properties

**Property 17: Application Startup Time**
*For any* application opening with a large library, startup should complete within 5 seconds
**Validates: Requirements 5.1**

**Property 18: Progressive Content Loading**
*For any* photo index loading operation, the system should use progressive loading to show content incrementally
**Validates: Requirements 5.2**

**Property 19: Connection Pool Usage**
*For any* database query execution, the system should use connection pooling for optimal performance
**Validates: Requirements 5.3**

### Image Loading Properties

**Property 20: Progressive Image Display**
*For any* photo opening in the viewer, the system should show a thumbnail immediately while loading full resolution
**Validates: Requirements 6.1**

**Property 21: Optimal Loading Method**
*For any* full resolution image loading, the system should use the fastest available loading method
**Validates: Requirements 6.2**

**Property 22: Cache Serving Efficiency**
*For any* cached image request, the system should serve from cache without re-processing
**Validates: Requirements 6.3**

**Property 23: Current Image Prioritization**
*For any* multiple simultaneous image loading, the system should prioritize the currently viewed image
**Validates: Requirements 6.5**

### Background Operations Properties

**Property 24: Background Thread Processing**
*For any* color extraction operation, the system should process images in background threads
**Validates: Requirements 7.1**

**Property 25: Batch Database Operations**
*For any* database operations execution, the system should use batch processing for efficiency
**Validates: Requirements 7.2**

**Property 26: UI Operation Yielding**
*For any* thumbnail generation operation, the system should yield to UI operations to maintain responsiveness
**Validates: Requirements 7.3**

**Property 27: User Operation Priority**
*For any* concurrent operations competing for resources, the system should prioritize user-facing operations
**Validates: Requirements 7.5**

## Error Handling

### Graceful Degradation Strategy

1. **Thumbnail Generation Failures**
   - Fallback to placeholder images
   - Continue processing other thumbnails
   - Log errors for debugging

2. **Memory Pressure**
   - Automatic garbage collection
   - Progressive cache eviction
   - Reduce image quality if needed

3. **Database Connection Issues**
   - Connection retry with exponential backoff
   - Fallback to file-based operations
   - User notification of degraded performance

4. **Image Loading Failures**
   - Show error placeholder
   - Attempt alternative loading methods
   - Skip corrupted images

## Testing Strategy

### Unit Testing
- Test individual components in isolation
- Mock heavy dependencies (database, file system)
- Verify error handling paths
- Test memory management functions

### Property-Based Testing
- Use **fast-check** library for JavaScript/TypeScript
- Generate random large photo libraries for testing
- Test performance properties with various library sizes
- Verify memory bounds under different conditions
- Test concurrent operations and race conditions

**Property Test Configuration:**
- Minimum 100 iterations per property
- Generate libraries from 1,000 to 50,000 photos
- Simulate various memory conditions
- Test on different hardware configurations

### Integration Testing
- Test full workflow with real large libraries
- Measure actual performance metrics
- Verify database connection pooling
- Test memory usage under load

### Performance Testing
- Benchmark against target metrics
- Load testing with 15,000+ photo libraries
- Memory profiling during extended usage
- Frame rate monitoring during scrolling

### Load Testing
- Simulate concurrent users
- Test with various library sizes
- Measure resource usage under stress
- Verify graceful degradation

## Implementation Notes

### Critical Performance Paths

1. **Thumbnail Cache Lookup**: Must use indexed database queries, not filesystem scanning
2. **Image Loading**: Progressive loading with thumbnail-first strategy
3. **Memory Management**: Proactive cleanup before hitting limits
4. **Virtual Scrolling**: Essential for large galleries
5. **Connection Pooling**: Required for database performance

### Memory Management Strategy

- **Image Pool**: Maximum 50 full-resolution images in memory
- **Thumbnail Pool**: Maximum 500 thumbnails in memory
- **Cleanup Triggers**: 80% memory usage, navigation events, timer-based
- **Priority System**: Current image > adjacent images > visible thumbnails > background

### Database Optimization

- **Connection Pool**: 5-10 connections for concurrent operations
- **Batch Operations**: Group related queries for efficiency
- **Indexing**: Ensure all lookup columns are indexed
- **Prepared Statements**: Cache frequently used queries

### Threading Strategy

- **Main Thread**: UI operations only
- **Worker Threads**: Image processing, thumbnail generation
- **Background Tasks**: Color extraction, indexing
- **Priority Queue**: User operations get highest priority