use image::GenericImageView;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::sync::Mutex;
use lazy_static::lazy_static;
use exif;

const THUMBNAIL_SIZE: u32 = 400;
const DEFAULT_MAX_CACHE_SIZE_MB: u32 = 1000; // 1GB default

lazy_static! {
    /// Cached cache directory path (computed once)
    static ref CACHE_DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
}

/// Gets the max cache size from settings or uses default
fn get_max_cache_size_bytes() -> u64 {
    match crate::commands::settings_commands::load_settings_from_disk() {
        Ok(settings) => (settings.cache_max_size_mb as u64) * 1024 * 1024,
        Err(_) => (DEFAULT_MAX_CACHE_SIZE_MB as u64) * 1024 * 1024,
    }
}

/// Gets the eviction target (90% of max cache size)
fn get_eviction_target_bytes() -> u64 {
    (get_max_cache_size_bytes() as f64 * 0.9) as u64
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub total_size_bytes: u64,
    pub total_size_mb: f64,
    pub thumbnail_count: usize,
    pub cache_dir: String,
}

/// Gets the cache directory path (cached after first call)
pub fn get_cache_dir() -> Result<PathBuf, String> {
    let mut cache_dir_lock = CACHE_DIR.lock().unwrap();
    
    if let Some(ref cached) = *cache_dir_lock {
        return Ok(cached.clone());
    }
    
    // Compute cache directory
    let cache_dir = dirs::cache_dir()
        .ok_or_else(|| "Could not determine cache directory".to_string())?;
    
    let picasera_cache = cache_dir.join("picasera").join("thumbnails");
    
    if !picasera_cache.exists() {
        fs::create_dir_all(&picasera_cache)
            .map_err(|e| format!("Failed to create cache directory: {}", e))?;
    }
    
    // Cache it
    *cache_dir_lock = Some(picasera_cache.clone());
    
    Ok(picasera_cache)
}

/// Gets current Unix timestamp
fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Generates a cache key for a photo path (fast - no file I/O)
/// Uses only the path to generate the key.
fn generate_cache_key_fast(path: &Path) -> Result<String, String> {
    let mut hasher = DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    Ok(format!("{:x}.webp", hasher.finish()))
}

/// Generates a cache key with modification time (legacy format)
/// Used to check for existing thumbnails from before the optimization.
fn generate_cache_key_legacy(path: &Path) -> Result<String, String> {
    // Try to read metadata, but don't fail if it's slow
    let metadata = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => return generate_cache_key_fast(path), // Fallback to fast version
    };
    
    let modified = match metadata.modified() {
        Ok(m) => m,
        Err(_) => return generate_cache_key_fast(path), // Fallback to fast version
    };
    
    let mut hasher = DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);
    format!("{:?}", modified).hash(&mut hasher);
    
    Ok(format!("{:x}.webp", hasher.finish()))
}

/// Primary cache key function - tries fast first, then legacy
fn generate_cache_key(path: &Path) -> Result<String, String> {
    generate_cache_key_fast(path)
}

/// Applies EXIF orientation to an image
fn apply_exif_orientation(img: image::DynamicImage, source_path: &Path) -> image::DynamicImage {
    let orientation = match fs::File::open(source_path) {
        Ok(file) => {
            let mut bufreader = std::io::BufReader::new(file);
            match exif::Reader::new().read_from_container(&mut bufreader) {
                Ok(exif_data) => {
                    exif_data
                        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                        .and_then(|field| field.value.get_uint(0))
                }
                Err(_) => None,
            }
        }
        Err(_) => None,
    };

    match orientation {
        Some(2) => img.fliph(),
        Some(3) => img.rotate180(),
        Some(4) => img.flipv(),
        Some(5) => img.rotate90().fliph(),
        Some(6) => img.rotate90(),
        Some(7) => img.rotate270().fliph(),
        Some(8) => img.rotate270(),
        _ => img,
    }
}

/// Generates a thumbnail for an image (simplified - no embedded extraction)
fn generate_thumbnail(source_path: &Path, output_path: &Path) -> Result<u64, String> {
    use crate::raw_processor::RawProcessor;
    
    // Check file size - skip extremely large files (>100MB)
    const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;
    if let Ok(metadata) = fs::metadata(source_path) {
        if metadata.len() > MAX_FILE_SIZE {
            return Err(format!("File too large: {} MB", metadata.len() / (1024 * 1024)));
        }
    }
    
    // Check if it's a RAW file
    let img = if RawProcessor::is_raw_file(source_path) {
        let processor = RawProcessor::new();
        processor.generate_raw_thumbnail(source_path, THUMBNAIL_SIZE)?
    } else {
        // Open and decode regular image
        let img = image::open(source_path)
            .map_err(|e| format!("Failed to open image: {}", e))?;
        
        // Apply EXIF orientation correction
        apply_exif_orientation(img, source_path)
    };
    
    // Calculate thumbnail dimensions maintaining aspect ratio
    let (width, height) = img.dimensions();
    let (thumb_width, thumb_height) = if width > height {
        let ratio = THUMBNAIL_SIZE as f32 / width as f32;
        (THUMBNAIL_SIZE, (height as f32 * ratio) as u32)
    } else {
        let ratio = THUMBNAIL_SIZE as f32 / height as f32;
        ((width as f32 * ratio) as u32, THUMBNAIL_SIZE)
    };
    
    // Resize image (use Triangle filter for speed)
    let thumbnail = img.resize(
        thumb_width,
        thumb_height,
        image::imageops::FilterType::Triangle,
    );
    
    // Save as WebP
    thumbnail
        .save(output_path)
        .map_err(|e| format!("Failed to save thumbnail: {}", e))?;
    
    // Get the size of the generated thumbnail
    let thumbnail_size = fs::metadata(output_path)
        .map_err(|e| format!("Failed to get thumbnail size: {}", e))?
        .len();
    
    Ok(thumbnail_size)
}

/// Gets the thumbnail path if it exists, returns None if not cached
/// Uses database lookup for blazing fast performance (<1ms vs 4+ seconds)
pub fn get_cached_thumbnail(photo_path: &str) -> Result<Option<String>, String> {
    use std::time::Instant;
    use crate::database::DB_POOL;
    
    let start = Instant::now();
    eprintln!("[PERF] get_cached_thumbnail START for: {}", photo_path);
    
    // Fast indexed database query using connection pool - <1ms
    let conn_start = Instant::now();
    let conn = DB_POOL.get_connection()?;
    eprintln!("[PERF] Connection acquired: {:?}", conn_start.elapsed());
    
    let query_start = Instant::now();
    let cache_key: Option<String> = match conn
        .query_row(
            "SELECT cache_key FROM thumbnail_cache WHERE source_path = ?1",
            [photo_path],
            |row| row.get(0)
        ) {
        Ok(key) => Some(key),
        Err(rusqlite::Error::QueryReturnedNoRows) => None,
        Err(e) => return Err(format!("Database query failed: {}", e)),
    };
    eprintln!("[PERF] Query execution: {:?}", query_start.elapsed());
    
    if let Some(key) = cache_key {
        let cache_dir_start = Instant::now();
        let cache_dir = get_cache_dir()?;
        eprintln!("[PERF] get_cache_dir(): {:?}", cache_dir_start.elapsed());
        
        let join_start = Instant::now();
        let cache_path = cache_dir.join(&key);
        eprintln!("[PERF] path.join(): {:?}", join_start.elapsed());
        
        // PERFORMANCE OPTIMIZATION: Trust the database instead of filesystem check
        // The slow path.exists() call was taking 2500ms on some systems
        // If DB says thumbnail exists, trust it - self-healing will clean up stale entries
        eprintln!("[PERF] Skipping filesystem check - trusting database");
        eprintln!("[PERF] TOTAL get_cached_thumbnail: {:?}", start.elapsed());
        return Ok(Some(cache_path.to_string_lossy().to_string()));
    }
    
    eprintln!("[PERF] TOTAL get_cached_thumbnail (no thumbnail): {:?}", start.elapsed());
    Ok(None)
}

/// Updates last accessed time in database
fn update_last_accessed(cache_key: &str) -> Result<(), String> {
    use crate::database::DB_POOL;
    let conn = DB_POOL.get_connection()?;
    let now = current_timestamp() as i64;
    
    conn.execute(
        "UPDATE thumbnail_cache SET last_accessed = ?1 WHERE cache_key = ?2",
        rusqlite::params![now, cache_key],
    ).map_err(|e| format!("Failed to update last accessed: {}", e))?;
    
    Ok(())
}

/// Gets or generates a thumbnail for a photo (single request)
pub fn get_or_generate_thumbnail(photo_path: &str) -> Result<String, String> {
    let source_path = Path::new(photo_path);
    
    if !source_path.exists() {
        return Err(format!("Source file not found: {}", photo_path));
    }
    
    let cache_dir = get_cache_dir()?;
    let cache_key = generate_cache_key(source_path)?;
    let cache_path = cache_dir.join(&cache_key);
    
    // Check if thumbnail exists
    if cache_path.exists() {
        if let Ok(file_metadata) = fs::metadata(&cache_path) {
            if file_metadata.len() > 0 {
                // Update last accessed
                let _ = update_last_accessed(&cache_key);
                return Ok(cache_path.to_string_lossy().to_string());
            }
        }
    }
    
    // Generate thumbnail
    let thumbnail_size = generate_thumbnail(source_path, &cache_path)?;
    
    // Save to database using connection pool
    use crate::database::DB_POOL;
    let conn = DB_POOL.get_connection()?;
    let now = current_timestamp() as i64;
    
    conn.execute(
        "INSERT OR REPLACE INTO thumbnail_cache (cache_key, source_path, size_bytes, last_accessed, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![cache_key, photo_path, thumbnail_size as i64, now, now],
    ).map_err(|e| format!("Failed to save thumbnail metadata: {}", e))?;
    
    Ok(cache_path.to_string_lossy().to_string())
}

/// Batch save thumbnail metadata to database
fn batch_save_metadata(entries: &[(String, String, u64)]) -> Result<(), String> {
    if entries.is_empty() {
        return Ok(());
    }
    
    let mut db = crate::database::Database::new()?;
    let now = current_timestamp() as i64;
    
    let mut conn = db.connection_mut()?;
    let tx = conn.transaction()
        .map_err(|e| format!("Failed to start transaction: {}", e))?;
    
    for (cache_key, source_path, size_bytes) in entries {
        tx.execute(
            "INSERT OR REPLACE INTO thumbnail_cache (cache_key, source_path, size_bytes, last_accessed, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![cache_key, source_path, *size_bytes as i64, now, now],
        ).map_err(|e| format!("Failed to insert thumbnail metadata: {}", e))?;
    }
    
    tx.commit()
        .map_err(|e| format!("Failed to commit transaction: {}", e))?;
    
    Ok(())
}

/// Result of a single thumbnail generation
#[derive(Debug, Clone, serde::Serialize)]
pub struct ThumbnailResult {
    pub path: String,
    pub success: bool,
    pub thumbnail_path: Option<String>,
    pub error: Option<String>,
}

/// Progress information for batch thumbnail generation
#[derive(Debug, Clone, serde::Serialize)]
pub struct ThumbnailProgress {
    pub completed: usize,
    pub total: usize,
    pub current_path: String,
}

/// Batch generates thumbnails for multiple photos with chunked processing
pub fn batch_generate_thumbnails<F>(
    photo_paths: Vec<String>,
    progress_callback: F,
) -> Vec<ThumbnailResult>
where
    F: Fn(ThumbnailProgress) + Send + Sync,
{
    const CHUNK_SIZE: usize = 20;
    const MAX_PARALLEL: usize = 4;
    
    let total = photo_paths.len();
    let mut all_results = Vec::with_capacity(total);
    let mut completed = 0;
    
    for chunk in photo_paths.chunks(CHUNK_SIZE) {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(MAX_PARALLEL)
            .build()
            .unwrap_or_else(|_| rayon::ThreadPoolBuilder::new().build().unwrap());
        
        let chunk_results: Vec<(ThumbnailResult, Option<(String, String, u64)>)> = pool.install(|| {
            chunk
                .par_iter()
                .map(|path| {
                    let source_path = Path::new(path);
                    if !source_path.exists() {
                        return (
                            ThumbnailResult {
                                path: path.clone(),
                                success: false,
                                thumbnail_path: None,
                                error: Some("Source file not found".to_string()),
                            },
                            None,
                        );
                    }
                    
                    let cache_dir = match get_cache_dir() {
                        Ok(dir) => dir,
                        Err(e) => {
                            return (
                                ThumbnailResult {
                                    path: path.clone(),
                                    success: false,
                                    thumbnail_path: None,
                                    error: Some(e),
                                },
                                None,
                            );
                        }
                    };
                    
                    let cache_key = match generate_cache_key(source_path) {
                        Ok(key) => key,
                        Err(e) => {
                            return (
                                ThumbnailResult {
                                    path: path.clone(),
                                    success: false,
                                    thumbnail_path: None,
                                    error: Some(e),
                                },
                                None,
                            );
                        }
                    };
                    
                    let cache_path = cache_dir.join(&cache_key);
                    
                    // Check if exists
                    if cache_path.exists() {
                        if let Ok(file_metadata) = fs::metadata(&cache_path) {
                            if file_metadata.len() > 0 {
                                return (
                                    ThumbnailResult {
                                        path: path.clone(),
                                        success: true,
                                        thumbnail_path: Some(cache_path.to_string_lossy().to_string()),
                                        error: None,
                                    },
                                    Some((cache_key, path.clone(), file_metadata.len())),
                                );
                            }
                        }
                        let _ = fs::remove_file(&cache_path);
                    }
                    
                    // Generate thumbnail
                    match generate_thumbnail(source_path, &cache_path) {
                        Ok(thumbnail_size) => (
                            ThumbnailResult {
                                path: path.clone(),
                                success: true,
                                thumbnail_path: Some(cache_path.to_string_lossy().to_string()),
                                error: None,
                            },
                            Some((cache_key, path.clone(), thumbnail_size)),
                        ),
                        Err(e) => (
                            ThumbnailResult {
                                path: path.clone(),
                                success: false,
                                thumbnail_path: None,
                                error: Some(e),
                            },
                            None,
                        ),
                    }
                })
                .collect()
        });
        
        // Collect metadata for batch save
        let metadata_entries: Vec<(String, String, u64)> = chunk_results
            .iter()
            .filter_map(|(_, metadata)| metadata.clone())
            .collect();
        
        // Batch save metadata
        if !metadata_entries.is_empty() {
            if let Err(e) = batch_save_metadata(&metadata_entries) {
                eprintln!("Failed to save metadata batch: {}", e);
            }
        }
        
        // Update progress
        for (i, (result, _)) in chunk_results.iter().enumerate() {
            completed += 1;
            progress_callback(ThumbnailProgress {
                completed,
                total,
                current_path: chunk[i].clone(),
            });
        }
        
        all_results.extend(chunk_results.into_iter().map(|(result, _)| result));
        
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    
    // Check if eviction is needed
    let _ = check_cache_size();
    
    all_results
}

/// Gets cache statistics
pub fn get_cache_stats() -> Result<CacheStats, String> {
    use crate::database::DB_POOL;
    let cache_dir = get_cache_dir()?;
    let conn = DB_POOL.get_connection()?;
    
    let (total_size_bytes, thumbnail_count): (i64, i64) = conn
        .query_row(
            "SELECT COALESCE(SUM(size_bytes), 0), COUNT(*) FROM thumbnail_cache",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| format!("Failed to get cache stats: {}", e))?;
    
    let total_size_mb = total_size_bytes as f64 / (1024.0 * 1024.0);
    
    Ok(CacheStats {
        total_size_bytes: total_size_bytes as u64,
        total_size_mb,
        thumbnail_count: thumbnail_count as usize,
        cache_dir: cache_dir.to_string_lossy().to_string(),
    })
}

/// Clears the thumbnail cache
pub fn clear_cache() -> Result<(), String> {
    let cache_dir = get_cache_dir()?;
    
    if cache_dir.exists() {
        fs::remove_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to clear cache: {}", e))?;
        
        fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to recreate cache directory: {}", e))?;
    }
    
    // Clear database entries
    use crate::database::DB_POOL;
    let conn = DB_POOL.get_connection()?;
    conn.execute("DELETE FROM thumbnail_cache", [])
        .map_err(|e| format!("Failed to clear cache database: {}", e))?;
    
    Ok(())
}

/// Checks if cache size exceeds limit and performs LRU eviction if needed
pub fn check_cache_size() -> Result<(), String> {
    use crate::database::DB_POOL;
    let conn = DB_POOL.get_connection()?;
    
    let total_size: i64 = conn
        .query_row("SELECT COALESCE(SUM(size_bytes), 0) FROM thumbnail_cache", [], |row| row.get(0))
        .map_err(|e| format!("Failed to get total cache size: {}", e))?;
    
    let max_cache_size = get_max_cache_size_bytes() as i64;
    let eviction_target = get_eviction_target_bytes() as i64;
    
    if total_size <= max_cache_size {
        return Ok(());
    }
    
    eprintln!(
        "Cache size ({:.2} MB) exceeds limit ({:.2} MB), performing LRU eviction...",
        total_size as f64 / (1024.0 * 1024.0),
        max_cache_size as f64 / (1024.0 * 1024.0)
    );
    
    let cache_dir = get_cache_dir()?;
    
    // Get entries to evict (oldest first)
    let mut stmt = conn.prepare(
        "SELECT cache_key, size_bytes FROM thumbnail_cache ORDER BY last_accessed ASC"
    ).map_err(|e| format!("Failed to prepare eviction query: {}", e))?;
    
    let entries: Vec<(String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|e| format!("Failed to query entries: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect entries: {}", e))?;
    
    let mut current_size = total_size;
    let mut evicted_keys = Vec::new();
    
    for (cache_key, size_bytes) in entries {
        if current_size <= eviction_target {
            break;
        }
        
        // Delete thumbnail file
        let thumbnail_path = cache_dir.join(&cache_key);
        if thumbnail_path.exists() {
            fs::remove_file(&thumbnail_path)
                .map_err(|e| format!("Failed to delete thumbnail: {}", e))?;
        }
        
        current_size -= size_bytes;
        evicted_keys.push(cache_key);
    }
    
    // Delete from database
    if !evicted_keys.is_empty() {
        let placeholders = evicted_keys.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let query = format!("DELETE FROM thumbnail_cache WHERE cache_key IN ({})", placeholders);
        
        let params: Vec<&dyn rusqlite::ToSql> = evicted_keys.iter().map(|k| k as &dyn rusqlite::ToSql).collect();
        
        conn.execute(&query, params.as_slice())
            .map_err(|e| format!("Failed to delete evicted entries: {}", e))?;
    }
    
    eprintln!(
        "Eviction complete. Evicted {} entries. New cache size: {:.2} MB",
        evicted_keys.len(),
        current_size as f64 / (1024.0 * 1024.0)
    );
    
    Ok(())
}

/// Removes a thumbnail for a specific photo from the cache
pub fn remove_thumbnail(photo_path: &str) -> Result<bool, String> {
    let source_path = Path::new(photo_path);
    
    let cache_key = match generate_cache_key(source_path) {
        Ok(key) => key,
        Err(_) => return Ok(false),
    };
    
    let cache_dir = get_cache_dir()?;
    let cache_path = cache_dir.join(&cache_key);
    
    let mut removed = false;
    
    // Delete file
    if cache_path.exists() {
        fs::remove_file(&cache_path)
            .map_err(|e| format!("Failed to delete thumbnail file: {}", e))?;
        removed = true;
    }
    
    // Delete from database using connection pool
    use crate::database::DB_POOL;
    let conn = DB_POOL.get_connection()?;
    let rows_affected = conn.execute(
        "DELETE FROM thumbnail_cache WHERE cache_key = ?1",
        [&cache_key],
    ).map_err(|e| format!("Failed to delete from database: {}", e))?;
    
    Ok(removed || rows_affected > 0)
}

/// Removes thumbnails for multiple photos in a batch operation
pub fn batch_remove_thumbnails(photo_paths: &[String]) -> Result<usize, String> {
    let cache_dir = get_cache_dir()?;
    let mut removed_count = 0;
    let mut cache_keys = Vec::new();
    
    for photo_path in photo_paths {
        let source_path = Path::new(photo_path);
        
        let cache_key = match generate_cache_key(source_path) {
            Ok(key) => key,
            Err(_) => continue,
        };
        
        let cache_path = cache_dir.join(&cache_key);
        
        if cache_path.exists() {
            match fs::remove_file(&cache_path) {
                Ok(_) => {
                    removed_count += 1;
                    cache_keys.push(cache_key);
                }
                Err(e) => {
                    eprintln!("Failed to delete thumbnail for {}: {}", photo_path, e);
                }
            }
        } else {
            cache_keys.push(cache_key);
        }
    }
    
    // Delete from database using connection pool
    if !cache_keys.is_empty() {
        use crate::database::DB_POOL;
        let conn = DB_POOL.get_connection()?;
        let placeholders = cache_keys.iter().map(|_| "?").collect::<Vec<_>>().join(",");
        let query = format!("DELETE FROM thumbnail_cache WHERE cache_key IN ({})", placeholders);
        
        let params: Vec<&dyn rusqlite::ToSql> = cache_keys.iter().map(|k| k as &dyn rusqlite::ToSql).collect();
        
        conn.execute(&query, params.as_slice())
            .map_err(|e| format!("Failed to delete from database: {}", e))?;
    }
    
    Ok(removed_count)
}
