use std::path::PathBuf;
use std::fs;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Filesystem cache for storing actual image data
/// Handles WebP/JPEG files on disk with efficient key generation
pub struct FilesystemCache {
    cache_dir: PathBuf,
}

impl FilesystemCache {
    /// Creates a new filesystem cache
    pub fn new(cache_dir: PathBuf) -> Result<Self, String> {
        // Ensure cache directory exists
        if !cache_dir.exists() {
            fs::create_dir_all(&cache_dir)
                .map_err(|e| format!("Failed to create cache directory: {}", e))?;
        }
        
        Ok(Self { cache_dir })
    }
    
    /// Generates a cache key for a given source path and size tier
    pub fn generate_cache_key(source_path: &str, size_tier: &str) -> String {
        let mut hasher = DefaultHasher::new();
        source_path.hash(&mut hasher);
        size_tier.hash(&mut hasher);
        format!("{:x}.webp", hasher.finish())
    }
    
    /// Gets the full path for a cache key
    pub fn get_cache_path(&self, cache_key: &str) -> PathBuf {
        self.cache_dir.join(cache_key)
    }
    
    /// Stores image data to the filesystem cache
    pub fn store(&self, cache_key: &str, data: &[u8]) -> Result<u64, String> {
        let cache_path = self.get_cache_path(cache_key);
        
        // Write data to file
        fs::write(&cache_path, data)
            .map_err(|e| format!("Failed to write cache file: {}", e))?;
        
        // Return file size
        let file_size = fs::metadata(&cache_path)
            .map_err(|e| format!("Failed to get file size: {}", e))?
            .len();
        
        Ok(file_size)
    }
    
    /// Retrieves image data from the filesystem cache
    pub fn retrieve(&self, cache_key: &str) -> Result<Option<Vec<u8>>, String> {
        let cache_path = self.get_cache_path(cache_key);
        
        if !cache_path.exists() {
            return Ok(None);
        }
        
        // Check if file is not empty
        let metadata = fs::metadata(&cache_path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?;
        
        if metadata.len() == 0 {
            // Remove empty file
            let _ = fs::remove_file(&cache_path);
            return Ok(None);
        }
        
        // Read file data
        let data = fs::read(&cache_path)
            .map_err(|e| format!("Failed to read cache file: {}", e))?;
        
        Ok(Some(data))
    }
    
    /// Checks if a cache entry exists
    pub fn exists(&self, cache_key: &str) -> bool {
        let cache_path = self.get_cache_path(cache_key);
        cache_path.exists() && cache_path.metadata().map(|m| m.len() > 0).unwrap_or(false)
    }
    
    /// Removes a cache entry
    pub fn remove(&self, cache_key: &str) -> Result<bool, String> {
        let cache_path = self.get_cache_path(cache_key);
        
        if cache_path.exists() {
            fs::remove_file(&cache_path)
                .map_err(|e| format!("Failed to remove cache file: {}", e))?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    
    /// Removes multiple cache entries
    pub fn remove_batch(&self, cache_keys: &[String]) -> Result<usize, String> {
        let mut removed_count = 0;
        
        for cache_key in cache_keys {
            if self.remove(cache_key)? {
                removed_count += 1;
            }
        }
        
        Ok(removed_count)
    }
    
    /// Clears all cache files
    pub fn clear_all(&self) -> Result<(), String> {
        if self.cache_dir.exists() {
            // Remove all files in cache directory
            let entries = fs::read_dir(&self.cache_dir)
                .map_err(|e| format!("Failed to read cache directory: {}", e))?;
            
            for entry in entries {
                let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
                let path = entry.path();
                
                if path.is_file() {
                    fs::remove_file(&path)
                        .map_err(|e| format!("Failed to remove cache file: {}", e))?;
                }
            }
        }
        
        Ok(())
    }
    
    /// Gets the total size of all cache files
    pub fn get_total_size(&self) -> Result<u64, String> {
        if !self.cache_dir.exists() {
            return Ok(0);
        }
        
        let mut total_size = 0;
        let entries = fs::read_dir(&self.cache_dir)
            .map_err(|e| format!("Failed to read cache directory: {}", e))?;
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            if path.is_file() {
                let metadata = fs::metadata(&path)
                    .map_err(|e| format!("Failed to get file metadata: {}", e))?;
                total_size += metadata.len();
            }
        }
        
        Ok(total_size)
    }
    
    /// Gets the number of cache files
    pub fn get_file_count(&self) -> Result<usize, String> {
        if !self.cache_dir.exists() {
            return Ok(0);
        }
        
        let entries = fs::read_dir(&self.cache_dir)
            .map_err(|e| format!("Failed to read cache directory: {}", e))?;
        
        let mut count = 0;
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            if entry.path().is_file() {
                count += 1;
            }
        }
        
        Ok(count)
    }
    
    /// Gets the cache directory path
    pub fn get_cache_dir(&self) -> &PathBuf {
        &self.cache_dir
    }
    
    /// Validates cache integrity by checking for corrupted files
    pub fn validate_integrity(&self) -> Result<Vec<String>, String> {
        let mut corrupted_files = Vec::new();
        
        if !self.cache_dir.exists() {
            return Ok(corrupted_files);
        }
        
        let entries = fs::read_dir(&self.cache_dir)
            .map_err(|e| format!("Failed to read cache directory: {}", e))?;
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            if path.is_file() {
                // Check if file is readable and not empty
                match fs::metadata(&path) {
                    Ok(metadata) => {
                        if metadata.len() == 0 {
                            if let Some(filename) = path.file_name() {
                                if let Some(filename_str) = filename.to_str() {
                                    corrupted_files.push(filename_str.to_string());
                                }
                            }
                        }
                    }
                    Err(_) => {
                        if let Some(filename) = path.file_name() {
                            if let Some(filename_str) = filename.to_str() {
                                corrupted_files.push(filename_str.to_string());
                            }
                        }
                    }
                }
            }
        }
        
        Ok(corrupted_files)
    }
    
    /// Repairs cache by removing corrupted files
    pub fn repair(&self) -> Result<usize, String> {
        let corrupted_files = self.validate_integrity()?;
        let mut repaired_count = 0;
        
        for filename in corrupted_files {
            let file_path = self.cache_dir.join(&filename);
            if file_path.exists() {
                fs::remove_file(&file_path)
                    .map_err(|e| format!("Failed to remove corrupted file: {}", e))?;
                repaired_count += 1;
            }
        }
        
        Ok(repaired_count)
    }
}