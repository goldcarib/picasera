use crate::geocoder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Cache entry for a GPS location lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedLocation {
    pub country_code: String,
    pub country_name: String,
    pub cached_at: i64,
}

/// Location cache for storing GPS-to-country mappings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationCache {
    pub entries: HashMap<String, CachedLocation>,
}

impl LocationCache {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
    
    /// Get cache key from coordinates (rounded to 4 decimal places ≈ 11m precision)
    fn cache_key(latitude: f64, longitude: f64) -> String {
        format!("{:.4},{:.4}", latitude, longitude)
    }
    
    /// Get cached location for coordinates
    pub fn get(&self, latitude: f64, longitude: f64) -> Option<&CachedLocation> {
        let key = Self::cache_key(latitude, longitude);
        self.entries.get(&key)
    }
    
    /// Store location in cache
    pub fn insert(&mut self, latitude: f64, longitude: f64, country_code: String, country_name: String) {
        let key = Self::cache_key(latitude, longitude);
        let cached_at = chrono::Utc::now().timestamp();
        
        self.entries.insert(key, CachedLocation {
            country_code,
            country_name,
            cached_at,
        });
    }
    
    /// Prune cache if it exceeds size limit
    pub fn prune_if_needed(&mut self, max_entries: usize) {
        if self.entries.len() > max_entries {
            // Collect keys to remove
            let mut entries: Vec<_> = self.entries.iter()
                .map(|(k, v)| (k.clone(), v.cached_at))
                .collect();
            entries.sort_by_key(|(_, cached_at)| *cached_at);
            
            let to_remove = self.entries.len() - max_entries;
            let keys_to_remove: Vec<String> = entries.iter()
                .take(to_remove)
                .map(|(k, _)| k.clone())
                .collect();
            
            // Remove old entries
            for key in keys_to_remove {
                self.entries.remove(&key);
            }
            
            eprintln!("Pruned location cache: removed {} old entries", to_remove);
        }
    }
}

/// Parse GPS coordinate from EXIF string format
/// 
/// EXIF GPS format examples:
/// - "41 deg 53' 24.00\" N"
/// - "74 deg 0' 36.00\" W"
/// 
/// Returns decimal degrees
pub fn parse_gps_coordinate(coord_str: &str, reference: &str) -> Result<f64, String> {
    // Remove extra whitespace
    let coord_str = coord_str.trim();
    let reference = reference.trim().to_uppercase();
    
    // Try to parse as decimal degrees first (some EXIF data is already in this format)
    if let Ok(decimal) = coord_str.parse::<f64>() {
        // Apply reference (N/E are positive, S/W are negative)
        let sign = if reference == "S" || reference == "W" { -1.0 } else { 1.0 };
        return Ok(decimal * sign);
    }
    
    // Parse DMS (Degrees, Minutes, Seconds) format
    // Example: "41 deg 53' 24.00\" N"
    let parts: Vec<&str> = coord_str.split(|c: char| !c.is_numeric() && c != '.')
        .filter(|s| !s.is_empty())
        .collect();
    
    if parts.len() < 1 {
        return Err(format!("Invalid GPS coordinate format: {}", coord_str));
    }
    
    // Parse degrees (required)
    let degrees: f64 = parts[0].parse()
        .map_err(|_| format!("Invalid degrees: {}", parts[0]))?;
    
    // Parse minutes (optional)
    let minutes: f64 = if parts.len() > 1 {
        parts[1].parse().unwrap_or(0.0)
    } else {
        0.0
    };
    
    // Parse seconds (optional)
    let seconds: f64 = if parts.len() > 2 {
        parts[2].parse().unwrap_or(0.0)
    } else {
        0.0
    };
    
    // Convert to decimal degrees
    let mut decimal = degrees + (minutes / 60.0) + (seconds / 3600.0);
    
    // Apply reference (N/E are positive, S/W are negative)
    if reference == "S" || reference == "W" {
        decimal = -decimal;
    }
    
    Ok(decimal)
}

/// Extract country from GPS coordinates with caching
/// 
/// # Arguments
/// * `latitude_str` - Latitude string from EXIF
/// * `longitude_str` - Longitude string from EXIF
/// * `lat_ref` - Latitude reference (N/S)
/// * `lon_ref` - Longitude reference (E/W)
/// * `cache` - Mutable reference to location cache
/// 
/// # Returns
/// * `Ok((country_code, country_name))` - ISO code and full name
/// * `Err(msg)` - Error message
pub fn extract_country_from_gps(
    latitude_str: &str,
    longitude_str: &str,
    lat_ref: &str,
    lon_ref: &str,
    cache: &mut LocationCache,
) -> Result<(String, String), String> {
    // Parse coordinates
    let latitude = parse_gps_coordinate(latitude_str, lat_ref)?;
    let longitude = parse_gps_coordinate(longitude_str, lon_ref)?;
    
    // Check cache first
    if let Some(cached) = cache.get(latitude, longitude) {
        return Ok((cached.country_code.clone(), cached.country_name.clone()));
    }
    
    // Lookup country using geocoder
    let (country_code, country_name) = geocoder::lookup_country(latitude, longitude)?;
    
    // Store in cache
    cache.insert(latitude, longitude, country_code.clone(), country_name.clone());
    
    Ok((country_code, country_name))
}

/// Get path to location cache file
fn get_cache_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let cache_dir = app_data_dir.join("picasera");
    
    // Create directory if it doesn't exist
    if !cache_dir.exists() {
        fs::create_dir_all(&cache_dir)
            .map_err(|e| format!("Failed to create cache directory: {}", e))?;
    }
    
    Ok(cache_dir.join("location_cache.json"))
}

/// Load location cache from disk
pub fn load_location_cache() -> Result<LocationCache, String> {
    let cache_path = get_cache_path()?;
    
    if !cache_path.exists() {
        return Ok(LocationCache::new());
    }
    
    let contents = fs::read_to_string(&cache_path)
        .map_err(|e| format!("Failed to read location cache: {}", e))?;
    
    let cache: LocationCache = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse location cache: {}", e))?;
    
    eprintln!("Loaded location cache with {} entries", cache.entries.len());
    
    Ok(cache)
}

/// Save location cache to disk
pub fn save_location_cache(cache: &LocationCache) -> Result<(), String> {
    let cache_path = get_cache_path()?;
    
    let json = serde_json::to_string_pretty(cache)
        .map_err(|e| format!("Failed to serialize location cache: {}", e))?;
    
    fs::write(&cache_path, json)
        .map_err(|e| format!("Failed to write location cache: {}", e))?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_gps_dms_format() {
        // Test DMS format with North
        let result = parse_gps_coordinate("41 deg 53' 24.00\" N", "N");
        assert!(result.is_ok());
        let lat = result.unwrap();
        assert!((lat - 41.89).abs() < 0.01);
        
        // Test DMS format with West
        let result = parse_gps_coordinate("74 deg 0' 36.00\" W", "W");
        assert!(result.is_ok());
        let lon = result.unwrap();
        assert!((lon + 74.01).abs() < 0.01);
    }
    
    #[test]
    fn test_parse_gps_decimal_format() {
        // Test decimal format
        let result = parse_gps_coordinate("40.7128", "N");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 40.7128);
        
        // Test decimal with South reference
        let result = parse_gps_coordinate("33.8688", "S");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), -33.8688);
    }
    
    #[test]
    fn test_cache_operations() {
        let mut cache = LocationCache::new();
        
        // Insert entry
        cache.insert(40.7128, -74.0060, "US".to_string(), "United States".to_string());
        
        // Retrieve entry
        let result = cache.get(40.7128, -74.0060);
        assert!(result.is_some());
        let cached = result.unwrap();
        assert_eq!(cached.country_code, "US");
        
        // Test cache key rounding (should match)
        let result = cache.get(40.71281, -74.00601);
        assert!(result.is_some());
    }
    
    #[test]
    fn test_cache_pruning() {
        let mut cache = LocationCache::new();
        
        // Add 15 entries
        for i in 0..15 {
            cache.insert(
                i as f64, 
                i as f64, 
                "US".to_string(), 
                "United States".to_string()
            );
        }
        
        assert_eq!(cache.entries.len(), 15);
        
        // Prune to 10
        cache.prune_if_needed(10);
        assert_eq!(cache.entries.len(), 10);
    }
    
    #[test]
    fn test_extract_country_with_cache() {
        let mut cache = LocationCache::new();
        
        // First call should hit geocoder
        let result = extract_country_from_gps(
            "40.7128",
            "-74.0060",
            "N",
            "W",
            &mut cache
        );
        assert!(result.is_ok());
        let (code1, name1) = result.unwrap();
        assert!(!code1.is_empty(), "Country code should not be empty");
        assert!(!name1.is_empty(), "Country name should not be empty");
        
        // Second call should hit cache (should return same result)
        let result = extract_country_from_gps(
            "40.7128",
            "-74.0060",
            "N",
            "W",
            &mut cache
        );
        assert!(result.is_ok());
        let (code2, name2) = result.unwrap();
        assert_eq!(code1, code2, "Cached result should match first result");
        assert_eq!(name1, name2, "Cached name should match first name");
        
        // Cache should have one entry
        assert_eq!(cache.entries.len(), 1);
    }
    
    #[test]
    fn test_cache_persistence() {
        let mut cache = LocationCache::new();
        cache.insert(40.7128, -74.0060, "US".to_string(), "United States".to_string());
        
        // Save cache
        let save_result = save_location_cache(&cache);
        assert!(save_result.is_ok());
        
        // Load cache
        let load_result = load_location_cache();
        assert!(load_result.is_ok());
        let loaded_cache = load_result.unwrap();
        
        // Verify entry exists
        let entry = loaded_cache.get(40.7128, -74.0060);
        assert!(entry.is_some());
        assert_eq!(entry.unwrap().country_code, "US");
    }
}
