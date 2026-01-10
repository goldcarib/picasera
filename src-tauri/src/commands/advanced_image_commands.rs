use crate::advanced_image_loading::{
    ImageCacheConfig, ImageData, ImageSize, Priority, CacheStatistics, PreloadStatus,
    get_image_loading_manager, initialize_image_loading,
};

/// Load image with progressive loading (thumbnail → preview → full)
#[tauri::command]
pub async fn load_image_progressive(
    path: String,
    priority: u8, // 0=Low, 1=Normal, 2=High, 3=Immediate
) -> Result<Vec<ImageData>, String> {
    let priority = match priority {
        3 => Priority::Immediate, // Frontend: 'Immediate' -> 3
        2 => Priority::High,      // Frontend: 'High' -> 2  
        1 => Priority::Normal,    // Frontend: 'Normal' -> 1
        0 => Priority::Low,       // Frontend: 'Low' -> 0
        _ => Priority::Normal,
    };
    
    if let Some(manager) = get_image_loading_manager() {
        manager.load_image_progressive(&path, priority).await
    } else {
        eprintln!("❌ [ERROR] Image loading manager not initialized!");
        Err("Image loading manager not initialized".to_string())
    }
}

/// Preload adjacent images around current position
#[tauri::command]
pub async fn preload_adjacent_images(
    photo_paths: Vec<String>,
    current_index: usize,
    range: Option<usize>,
) -> Result<(), String> {
    if let Some(manager) = get_image_loading_manager() {
        let preload_range = range.unwrap_or(2); // Default to ±2 images
        manager.preload_adjacent_with_range(&photo_paths, current_index, preload_range);
        Ok(())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Cancel preload operations for specific paths
#[tauri::command]
pub async fn cancel_image_preloads(paths: Vec<String>) -> Result<(), String> {
    if let Some(manager) = get_image_loading_manager() {
        manager.cancel_preloads(&paths);
        Ok(())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Get cache statistics
#[tauri::command]
pub async fn get_image_cache_statistics() -> Result<CacheStatistics, String> {
    if let Some(manager) = get_image_loading_manager() {
        Ok(manager.get_cache_statistics())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Get preload status
#[tauri::command]
pub async fn get_image_preload_status() -> Result<PreloadStatus, String> {
    if let Some(manager) = get_image_loading_manager() {
        Ok(manager.get_preload_status())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Configure image cache settings
#[tauri::command]
pub async fn configure_image_cache(config: ImageCacheConfig) -> Result<(), String> {
    // Validate configuration
    config.validate()?;
    
    // Initialize or reinitialize the image loading manager
    initialize_image_loading(config)?;
    
    Ok(())
}

/// Clear image cache
#[tauri::command]
pub async fn clear_image_cache() -> Result<(), String> {
    if let Some(manager) = get_image_loading_manager() {
        manager.clear_cache()
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Get performance metrics
#[tauri::command]
pub async fn get_image_loading_metrics() -> Result<std::collections::HashMap<String, f64>, String> {
    if let Some(manager) = get_image_loading_manager() {
        Ok(manager.get_metrics())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Initialize image loading system with default configuration
#[tauri::command]
pub async fn initialize_image_loading_system() -> Result<(), String> {
    eprintln!("🔧 [DEBUG] initialize_image_loading_system called");
    let config = ImageCacheConfig::default();
    eprintln!("🔧 [DEBUG] Created default config: {:?}", config);
    let result = initialize_image_loading(config);
    eprintln!("🔧 [DEBUG] initialize_image_loading result: {:?}", result);
    result
}

/// Load single image at specific size (for direct access)
#[tauri::command]
pub async fn load_image_at_size(
    path: String,
    size: String, // "thumbnail", "preview", or "full"
) -> Result<ImageData, String> {
    let image_size = match size.to_lowercase().as_str() {
        "thumbnail" => ImageSize::Thumbnail,
        "preview" => ImageSize::Preview,
        "full" => ImageSize::Full,
        _ => return Err("Invalid size. Use 'thumbnail', 'preview', or 'full'".to_string()),
    };
    
    if let Some(manager) = get_image_loading_manager() {
        let results = manager.load_image_progressive(&path, Priority::Immediate).await?;
        
        // Find the requested size in results
        for image_data in &results {
            if image_data.size_tier == image_size {
                return Ok(image_data.clone());
            }
        }
        
        // If not found, return the first available
        results.into_iter().next()
            .ok_or_else(|| "No image data available".to_string())
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Check if image is cached at specific size
#[tauri::command]
pub async fn is_image_cached(_path: String, size: String) -> Result<bool, String> {
    let _image_size = match size.to_lowercase().as_str() {
        "thumbnail" => ImageSize::Thumbnail,
        "preview" => ImageSize::Preview,
        "full" => ImageSize::Full,
        _ => return Err("Invalid size. Use 'thumbnail', 'preview', or 'full'".to_string()),
    };
    
    if let Some(manager) = get_image_loading_manager() {
        // Try to get from cache without generating
        let _cache_stats = manager.get_cache_statistics();
        // For now, we can't directly check cache without the cache reference
        // This would need to be implemented in the manager
        Ok(false) // Placeholder - would need cache.get() method exposed
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

/// Warm up cache by preloading a batch of images
#[tauri::command]
pub async fn warmup_image_cache(
    photo_paths: Vec<String>,
    size: String,
) -> Result<usize, String> {
    let image_size = match size.to_lowercase().as_str() {
        "thumbnail" => ImageSize::Thumbnail,
        "preview" => ImageSize::Preview,
        "full" => ImageSize::Full,
        _ => return Err("Invalid size. Use 'thumbnail', 'preview', or 'full'".to_string()),
    };
    
    if let Some(manager) = get_image_loading_manager() {
        let mut loaded_count = 0;
        
        for path in photo_paths {
            // For warmup, we just need to trigger loading at the specified size
            // The load_image_progressive will handle caching automatically
            match manager.load_image_progressive(&path, Priority::Low).await {
                Ok(results) => {
                    // Check if we got the requested size
                    if results.iter().any(|data| data.size_tier == image_size) {
                        loaded_count += 1;
                    }
                },
                Err(e) => eprintln!("Failed to warm up cache for {}: {}", path, e),
            }
        }
        
        Ok(loaded_count)
    } else {
        Err("Image loading manager not initialized".to_string())
    }
}

// Commands with names that match the registration in lib.rs

/// Initialize advanced image loading system (alias for initialize_image_loading_system)
#[tauri::command]
pub async fn init_advanced_image_loading() -> Result<(), String> {
    eprintln!("🔧 [DEBUG] init_advanced_image_loading called");
    let result = initialize_image_loading_system().await;
    eprintln!("🔧 [DEBUG] init_advanced_image_loading result: {:?}", result);
    result
}

/// Load image at specific size (alias for load_image_at_size)
#[tauri::command]
pub async fn load_image_size(path: String, size: String) -> Result<ImageData, String> {
    load_image_at_size(path, size).await
}

/// Cancel preloads (alias for cancel_image_preloads)
#[tauri::command]
pub async fn cancel_preloads(paths: Vec<String>) -> Result<(), String> {
    cancel_image_preloads(paths).await
}

/// Get advanced cache statistics (alias for get_image_cache_statistics)
#[tauri::command]
pub async fn get_advanced_cache_statistics() -> Result<CacheStatistics, String> {
    get_image_cache_statistics().await
}

/// Get preload status (alias for get_image_preload_status)
#[tauri::command]
pub async fn get_preload_status() -> Result<PreloadStatus, String> {
    get_image_preload_status().await
}

/// Clear advanced cache (alias for clear_image_cache)
#[tauri::command]
pub async fn clear_advanced_cache() -> Result<(), String> {
    clear_image_cache().await
}

/// Update advanced cache config (alias for configure_image_cache)
#[tauri::command]
pub async fn update_advanced_cache_config(config: ImageCacheConfig) -> Result<(), String> {
    configure_image_cache(config).await
}

/// Get advanced image metrics (alias for get_image_loading_metrics)
#[tauri::command]
pub async fn get_advanced_image_metrics() -> Result<std::collections::HashMap<String, f64>, String> {
    get_image_loading_metrics().await
}

/// Check if advanced image loading is available
#[tauri::command]
pub async fn is_advanced_image_loading_available() -> Result<bool, String> {
    // DISABLED: Advanced image loading system disabled due to memory issues
    // Always return false to prevent usage
    Ok(false)
}

/// Get default advanced image configuration
#[tauri::command]
pub async fn get_default_advanced_image_config() -> Result<ImageCacheConfig, String> {
    Ok(ImageCacheConfig::default())
}