use crate::advanced_image_loading::{CacheMetadata, ImageSize, ImageFormat};
use crate::database::DB_POOL;
use rusqlite::params;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// SQLite-based cache backend for image metadata
/// Uses the existing database connection pool for optimal performance
pub struct SqliteImageCache {
    cache_dir: PathBuf,
}

impl SqliteImageCache {
    /// Creates a new SQLite image cache
    pub fn new() -> Result<Self, String> {
        let cache_dir = Self::get_cache_directory()?;
        
        // Ensure cache directory exists
        if !cache_dir.exists() {
            std::fs::create_dir_all(&cache_dir)
                .map_err(|e| format!("Failed to create cache directory: {}", e))?;
        }
        
        let cache = Self { cache_dir };
        
        // Initialize the image cache table
        cache.initialize_schema()?;
        
        Ok(cache)
    }
    
    /// Gets the cache directory path
    fn get_cache_directory() -> Result<PathBuf, String> {
        let cache_dir = dirs::cache_dir()
            .ok_or_else(|| "Could not determine cache directory".to_string())?;
        
        Ok(cache_dir.join("picasera").join("image_cache"))
    }
    
    /// Initializes the image cache database schema
    fn initialize_schema(&self) -> Result<(), String> {
        DB_POOL.execute(|conn| {
            // Create the image_cache table if it doesn't exist
            conn.execute(
                r#"
                CREATE TABLE IF NOT EXISTS image_cache (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    source_path TEXT NOT NULL,
                    cache_key TEXT NOT NULL UNIQUE,
                    size_tier TEXT NOT NULL,
                    file_size INTEGER NOT NULL,
                    width INTEGER NOT NULL,
                    height INTEGER NOT NULL,
                    format TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    last_accessed INTEGER NOT NULL,
                    access_count INTEGER DEFAULT 1,
                    UNIQUE(source_path, size_tier)
                )
                "#,
                [],
            ).map_err(|e| format!("Failed to create image_cache table: {}", e))?;
            
            // Create indexes for optimal query performance
            conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_image_cache_last_accessed ON image_cache(last_accessed)",
                [],
            ).map_err(|e| format!("Failed to create last_accessed index: {}", e))?;
            
            conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_image_cache_source_path ON image_cache(source_path)",
                [],
            ).map_err(|e| format!("Failed to create source_path index: {}", e))?;
            
            conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_image_cache_size_tier ON image_cache(size_tier)",
                [],
            ).map_err(|e| format!("Failed to create size_tier index: {}", e))?;
            
            conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_image_cache_cache_key ON image_cache(cache_key)",
                [],
            ).map_err(|e| format!("Failed to create cache_key index: {}", e))?;
            
            Ok(())
        })
    }
    
    /// Gets cache metadata for a specific image and size
    pub fn get_metadata(&self, path: &str, size: ImageSize) -> Result<Option<CacheMetadata>, String> {
        DB_POOL.execute(|conn| {
            let mut stmt = conn.prepare(
                "SELECT cache_key, file_size, width, height, format, created_at, last_accessed, access_count 
                 FROM image_cache 
                 WHERE source_path = ?1 AND size_tier = ?2"
            ).map_err(|e| format!("Failed to prepare metadata query: {}", e))?;
            
            let result = stmt.query_row(
                params![path, size.to_string()],
                |row| {
                    let cache_key: String = row.get(0)?;
                    let file_size: i64 = row.get(1)?;
                    let width: u32 = row.get(2)?;
                    let height: u32 = row.get(3)?;
                    let format_str: String = row.get(4)?;
                    let created_at: i64 = row.get(5)?;
                    let last_accessed: i64 = row.get(6)?;
                    let access_count: u32 = row.get(7)?;
                    
                    // Parse format string back to ImageFormat
                    let format = Self::parse_image_format(&format_str);
                    
                    Ok(CacheMetadata {
                        source_path: path.to_string(),
                        cache_key,
                        size_tier: size,
                        file_size: file_size as u64,
                        dimensions: (width, height),
                        format,
                        created_at: UNIX_EPOCH + std::time::Duration::from_secs(created_at as u64),
                        last_accessed: UNIX_EPOCH + std::time::Duration::from_secs(last_accessed as u64),
                        access_count,
                    })
                }
            );
            
            match result {
                Ok(metadata) => Ok(Some(metadata)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(format!("Failed to query metadata: {}", e)),
            }
        })
    }
    
    /// Stores cache metadata for an image
    pub fn store_metadata(&self, metadata: &CacheMetadata) -> Result<(), String> {
        DB_POOL.execute(|conn| {
            let created_at = metadata.created_at
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64;
            
            let last_accessed = metadata.last_accessed
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64;
            
            conn.execute(
                r#"
                INSERT OR REPLACE INTO image_cache 
                (source_path, cache_key, size_tier, file_size, width, height, format, created_at, last_accessed, access_count)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                "#,
                params![
                    metadata.source_path,
                    metadata.cache_key,
                    metadata.size_tier.to_string(),
                    metadata.file_size as i64,
                    metadata.dimensions.0,
                    metadata.dimensions.1,
                    metadata.format.to_string(),
                    created_at,
                    last_accessed,
                    metadata.access_count
                ],
            ).map_err(|e| format!("Failed to store metadata: {}", e))?;
            
            Ok(())
        })
    }
    
    /// Updates the last accessed timestamp for a cache entry
    pub fn update_access(&self, cache_key: &str) -> Result<(), String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        
        DB_POOL.execute(|conn| {
            conn.execute(
                "UPDATE image_cache SET last_accessed = ?1, access_count = access_count + 1 WHERE cache_key = ?2",
                params![now, cache_key],
            ).map_err(|e| format!("Failed to update access time: {}", e))?;
            
            Ok(())
        })
    }
    
    /// Gets LRU entries for eviction (oldest first)
    pub fn get_lru_entries(&self, limit: usize) -> Result<Vec<CacheMetadata>, String> {
        DB_POOL.execute(|conn| {
            let mut stmt = conn.prepare(
                r#"
                SELECT source_path, cache_key, size_tier, file_size, width, height, format, created_at, last_accessed, access_count
                FROM image_cache 
                ORDER BY last_accessed ASC 
                LIMIT ?1
                "#
            ).map_err(|e| format!("Failed to prepare LRU query: {}", e))?;
            
            let rows = stmt.query_map(params![limit], |row| {
                let source_path: String = row.get(0)?;
                let cache_key: String = row.get(1)?;
                let size_tier_str: String = row.get(2)?;
                let file_size: i64 = row.get(3)?;
                let width: u32 = row.get(4)?;
                let height: u32 = row.get(5)?;
                let format_str: String = row.get(6)?;
                let created_at: i64 = row.get(7)?;
                let last_accessed: i64 = row.get(8)?;
                let access_count: u32 = row.get(9)?;
                
                let size_tier = ImageSize::from_string(&size_tier_str)
                    .unwrap_or(ImageSize::Thumbnail);
                let format = Self::parse_image_format(&format_str);
                
                Ok(CacheMetadata {
                    source_path,
                    cache_key,
                    size_tier,
                    file_size: file_size as u64,
                    dimensions: (width, height),
                    format,
                    created_at: UNIX_EPOCH + std::time::Duration::from_secs(created_at as u64),
                    last_accessed: UNIX_EPOCH + std::time::Duration::from_secs(last_accessed as u64),
                    access_count,
                })
            }).map_err(|e| format!("Failed to execute LRU query: {}", e))?;
            
            let mut entries = Vec::new();
            for row in rows {
                entries.push(row.map_err(|e| format!("Failed to parse LRU row: {}", e))?);
            }
            
            Ok(entries)
        })
    }
    
    /// Gets cache statistics
    pub fn get_statistics(&self) -> Result<(u64, usize), String> {
        DB_POOL.execute(|conn| {
            let (total_size, count): (i64, i64) = conn.query_row(
                "SELECT COALESCE(SUM(file_size), 0), COUNT(*) FROM image_cache",
                [],
                |row| Ok((row.get(0)?, row.get(1)?))
            ).map_err(|e| format!("Failed to get cache statistics: {}", e))?;
            
            Ok((total_size as u64, count as usize))
        })
    }
    
    /// Removes cache entries by cache keys
    pub fn remove_entries(&self, cache_keys: &[String]) -> Result<usize, String> {
        if cache_keys.is_empty() {
            return Ok(0);
        }
        
        DB_POOL.execute(|conn| {
            let placeholders = cache_keys.iter().map(|_| "?").collect::<Vec<_>>().join(",");
            let query = format!("DELETE FROM image_cache WHERE cache_key IN ({})", placeholders);
            
            let params: Vec<&dyn rusqlite::ToSql> = cache_keys.iter()
                .map(|k| k as &dyn rusqlite::ToSql)
                .collect();
            
            let removed = conn.execute(&query, params.as_slice())
                .map_err(|e| format!("Failed to remove cache entries: {}", e))?;
            
            Ok(removed)
        })
    }
    
    /// Clears all cache entries
    pub fn clear_all(&self) -> Result<(), String> {
        DB_POOL.execute(|conn| {
            conn.execute("DELETE FROM image_cache", [])
                .map_err(|e| format!("Failed to clear cache: {}", e))?;
            
            Ok(())
        })
    }
    
    /// Gets the cache directory path
    pub fn get_cache_dir(&self) -> &PathBuf {
        &self.cache_dir
    }
    
    /// Parses image format string back to ImageFormat enum
    fn parse_image_format(format_str: &str) -> ImageFormat {
        match format_str.to_lowercase().as_str() {
            "jpeg" => ImageFormat::Jpeg,
            "png" => ImageFormat::Png,
            "webp" => ImageFormat::Webp,
            "heic" => ImageFormat::Heic,
            "avif" => ImageFormat::Avif,
            "tiff" => ImageFormat::Tiff,
            s if s.starts_with("raw_") => {
                // Parse RAW format variants
                match &s[4..] {
                    "canon" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Canon),
                    "nikon" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Nikon),
                    "sony" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Sony),
                    "adobe" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Adobe),
                    "fujifilm" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Fujifilm),
                    "olympus" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Olympus),
                    "panasonic" => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Panasonic),
                    _ => ImageFormat::Raw(crate::advanced_image_loading::RawFormat::Other),
                }
            }
            _ => ImageFormat::Jpeg, // Default fallback
        }
    }
}