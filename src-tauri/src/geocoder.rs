use lazy_static::lazy_static;
use reverse_geocoder::ReverseGeocoder as RGGeocoder;
use std::sync::Mutex;

/// Wrapper around reverse_geocoder for country lookup from GPS coordinates
pub struct Geocoder {
    searcher: RGGeocoder,
}

impl Geocoder {
    /// Create a new Geocoder instance with embedded database
    pub fn new() -> Result<Self, String> {
        // Create geocoder with embedded database (v4 API)
        let searcher = RGGeocoder::new();
        
        Ok(Self { searcher })
    }
    
    /// Look up country from GPS coordinates
    /// Returns (country_code, country_name) or error
    /// 
    /// # Arguments
    /// * `latitude` - Latitude in decimal degrees (-90 to 90)
    /// * `longitude` - Longitude in decimal degrees (-180 to 180)
    /// 
    /// # Returns
    /// * `Ok((code, name))` - ISO country code and full country name
    /// * `Err(msg)` - Error message if lookup fails
    pub fn lookup_country(&self, latitude: f64, longitude: f64) -> Result<(String, String), String> {
        // Validate coordinates
        if latitude < -90.0 || latitude > 90.0 {
            return Err(format!("Invalid latitude: {} (must be -90 to 90)", latitude));
        }
        if longitude < -180.0 || longitude > 180.0 {
            return Err(format!("Invalid longitude: {} (must be -180 to 180)", longitude));
        }
        
        // Perform reverse geocoding (v4 API returns SearchResult directly)
        let search_result = self.searcher.search((latitude, longitude));
        
        // Extract country information
        let country_code = search_result.record.cc.to_string();
        let country_name = search_result.record.name.to_string();
        
        Ok((country_code, country_name))
    }
}

// Singleton instance for efficient reuse
lazy_static! {
    static ref GEOCODER_INSTANCE: Mutex<Option<Geocoder>> = Mutex::new(None);
}

/// Get or initialize the singleton Geocoder instance
pub fn get_geocoder() -> Result<&'static Mutex<Option<Geocoder>>, String> {
    // Initialize on first access
    let mut instance = GEOCODER_INSTANCE.lock()
        .map_err(|e| format!("Failed to lock geocoder: {}", e))?;
    
    if instance.is_none() {
        eprintln!("Initializing geocoder with embedded database...");
        let geocoder = Geocoder::new()?;
        *instance = Some(geocoder);
        eprintln!("✓ Geocoder initialized successfully");
    }
    
    drop(instance); // Release lock
    Ok(&GEOCODER_INSTANCE)
}

/// Convenience function to lookup country using singleton instance
pub fn lookup_country(latitude: f64, longitude: f64) -> Result<(String, String), String> {
    let geocoder_mutex = get_geocoder()?;
    let geocoder_guard = geocoder_mutex.lock()
        .map_err(|e| format!("Failed to lock geocoder: {}", e))?;
    
    let geocoder = geocoder_guard.as_ref()
        .ok_or_else(|| "Geocoder not initialized".to_string())?;
    
    geocoder.lookup_country(latitude, longitude)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_geocoder_initialization() {
        let geocoder = Geocoder::new();
        assert!(geocoder.is_ok(), "Geocoder should initialize successfully");
    }
    
    #[test]
    fn test_lookup_known_locations() {
        let geocoder = Geocoder::new().unwrap();
        
        // Test New York City
        let result = geocoder.lookup_country(40.7128, -74.0060);
        assert!(result.is_ok());
        let (code, name) = result.unwrap();
        assert_eq!(code, "US");
        assert!(!name.is_empty(), "Country name should not be empty");
        
        // Test Paris, France
        let result = geocoder.lookup_country(48.8566, 2.3522);
        assert!(result.is_ok());
        let (code, _) = result.unwrap();
        assert_eq!(code, "FR");
        
        // Test Tokyo, Japan
        let result = geocoder.lookup_country(35.6762, 139.6503);
        assert!(result.is_ok());
        let (code, _) = result.unwrap();
        assert_eq!(code, "JP");
    }
    
    #[test]
    fn test_invalid_coordinates() {
        let geocoder = Geocoder::new().unwrap();
        
        // Invalid latitude (too high)
        let result = geocoder.lookup_country(91.0, 0.0);
        assert!(result.is_err());
        
        // Invalid latitude (too low)
        let result = geocoder.lookup_country(-91.0, 0.0);
        assert!(result.is_err());
        
        // Invalid longitude (too high)
        let result = geocoder.lookup_country(0.0, 181.0);
        assert!(result.is_err());
        
        // Invalid longitude (too low)
        let result = geocoder.lookup_country(0.0, -181.0);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_edge_cases() {
        let geocoder = Geocoder::new().unwrap();
        
        // North Pole
        let result = geocoder.lookup_country(90.0, 0.0);
        assert!(result.is_ok()); // Should return nearest country
        
        // South Pole
        let result = geocoder.lookup_country(-90.0, 0.0);
        assert!(result.is_ok());
        
        // Prime Meridian
        let result = geocoder.lookup_country(51.4778, 0.0); // Greenwich, UK
        assert!(result.is_ok());
        let (code, _) = result.unwrap();
        assert_eq!(code, "GB");
        
        // International Date Line
        let result = geocoder.lookup_country(0.0, 180.0);
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_singleton_access() {
        // First access should initialize
        let result1 = lookup_country(40.7128, -74.0060);
        assert!(result1.is_ok());
        
        // Second access should reuse instance
        let result2 = lookup_country(48.8566, 2.3522);
        assert!(result2.is_ok());
    }
    
    #[test]
    fn test_performance() {
        use std::time::Instant;
        
        let geocoder = Geocoder::new().unwrap();
        let coordinates = vec![
            (40.7128, -74.0060),  // New York
            (48.8566, 2.3522),    // Paris
            (35.6762, 139.6503),  // Tokyo
            (51.5074, -0.1278),   // London
            (-33.8688, 151.2093), // Sydney
        ];
        
        let start = Instant::now();
        for (lat, lon) in coordinates {
            let _ = geocoder.lookup_country(lat, lon);
        }
        let duration = start.elapsed();
        
        // Should complete 5 lookups in under 50ms (10ms each)
        assert!(duration.as_millis() < 50, 
                "Geocoding too slow: {:?} for 5 lookups", duration);
    }
}
