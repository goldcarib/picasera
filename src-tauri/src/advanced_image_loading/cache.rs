use crate::advanced_image_loading::{
    CachedImage, CacheMetadata, CacheStatistics, ImageFormat, ImageSize,
    SqliteImageCache, FilesystemCache
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Multi-tier cache system with memory, SQLite, and filesystem layers
pub struct MultiTierCache {
    /// In-memory cache for fastest access
    memory_cache: Arc<Mutex<HashMap<String, CachedImage>>>,
    /// SQLite cache for metadata persistence
    sqlite_cache: SqliteImageCache,
    /// Filesystem cache for persistent storage
    filesystem_cache: FilesystemCache,
    /// Current memory usage in bytes
    memory_usage: Arc<Mutex<usize>>,
    /// Cache configuration
    config: crate::advanced_image_loading::config::CacheConfig,
}





impl MultiTierCache {
    /// Create new multi-tier cache with configuration
    pub fn new(config: crate::advanced_image_loading::config::CacheConfig) -> Result<Self, String> {
        let sqlite_cache = SqliteImageCache::new()?;
        let cache_dir = sqlite_cache.get_cache_dir().clone();
        let filesystem_cache = FilesystemCache::new(cache_dir)?;

        Ok(Self {
            memory_cache: Arc::new(Mutex::new(HashMap::new())),
            sqlite_cache,
            filesystem_cache,
            memory_usage: Arc::new(Mutex::new(0)),
            config,
        })
    }

    /// Get image from cache (checks all tiers)
    pub fn get(&self, path: &str, size: ImageSize) -> Option<Vec<u8>> {
        // First check if metadata exists in SQLite
        let metadata = match self.sqlite_cache.get_metadata(path, size) {
            Ok(Some(meta)) => meta,
            _ => return None,
        };

        let cache_key = &metadata.cache_key;

        // Check memory cache first
        if let Some(data) = self.get_from_memory(cache_key) {
            return Some(data);
        }

        // Check filesystem cache
        if let Some(data) = self.filesystem_cache.retrieve(cache_key).ok().flatten() {
            // Update access time in SQLite
            let _ = self.sqlite_cache.update_access(cache_key);
            
            // Promote to memory cache
            self.put_in_memory(cache_key.clone(), data.clone(), size, metadata.format);
            return Some(data);
        }

        None
    }

    /// Store image in cache (all tiers)
    pub fn put(&self, path: &str, size: ImageSize, data: Vec<u8>, format: ImageFormat, dimensions: (u32, u32)) -> Result<(), String> {
        let cache_key = FilesystemCache::generate_cache_key(path, size.to_string());

        // Store in filesystem cache first
        let file_size = self.filesystem_cache.store(&cache_key, &data)?;

        // Store metadata in SQLite
        let metadata = CacheMetadata {
            source_path: path.to_string(),
            cache_key: cache_key.clone(),
            size_tier: size,
            file_size,
            dimensions,
            format,
            created_at: SystemTime::now(),
            last_accessed: SystemTime::now(),
            access_count: 1,
        };
        
        self.sqlite_cache.store_metadata(&metadata)?;

        // Store in memory cache
        self.put_in_memory(cache_key, data, size, format);

        Ok(())
    }

    /// Get cache statistics
    pub fn get_statistics(&self) -> CacheStatistics {
        let memory_usage = *self.memory_usage.lock().unwrap();
        let (disk_usage_bytes, total_images) = self.sqlite_cache.get_statistics()
            .unwrap_or((0, 0));

        CacheStatistics {
            memory_usage_mb: memory_usage as f64 / (1024.0 * 1024.0),
            disk_usage_gb: disk_usage_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
            total_images,
            hit_rate: 0.0, // TODO: Track hit rate
            preload_queue_size: 0,
            active_preloads: 0,
        }
    }

    /// Clear all cache tiers
    pub fn clear(&self) -> Result<(), String> {
        // Clear memory cache
        {
            let mut memory_cache = self.memory_cache.lock().unwrap();
            memory_cache.clear();
            *self.memory_usage.lock().unwrap() = 0;
        }

        // Clear filesystem cache
        self.filesystem_cache.clear_all()?;
        
        // Clear SQLite metadata
        self.sqlite_cache.clear_all()?;

        Ok(())
    }

    /// Generate cache key from path and size
    fn generate_cache_key(&self, path: &str, size: ImageSize) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        path.hash(&mut hasher);
        size.hash(&mut hasher);
        format!("{:x}_{}.webp", hasher.finish(), size.to_string())
    }

    /// Get image from memory cache
    fn get_from_memory(&self, cache_key: &str) -> Option<Vec<u8>> {
        let mut memory_cache = self.memory_cache.lock().unwrap();
        
        if let Some(cached_image) = memory_cache.get_mut(cache_key) {
            // Update access time and count
            cached_image.last_accessed = SystemTime::now();
            cached_image.access_count += 1;
            return Some(cached_image.data.clone());
        }

        None
    }

    /// Store image in memory cache with LRU eviction
    fn put_in_memory(&self, cache_key: String, data: Vec<u8>, size: ImageSize, format: ImageFormat) {
        let data_size = data.len();
        
        // Check if we need to evict
        self.evict_if_needed(data_size);

        let cached_image = CachedImage {
            data,
            size,
            format,
            last_accessed: SystemTime::now(),
            access_count: 1,
        };

        {
            let mut memory_cache = self.memory_cache.lock().unwrap();
            memory_cache.insert(cache_key, cached_image);
            *self.memory_usage.lock().unwrap() += data_size;
        }
    }

    /// Evict least recently used items if memory limit exceeded
    fn evict_if_needed(&self, incoming_size: usize) {
        let current_usage = *self.memory_usage.lock().unwrap();
        let target_usage = (self.config.memory_limit_bytes as f32 * self.config.eviction_threshold) as usize;

        if current_usage + incoming_size > self.config.memory_limit_bytes {
            let mut memory_cache = self.memory_cache.lock().unwrap();
            let mut memory_usage = self.memory_usage.lock().unwrap();

            // Collect keys sorted by last access time (oldest first)
            let mut items: Vec<_> = memory_cache.iter().map(|(k, v)| (k.clone(), v.last_accessed, v.data.len())).collect();
            items.sort_by_key(|(_, last_accessed, _)| *last_accessed);

            // Evict oldest items until we're under target
            for (key, _, data_len) in items {
                if *memory_usage <= target_usage {
                    break;
                }

                *memory_usage -= data_len;
                memory_cache.remove(&key);
            }
        }
    }
    
    /// Perform LRU eviction on disk cache
    pub fn evict_lru(&self, target_size: usize) -> Result<usize, String> {
        // Get current cache size
        let (current_size, _) = self.sqlite_cache.get_statistics()?;
        
        if current_size <= target_size as u64 {
            return Ok(0);
        }
        
        // Get LRU entries
        let lru_entries = self.sqlite_cache.get_lru_entries(1000)?;
        
        let mut evicted_count = 0;
        let mut evicted_bytes = 0u64;
        let mut cache_keys_to_remove = Vec::new();
        
        for entry in lru_entries {
            if evicted_bytes >= (current_size - target_size as u64) {
                break;
            }
            
            // Remove from filesystem
            if self.filesystem_cache.remove(&entry.cache_key)? {
                evicted_bytes += entry.file_size;
                evicted_count += 1;
                cache_keys_to_remove.push(entry.cache_key.clone());
                
                // Remove from memory cache
                let mut memory_cache = self.memory_cache.lock().unwrap();
                if let Some(cached) = memory_cache.remove(&entry.cache_key) {
                    *self.memory_usage.lock().unwrap() -= cached.data.len();
                }
            }
        }
        
        // Remove metadata from SQLite
        if !cache_keys_to_remove.is_empty() {
            self.sqlite_cache.remove_entries(&cache_keys_to_remove)?;
        }
        
        Ok(evicted_count)
    }
}



