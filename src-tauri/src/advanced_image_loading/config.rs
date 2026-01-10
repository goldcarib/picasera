use serde::{Deserialize, Serialize};

/// Configuration for the advanced image loading system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageCacheConfig {
    // Memory settings
    /// Memory cache limit in MB (default: 512MB)
    pub memory_limit_mb: usize,
    /// Memory eviction threshold (0.0-1.0, default: 0.9)
    pub memory_eviction_threshold: f32,
    
    // Disk settings  
    /// Disk cache limit in GB (default: 5GB)
    pub disk_limit_gb: usize,
    /// Disk eviction threshold (0.0-1.0, default: 0.9)
    pub disk_eviction_threshold: f32,
    
    // Preload settings
    /// Number of adjacent images to preload (±N, default: 3)
    pub preload_range: usize,
    /// Maximum concurrent preload operations (default: 4)
    pub max_concurrent_preloads: usize,
    /// Preload timeout in milliseconds (default: 5000)
    pub preload_timeout_ms: u64,
    
    // Performance settings
    /// Use TurboJPEG for JPEG decoding (default: true)
    pub use_turbojpeg: bool,
    /// Number of decode threads (default: CPU count)
    pub decode_thread_count: usize,
    /// Number of I/O threads (default: 4)
    pub io_thread_count: usize,
    
    // Quality settings
    /// Thumbnail maximum dimension (default: 400px)
    pub thumbnail_size: u32,
    /// Preview maximum dimension (default: 1080px)
    pub preview_size: u32,
    /// WebP quality for cache storage (1-100, default: 85)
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

impl ImageCacheConfig {
    /// Validate configuration values and return errors for invalid settings
    pub fn validate(&self) -> Result<(), String> {
        // Memory limits
        if self.memory_limit_mb < 100 {
            return Err("Memory limit must be at least 100MB".to_string());
        }
        if self.memory_limit_mb > 8192 {
            return Err("Memory limit cannot exceed 8GB".to_string());
        }
        
        // Disk limits  
        if self.disk_limit_gb < 1 {
            return Err("Disk limit must be at least 1GB".to_string());
        }
        if self.disk_limit_gb > 100 {
            return Err("Disk limit cannot exceed 100GB".to_string());
        }
        
        // Thresholds
        if !(0.5..=1.0).contains(&self.memory_eviction_threshold) {
            return Err("Memory eviction threshold must be between 0.5 and 1.0".to_string());
        }
        if !(0.5..=1.0).contains(&self.disk_eviction_threshold) {
            return Err("Disk eviction threshold must be between 0.5 and 1.0".to_string());
        }
        
        // Preload settings
        if self.preload_range > 10 {
            return Err("Preload range cannot exceed 10 images".to_string());
        }
        if self.max_concurrent_preloads == 0 || self.max_concurrent_preloads > 16 {
            return Err("Concurrent preloads must be between 1 and 16".to_string());
        }
        
        // Thread counts
        if self.decode_thread_count == 0 || self.decode_thread_count > 32 {
            return Err("Decode thread count must be between 1 and 32".to_string());
        }
        if self.io_thread_count == 0 || self.io_thread_count > 16 {
            return Err("I/O thread count must be between 1 and 16".to_string());
        }
        
        // Quality settings
        if self.thumbnail_size < 100 || self.thumbnail_size > 1000 {
            return Err("Thumbnail size must be between 100 and 1000 pixels".to_string());
        }
        if self.preview_size < 500 || self.preview_size > 4000 {
            return Err("Preview size must be between 500 and 4000 pixels".to_string());
        }
        if !(1..=100).contains(&self.webp_quality) {
            return Err("WebP quality must be between 1 and 100".to_string());
        }
        
        Ok(())
    }
    
    /// Get memory limit in bytes
    pub fn memory_limit_bytes(&self) -> usize {
        self.memory_limit_mb * 1024 * 1024
    }
    
    /// Get disk limit in bytes
    pub fn disk_limit_bytes(&self) -> u64 {
        (self.disk_limit_gb as u64) * 1024 * 1024 * 1024
    }
    
    /// Get memory eviction target in bytes
    pub fn memory_eviction_target_bytes(&self) -> usize {
        (self.memory_limit_bytes() as f32 * self.memory_eviction_threshold) as usize
    }
    
    /// Get disk eviction target in bytes
    pub fn disk_eviction_target_bytes(&self) -> u64 {
        (self.disk_limit_bytes() as f32 * self.disk_eviction_threshold) as u64
    }
}

/// Preload configuration subset
#[derive(Debug, Clone)]
pub struct PreloadConfig {
    /// Number of adjacent images to preload (±N)
    pub range: usize,
    /// Maximum concurrent preload operations
    pub max_concurrent: usize,
    /// Preload timeout in milliseconds
    pub timeout_ms: u64,
    /// Memory limit for adaptive range calculation (MB)
    pub memory_limit_mb: usize,
}

impl From<&ImageCacheConfig> for PreloadConfig {
    fn from(config: &ImageCacheConfig) -> Self {
        Self {
            range: config.preload_range,
            max_concurrent: config.max_concurrent_preloads,
            timeout_ms: config.preload_timeout_ms,
            memory_limit_mb: config.memory_limit_mb,
        }
    }
}

/// Cache configuration subset
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Memory limit in bytes
    pub memory_limit_bytes: usize,
    /// Disk limit in bytes
    pub disk_limit_bytes: u64,
    /// Preload count (±N images)
    pub preload_count: usize,
    /// Memory eviction threshold (0.0-1.0)
    pub eviction_threshold: f32,
}

impl From<&ImageCacheConfig> for CacheConfig {
    fn from(config: &ImageCacheConfig) -> Self {
        Self {
            memory_limit_bytes: config.memory_limit_bytes(),
            disk_limit_bytes: config.disk_limit_bytes(),
            preload_count: config.preload_range,
            eviction_threshold: config.memory_eviction_threshold,
        }
    }
}