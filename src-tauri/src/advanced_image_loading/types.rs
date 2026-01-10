use serde::{Deserialize, Serialize};
use std::time::SystemTime;

/// Image resolution tiers for multi-tier caching
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageSize {
    /// Thumbnail size - 400px max dimension
    Thumbnail,
    /// Preview size - 1080px max dimension  
    Preview,
    /// Full resolution - original image
    Full,
}

impl ImageSize {
    /// Get the maximum dimension for this image size
    pub fn max_dimension(&self) -> u32 {
        match self {
            ImageSize::Thumbnail => 400,
            ImageSize::Preview => 1080,
            ImageSize::Full => u32::MAX, // No limit for full size
        }
    }
    
    /// Convert to string for database storage
    pub fn to_string(&self) -> &'static str {
        match self {
            ImageSize::Thumbnail => "thumbnail",
            ImageSize::Preview => "preview", 
            ImageSize::Full => "full",
        }
    }
    
    /// Parse from string for database retrieval
    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "thumbnail" => Some(ImageSize::Thumbnail),
            "preview" => Some(ImageSize::Preview),
            "full" => Some(ImageSize::Full),
            _ => None,
        }
    }
}

/// Supported image formats with RAW variants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Heic,
    Avif,
    Tiff,
    Raw(RawFormat),
}

/// RAW format variants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RawFormat {
    Canon,   // CR2, CR3
    Nikon,   // NEF, NRW
    Sony,    // ARW, SRF, SR2
    Adobe,   // DNG
    Fujifilm, // RAF
    Olympus, // ORF
    Panasonic, // RW2
    Other,   // Generic RAW
}

impl ImageFormat {
    /// Check if this format is JPEG (for TurboJPEG routing)
    pub fn is_jpeg(&self) -> bool {
        matches!(self, ImageFormat::Jpeg)
    }
    
    /// Check if this format is RAW
    pub fn is_raw(&self) -> bool {
        matches!(self, ImageFormat::Raw(_))
    }
    
    /// Convert to string for database storage
    pub fn to_string(&self) -> String {
        match self {
            ImageFormat::Jpeg => "jpeg".to_string(),
            ImageFormat::Png => "png".to_string(),
            ImageFormat::Webp => "webp".to_string(),
            ImageFormat::Heic => "heic".to_string(),
            ImageFormat::Avif => "avif".to_string(),
            ImageFormat::Tiff => "tiff".to_string(),
            ImageFormat::Raw(raw_format) => format!("raw_{:?}", raw_format).to_lowercase(),
        }
    }
}

/// Loading priority for request queue management
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    /// Currently viewing image - highest priority
    Immediate = 0,
    /// Adjacent to current image - high priority
    High = 1,
    /// In preload queue - normal priority
    Normal = 2,
    /// Background generation - lowest priority
    Low = 3,
}

/// Complete image data with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageData {
    /// Raw image bytes
    pub data: Vec<u8>,
    /// Image width in pixels
    pub width: u32,
    /// Image height in pixels
    pub height: u32,
    /// Image format
    pub format: ImageFormat,
    /// Resolution tier
    pub size_tier: ImageSize,
    /// File size in bytes
    pub file_size: usize,
}

/// Cached image with access tracking
#[derive(Debug, Clone)]
pub struct CachedImage {
    /// Image data
    pub data: Vec<u8>,
    /// Resolution tier
    pub size: ImageSize,
    /// Image format
    pub format: ImageFormat,
    /// Last access timestamp for LRU
    pub last_accessed: SystemTime,
    /// Total access count
    pub access_count: u32,
}

/// Cache metadata for database storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheMetadata {
    /// Original source path
    pub source_path: String,
    /// Unique cache key
    pub cache_key: String,
    /// Resolution tier
    pub size_tier: ImageSize,
    /// File size in bytes
    pub file_size: u64,
    /// Image dimensions (width, height)
    pub dimensions: (u32, u32),
    /// Image format
    pub format: ImageFormat,
    /// Creation timestamp
    pub created_at: SystemTime,
    /// Last access timestamp
    pub last_accessed: SystemTime,
    /// Access count for popularity tracking
    pub access_count: u32,
}

/// Cache performance statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStatistics {
    /// Memory usage in MB
    pub memory_usage_mb: f64,
    /// Disk usage in GB
    pub disk_usage_gb: f64,
    /// Total cached images
    pub total_images: usize,
    /// Cache hit rate (0.0 to 1.0)
    pub hit_rate: f64,
    /// Current preload queue size
    pub preload_queue_size: usize,
    /// Active preload operations
    pub active_preloads: usize,
}

/// Image loading request
#[derive(Debug, Clone)]
pub enum ImageRequest {
    /// Load specific image with priority
    Load { 
        path: String, 
        size: ImageSize, 
        priority: Priority 
    },
    /// Preload multiple images
    Preload { 
        paths: Vec<String>, 
        size: ImageSize 
    },
    /// Evict image from cache
    Evict { 
        path: String 
    },
}

/// Preload task for background processing
#[derive(Debug, Clone)]
pub struct PreloadTask {
    /// Image path to preload
    pub path: String,
    /// Target resolution
    pub size: ImageSize,
    /// Task priority
    pub priority: Priority,
    /// Task creation time
    pub created_at: SystemTime,
}

/// Preload status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreloadStatus {
    /// Number of active preload tasks
    pub active_tasks: usize,
    /// Number of queued tasks
    pub queued_tasks: usize,
    /// Number of completed tasks in current session
    pub completed_tasks: usize,
    /// Number of failed tasks
    pub failed_tasks: usize,
}

/// Performance timing metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Average load time by resolution tier (ms)
    pub load_times_ms: std::collections::HashMap<String, f64>,
    /// Cache hit rates by resolution tier
    pub hit_rates: std::collections::HashMap<String, f64>,
    /// Decoder performance (operations per second)
    pub decoder_ops_per_sec: f64,
    /// Memory usage trend
    pub memory_usage_trend: Vec<f64>,
}

impl Default for CacheStatistics {
    fn default() -> Self {
        Self {
            memory_usage_mb: 0.0,
            disk_usage_gb: 0.0,
            total_images: 0,
            hit_rate: 0.0,
            preload_queue_size: 0,
            active_preloads: 0,
        }
    }
}

impl Default for PreloadStatus {
    fn default() -> Self {
        Self {
            active_tasks: 0,
            queued_tasks: 0,
            completed_tasks: 0,
            failed_tasks: 0,
        }
    }
}