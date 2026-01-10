use crate::advanced_image_loading::{
    ImageCacheConfig, ImageData, ImageFormat, ImageRequest, ImageSize, MultiTierCache,
    ImagePreloader, Priority, CacheStatistics, PreloadStatus, ImageProcessor,
};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;


/// Main orchestrator for the advanced image loading system
pub struct ImageLoadingManager {
    /// Multi-tier cache system
    cache: Arc<MultiTierCache>,
    /// Image preloader service
    preloader: Arc<Mutex<ImagePreloader>>,
    /// Image processor with decoder factory
    processor: Arc<ImageProcessor>,
    /// Configuration
    config: ImageCacheConfig,
    /// Request queue for priority handling
    request_queue: Arc<Mutex<Vec<ImageRequest>>>,
    /// Performance metrics
    metrics: Arc<Mutex<HashMap<String, f64>>>,
}

impl ImageLoadingManager {
    /// Create new image loading manager
    pub fn new(config: ImageCacheConfig) -> Result<Self, String> {
        // Validate configuration
        config.validate()?;

        // Create cache with configuration
        let cache_config = crate::advanced_image_loading::config::CacheConfig::from(&config);
        let cache = Arc::new(MultiTierCache::new(cache_config)?);

        // Create preloader with configuration
        let preload_config = crate::advanced_image_loading::config::PreloadConfig::from(&config);
        let mut preloader = ImagePreloader::new(preload_config);
        preloader.start()?;

        // Create image processor
        let processor = Arc::new(ImageProcessor::new());

        Ok(Self {
            cache,
            preloader: Arc::new(Mutex::new(preloader)),
            processor,
            config,
            request_queue: Arc::new(Mutex::new(Vec::new())),
            metrics: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// Load image with progressive loading (thumbnail → preview → full)
    pub async fn load_image_progressive(
        &self,
        path: &str,
        priority: Priority,
    ) -> Result<Vec<ImageData>, String> {
        let start_time = std::time::Instant::now();
        let mut results = Vec::new();

        // Load in progressive order: Thumbnail → Preview → Full
        let sizes = [ImageSize::Thumbnail, ImageSize::Preview, ImageSize::Full];

        for size in &sizes {
            if let Some(cached_data) = self.cache.get(path, *size) {
                // Cache hit - return immediately
                let image_data = ImageData {
                    data: cached_data,
                    width: 0, // TODO: Store dimensions in cache metadata
                    height: 0,
                    format: ImageFormat::Webp, // Cached format
                    size_tier: *size,
                    file_size: 0,
                };
                results.push(image_data);
            } else {
                // Cache miss - generate and cache
                match self.generate_image(path, *size).await {
                    Ok(image_data) => {
                        // Store in cache
                        let _ = self.cache.put(path, *size, image_data.data.clone(), image_data.format, (image_data.width, image_data.height));
                        results.push(image_data);
                    }
                    Err(e) => {
                        eprintln!("❌ [ERROR] Failed to generate {} for {}: {}", size.to_string(), path, e);
                        // Continue with next size on error
                    }
                }
            }

            // For immediate priority, return first available result
            if priority == Priority::Immediate && !results.is_empty() {
                break;
            }
        }

        // Record performance metrics
        let load_time = start_time.elapsed().as_millis() as f64;
        self.record_metric(&format!("load_time_{}", priority as u8), load_time);

        if results.is_empty() {
            Err(format!("Failed to load any resolution for: {}", path))
        } else {
            Ok(results)
        }
    }

    /// Preload adjacent images around current position
    pub fn preload_adjacent(&self, photo_paths: &[String], current_index: usize) {
        // Use default range of 2 for backward compatibility
        self.preload_adjacent_with_range(photo_paths, current_index, 2);
    }

    /// Preload adjacent images with configurable range
    pub fn preload_adjacent_with_range(&self, photo_paths: &[String], current_index: usize, range: usize) {
        if photo_paths.is_empty() || current_index >= photo_paths.len() {
            #[cfg(debug_assertions)]
            eprintln!("Invalid preload parameters: paths={}, index={}", photo_paths.len(), current_index);
            return;
        }

        // Calculate range boundaries
        let start = current_index.saturating_sub(range);
        let end = std::cmp::min(current_index + range + 1, photo_paths.len());
        
        // Extract only adjacent photos within range
        let adjacent_photos: Vec<String> = photo_paths[start..end].to_vec();
        
        // Adjust current index for the subset
        let adjusted_index = current_index - start;
        
        #[cfg(debug_assertions)]
        eprintln!("Preloading {} photos (range ±{}) around index {} (adjusted: {})", 
                 adjacent_photos.len(), range, current_index, adjusted_index);
        
        let preloader = self.preloader.lock().unwrap();
        
        // Preload thumbnails for adjacent photos only
        preloader.preload_around(&adjacent_photos, adjusted_index, ImageSize::Thumbnail);
        
        // Then preload previews for immediate neighbors only
        if adjusted_index > 0 {
            preloader.preload_around(&[adjacent_photos[adjusted_index - 1].clone()], 0, ImageSize::Preview);
        }
        if adjusted_index + 1 < adjacent_photos.len() {
            preloader.preload_around(&[adjacent_photos[adjusted_index + 1].clone()], 0, ImageSize::Preview);
        }
    }

    /// Cancel preload operations for specific paths
    pub fn cancel_preloads(&self, paths: &[String]) {
        let preloader = self.preloader.lock().unwrap();
        preloader.cancel_preloads(paths);
    }

    /// Get cache statistics
    pub fn get_cache_statistics(&self) -> CacheStatistics {
        self.cache.get_statistics()
    }

    /// Get preload status
    pub fn get_preload_status(&self) -> PreloadStatus {
        let preloader = self.preloader.lock().unwrap();
        preloader.get_status()
    }

    /// Clear all caches
    pub fn clear_cache(&self) -> Result<(), String> {
        // Clear multi-tier cache
        self.cache.clear()?;
        
        // Clear preload queue
        let preloader = self.preloader.lock().unwrap();
        preloader.clear_all();
        
        Ok(())
    }

    /// Update configuration at runtime
    pub fn update_config(&mut self, new_config: ImageCacheConfig) -> Result<(), String> {
        new_config.validate()?;
        self.config = new_config;
        Ok(())
    }

    /// Get performance metrics
    pub fn get_metrics(&self) -> HashMap<String, f64> {
        self.metrics.lock().unwrap().clone()
    }

    /// Generate image at specific resolution using image processor
    async fn generate_image(&self, path: &str, size: ImageSize) -> Result<ImageData, String> {
        let path_buf = std::path::Path::new(path);
        
        // Detect original format
        let original_format = self.detect_format(path)?;
        
        // Get optimal cache format for this size tier
        let cache_format = self.processor.get_cache_format(original_format, size);
        
        // Process image with target size and format
        let processed_data = self.processor.process_image(path_buf, size, cache_format)?;
        
        // Use imagesize crate to get original dimensions quickly (more efficient)
        let dimensions = imagesize::size(path_buf)
            .map_err(|e| format!("Failed to get image dimensions: {}", e))?;
        let (original_width, original_height) = (dimensions.width, dimensions.height);
        
        // Calculate target dimensions based on size tier
        let (width, height) = self.processor.calculate_target_dimensions(
            original_width as u32, 
            original_height as u32, 
            size
        );
        
        Ok(ImageData {
            data: processed_data.clone(),
            width,
            height,
            format: cache_format,
            size_tier: size,
            file_size: processed_data.len(),
        })
    }

    /// Detect image format from file extension
    fn detect_format(&self, path: &str) -> Result<ImageFormat, String> {
        let path = Path::new(path);
        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .ok_or("No file extension")?
            .to_lowercase();

        match extension.as_str() {
            "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
            "png" => Ok(ImageFormat::Png),
            "webp" => Ok(ImageFormat::Webp),
            "heic" => Ok(ImageFormat::Heic),
            "avif" => Ok(ImageFormat::Avif),
            "tiff" | "tif" => Ok(ImageFormat::Tiff),
            "cr2" | "cr3" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Canon)),
            "nef" | "nrw" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Nikon)),
            "arw" | "srf" | "sr2" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Sony)),
            "dng" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Adobe)),
            "raf" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Fujifilm)),
            "orf" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Olympus)),
            "rw2" => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Panasonic)),
            _ => Ok(ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Other)),
        }
    }

    /// Record performance metric
    fn record_metric(&self, key: &str, value: f64) {
        let mut metrics = self.metrics.lock().unwrap();
        metrics.insert(key.to_string(), value);
    }
}

impl Drop for ImageLoadingManager {
    fn drop(&mut self) {
        // Preloader will be stopped automatically when dropped
    }
}

/// Global image loading manager instance
static mut GLOBAL_MANAGER: Option<ImageLoadingManager> = None;
static INIT: std::sync::Once = std::sync::Once::new();

/// Initialize global image loading manager
pub fn initialize_image_loading(config: ImageCacheConfig) -> Result<(), String> {
    eprintln!("🔧 [DEBUG] initialize_image_loading called with config: {:?}", config);
    INIT.call_once(|| {
        eprintln!("🔧 [DEBUG] INIT.call_once executing");
        unsafe {
            match ImageLoadingManager::new(config) {
                Ok(manager) => {
                    eprintln!("🔧 [DEBUG] ImageLoadingManager created successfully");
                    GLOBAL_MANAGER = Some(manager);
                }
                Err(e) => {
                    eprintln!("❌ [DEBUG] Failed to initialize image loading manager: {}", e);
                }
            }
        }
    });
    eprintln!("🔧 [DEBUG] initialize_image_loading completed");
    Ok(())
}

/// Get global image loading manager
pub fn get_image_loading_manager() -> Option<&'static ImageLoadingManager> {
    unsafe { GLOBAL_MANAGER.as_ref() }
}