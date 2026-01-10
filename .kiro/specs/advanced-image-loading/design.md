# Advanced Image Loading System Design

## Overview

The Advanced Image Loading System provides a multi-tier caching architecture with intelligent preloading and high-performance image decoding. The system maintains three resolution tiers (thumbnail, preview, full) with SQLite-backed persistent caching and memory-efficient LRU eviction strategies.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend Layer                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Viewer     │  │   Gallery    │  │  Filmstrip   │  │
│  │ Component    │  │   Grid       │  │  Navigation  │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Image Requests
                          │
┌─────────────────────────────────────────────────────────┐
│                 Image Loading Manager                    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  Resolution  │  │   Request    │  │  Progressive │  │
│  │   Router     │  │   Queue      │  │   Loader     │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Cache Lookup
                          │
┌─────────────────────────────────────────────────────────┐
│                  Multi-Tier Cache                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Memory     │  │   SQLite     │  │  Filesystem  │  │
│  │   Cache      │  │   Metadata   │  │    Cache     │  │
│  │  (Hot LRU)   │  │   Database   │  │  (WebP/JPEG) │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                   Cache Miss / Generation
                          │
┌─────────────────────────────────────────────────────────┐
│                Image Processing Layer                    │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  TurboJPEG   │  │    Image     │  │     RAW      │  │
│  │   Decoder    │  │   Decoder    │  │  Processor   │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Background Tasks
                          │
┌─────────────────────────────────────────────────────────┐
│                 Background Services                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Preloader  │  │    Cache     │  │  Performance │  │
│  │   Service    │  │   Eviction   │  │   Monitor    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### 1. Image Loading Manager

**Core orchestrator for all image loading operations.**

```rust
pub struct ImageLoadingManager {
    cache: Arc<MultiTierCache>,
    preloader: Arc<ImagePreloader>,
    decoder_factory: DecoderFactory,
    request_queue: Arc<Mutex<VecDeque<ImageRequest>>>,
    performance_monitor: PerformanceMonitor,
}

pub enum ImageRequest {
    Load { path: String, size: ImageSize, priority: Priority },
    Preload { paths: Vec<String>, size: ImageSize },
    Evict { path: String },
}

pub enum ImageSize {
    Thumbnail,  // 400px max dimension
    Preview,    // 1080px max dimension  
    Full,       // Original resolution
}

impl ImageLoadingManager {
    pub async fn load_image(&self, path: &str, size: ImageSize) -> Result<ImageData, String>;
    pub async fn preload_adjacent(&self, current_path: &str, range: usize) -> Result<(), String>;
    pub fn get_cache_stats(&self) -> CacheStatistics;
}
```

### 2. Multi-Tier Cache System

**Three-layer caching with SQLite persistence and memory optimization.**

```rust
pub struct MultiTierCache {
    memory_cache: Arc<Mutex<LRUCache<String, CachedImage>>>,
    sqlite_cache: SqliteImageCache,
    filesystem_cache: FilesystemCache,
    config: CacheConfig,
}

pub struct CachedImage {
    data: Vec<u8>,
    size: ImageSize,
    format: ImageFormat,
    last_accessed: SystemTime,
    access_count: u32,
}

pub struct CacheConfig {
    memory_limit_mb: usize,      // Default: 512MB
    disk_limit_gb: usize,        // Default: 5GB
    preload_count: usize,        // Default: 3 (±3 images)
    eviction_threshold: f32,     // Default: 0.9 (90% full)
}

impl MultiTierCache {
    pub async fn get(&self, key: &str, size: ImageSize) -> Option<Vec<u8>>;
    pub async fn put(&self, key: &str, data: Vec<u8>, size: ImageSize) -> Result<(), String>;
    pub async fn evict_lru(&self, target_size: usize) -> Result<usize, String>;
}
```

### 3. High-Performance Decoder Factory

**Optimized decoders with TurboJPEG integration.**

```rust
pub struct DecoderFactory {
    turbojpeg_available: bool,
    thread_pool: ThreadPool,
}

pub trait ImageDecoder: Send + Sync {
    fn decode(&self, data: &[u8]) -> Result<DynamicImage, String>;
    fn decode_to_size(&self, data: &[u8], max_size: u32) -> Result<DynamicImage, String>;
    fn supports_format(&self, format: ImageFormat) -> bool;
}

pub struct TurboJpegDecoder {
    // TurboJPEG context and configuration
}

pub struct StandardDecoder {
    // Standard image crate decoder
}

impl DecoderFactory {
    pub fn create_decoder(&self, format: ImageFormat) -> Box<dyn ImageDecoder>;
    pub fn decode_with_size(&self, path: &Path, target_size: ImageSize) -> Result<Vec<u8>, String>;
}
```

### 4. Intelligent Preloader

**Background preloading with smart eviction.**

```rust
pub struct ImagePreloader {
    cache: Arc<MultiTierCache>,
    active_preloads: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
    preload_queue: Arc<Mutex<VecDeque<PreloadTask>>>,
    config: PreloadConfig,
}

pub struct PreloadTask {
    path: String,
    size: ImageSize,
    priority: Priority,
    created_at: SystemTime,
}

pub struct PreloadConfig {
    range: usize,           // ±N images to preload
    max_concurrent: usize,  // Max parallel preload tasks
    timeout_ms: u64,        // Preload timeout
}

impl ImagePreloader {
    pub async fn preload_around(&self, center_path: &str, photo_list: &[String]) -> Result<(), String>;
    pub fn cancel_preloads(&self, except: &str) -> usize;
    pub fn get_preload_status(&self) -> PreloadStatus;
}
```

### 5. SQLite Cache Backend

**Persistent metadata storage with connection pooling.**

```rust
pub struct SqliteImageCache {
    pool: Arc<Pool<SqliteConnectionManager>>,
    cache_dir: PathBuf,
}

// Database schema
CREATE TABLE image_cache (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_path TEXT NOT NULL,
    cache_key TEXT NOT NULL UNIQUE,
    size_tier TEXT NOT NULL, -- 'thumbnail', 'preview', 'full'
    file_size INTEGER NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    format TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_accessed INTEGER NOT NULL,
    access_count INTEGER DEFAULT 1,
    UNIQUE(source_path, size_tier)
);

CREATE INDEX idx_cache_last_accessed ON image_cache(last_accessed);
CREATE INDEX idx_cache_source_path ON image_cache(source_path);
CREATE INDEX idx_cache_size_tier ON image_cache(size_tier);

impl SqliteImageCache {
    pub async fn get_metadata(&self, path: &str, size: ImageSize) -> Option<CacheMetadata>;
    pub async fn store_metadata(&self, metadata: &CacheMetadata) -> Result<(), String>;
    pub async fn update_access(&self, cache_key: &str) -> Result<(), String>;
    pub async fn get_lru_entries(&self, limit: usize) -> Result<Vec<CacheMetadata>, String>;
}
```

## Data Models

### Core Data Structures

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageData {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub size_tier: ImageSize,
    pub file_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheMetadata {
    pub source_path: String,
    pub cache_key: String,
    pub size_tier: ImageSize,
    pub file_size: u64,
    pub dimensions: (u32, u32),
    pub format: ImageFormat,
    pub created_at: SystemTime,
    pub last_accessed: SystemTime,
    pub access_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStatistics {
    pub memory_usage_mb: f64,
    pub disk_usage_gb: f64,
    pub total_images: usize,
    pub hit_rate: f64,
    pub preload_queue_size: usize,
    pub active_preloads: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Heic,
    Avif,
    Tiff,
    Raw(RawFormat),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Immediate,  // Currently viewing
    High,       // Adjacent to current
    Normal,     // Preload queue
    Low,        // Background generation
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Multi-Tier Generation Completeness
*For any* image processed by the system, exactly three resolution tiers should be generated (thumbnail ≤400px, preview ≤1080px, full resolution) with correct dimension constraints
**Validates: Requirements 1.1**

### Property 2: Progressive Loading Order
*For any* image loading request, the system should display thumbnail first (if available), then preview, then full resolution on-demand, maintaining this specific sequence
**Validates: Requirements 1.2, 6.1**

### Property 3: Decoder Format Routing
*For any* image file, JPEG files should route to TurboJPEG decoder and all other formats should route to standard decoder, with graceful fallback when TurboJPEG is unavailable
**Validates: Requirements 2.1, 2.2, 2.4**

### Property 4: TurboJPEG Performance Advantage
*For any* JPEG image, decoding with TurboJPEG should be at least 2x faster than standard decoder under identical conditions
**Validates: Requirements 2.3**

### Property 5: Cache Storage Architecture
*For any* cached image, metadata should be stored in SQLite database and image data should be stored in filesystem, with consistent retrieval across app restarts
**Validates: Requirements 3.1, 3.3**

### Property 6: LRU Eviction Correctness
*For any* cache eviction operation when size limits are exceeded, the items removed should be the least recently accessed items, and cache size should not exceed configured limits after eviction
**Validates: Requirements 3.2, 5.2**

### Property 7: Cache Access Timestamp Updates
*For any* cached image access, the last-accessed timestamp should be updated to maintain accurate LRU ordering
**Validates: Requirements 3.4**

### Property 8: Preload Range Accuracy
*For any* selected image and photo list, preloading should load preview-size images for exactly ±3 adjacent photos, no more, no less
**Validates: Requirements 4.1**

### Property 9: Preload Navigation Effectiveness
*For any* navigation to adjacent images (±3 range), the target image should be immediately available from preloaded cache without additional loading delay
**Validates: Requirements 4.2**

### Property 10: Memory Limit Enforcement
*For any* memory cache state, total memory usage should never exceed configured limits, with automatic LRU eviction when thresholds are reached
**Validates: Requirements 5.1, 5.2**

### Property 11: Cache Tier Preservation
*For any* image evicted from memory cache, it should remain available in persistent cache without requiring regeneration
**Validates: Requirements 5.4**

### Property 12: Loading Priority Ordering
*For any* concurrent image loading operations, currently visible images should complete loading before non-visible images
**Validates: Requirements 6.5**

### Property 13: Cache Configuration Bounds
*For any* cache size configuration, the system should enforce valid ranges (100MB-10GB) and reject invalid values
**Validates: Requirements 7.1**

### Property 14: Cache Clear Completeness
*For any* cache clear operation, all cached images should be removed from both filesystem and database, returning cache to empty state
**Validates: Requirements 7.2**

### Property 15: Performance Metrics Accuracy
*For any* image loading operation, timing metrics should be collected for each resolution tier and cache hit rates should accurately reflect actual cache performance
**Validates: Requirements 8.1, 8.2**

## Error Handling

### Cache Corruption Recovery
```rust
pub struct CacheRecovery {
    cache: Arc<MultiTierCache>,
    backup_strategy: BackupStrategy,
}

impl CacheRecovery {
    pub async fn detect_corruption(&self) -> Result<Vec<CorruptionIssue>, String>;
    pub async fn repair_cache(&self) -> Result<RepairReport, String>;
    pub async fn rebuild_cache(&self, photo_paths: &[String]) -> Result<(), String>;
}
```

### Graceful Degradation
- **TurboJPEG Unavailable**: Fall back to standard image decoder
- **SQLite Corruption**: Rebuild database from filesystem cache
- **Memory Pressure**: Reduce cache sizes and preload range
- **Disk Full**: Aggressive LRU eviction and cache size reduction

## Testing Strategy

### Unit Tests
- Cache operations (get, put, evict)
- Decoder factory format routing
- LRU eviction algorithm correctness
- Cache key generation uniqueness
- Memory limit enforcement

### Property-Based Tests
- **Cache Consistency**: Generate random image data, store and retrieve, verify identical
- **LRU Correctness**: Generate random access patterns, verify eviction order
- **Resolution Ordering**: Generate images, verify size relationships
- **Preload Range**: Generate photo lists and positions, verify preload coverage
- **Memory Limits**: Generate cache operations, verify memory bounds

### Integration Tests
- End-to-end image loading workflow
- Cache persistence across app restarts
- Performance benchmarks with large datasets
- Memory usage under stress conditions
- Concurrent access patterns

### Performance Tests
- **TurboJPEG vs Standard**: Benchmark JPEG decoding performance
- **Cache Hit Rates**: Measure cache effectiveness with realistic usage patterns
- **Memory Efficiency**: Profile memory usage with different cache configurations
- **Preload Effectiveness**: Measure navigation speed improvements

## Performance Optimizations

### TurboJPEG Integration
```rust
// Conditional compilation for TurboJPEG
#[cfg(feature = "turbojpeg")]
mod turbojpeg_decoder {
    use turbojpeg_sys::*;
    
    pub struct TurboJpegDecoder {
        handle: tjhandle,
    }
    
    impl ImageDecoder for TurboJpegDecoder {
        fn decode_to_size(&self, data: &[u8], max_size: u32) -> Result<DynamicImage, String> {
            // Use tjDecompressToYUV2 for faster decoding
            // Apply scaling during decode for better performance
        }
    }
}
```

### Memory Pool Optimization
```rust
pub struct ImageMemoryPool {
    small_buffers: Vec<Vec<u8>>,    // For thumbnails
    medium_buffers: Vec<Vec<u8>>,   // For previews  
    large_buffers: Vec<Vec<u8>>,    // For full images
}

impl ImageMemoryPool {
    pub fn get_buffer(&mut self, size_hint: usize) -> Vec<u8>;
    pub fn return_buffer(&mut self, buffer: Vec<u8>);
}
```

### Async I/O Optimization
```rust
pub struct AsyncImageLoader {
    io_pool: ThreadPool,
    decode_pool: ThreadPool,
}

impl AsyncImageLoader {
    pub async fn load_parallel(&self, requests: Vec<ImageRequest>) -> Vec<Result<ImageData, String>>;
}
```

## Configuration

### Cache Configuration
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageCacheConfig {
    // Memory settings
    pub memory_limit_mb: usize,
    pub memory_eviction_threshold: f32,
    
    // Disk settings  
    pub disk_limit_gb: usize,
    pub disk_eviction_threshold: f32,
    
    // Preload settings
    pub preload_range: usize,
    pub max_concurrent_preloads: usize,
    pub preload_timeout_ms: u64,
    
    // Performance settings
    pub use_turbojpeg: bool,
    pub decode_thread_count: usize,
    pub io_thread_count: usize,
    
    // Quality settings
    pub thumbnail_size: u32,
    pub preview_size: u32,
    pub webp_quality: u8,
}

impl Default for ImageCacheConfig {
    fn default() -> Self {
        Self {
            memory_limit_mb: 512,
            memory_eviction_threshold: 0.9,
            disk_limit_gb: 5,
            disk_eviction_threshold: 0.9,
            preload_range: 3,
            max_concurrent_preloads: 4,
            preload_timeout_ms: 5000,
            use_turbojpeg: true,
            decode_thread_count: num_cpus::get(),
            io_thread_count: 4,
            thumbnail_size: 400,
            preview_size: 1080,
            webp_quality: 85,
        }
    }
}
```

## Migration Strategy

### Phase 1: Core Infrastructure
- Implement multi-tier cache structure
- Add SQLite backend with connection pooling
- Create decoder factory with TurboJPEG support

### Phase 2: Preloading System
- Implement intelligent preloader
- Add background task management
- Integrate with existing viewer component

### Phase 3: Performance Optimization
- Add memory pooling and async I/O
- Implement advanced eviction strategies
- Add comprehensive performance monitoring

### Phase 4: Polish and Monitoring
- Add configuration UI
- Implement cache repair tools
- Add detailed performance analytics