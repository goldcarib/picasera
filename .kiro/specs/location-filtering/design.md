# Design Document: Location-Based Photo Filtering

## Overview

This feature adds country-based filtering to Picasero by extracting location information from GPS coordinates in photo EXIF data. The implementation uses offline reverse geocoding to convert coordinates to country names, stores this data in the photo index, and provides a UI filter for browsing photos by country.

## Architecture

### High-Level Flow

```
Photo with GPS → Extract Coordinates → Reverse Geocode → Store Country → Filter UI
     ↓                    ↓                    ↓              ↓            ↓
  EXIF Data         (lat, lon)          Country Name      Photo Index   FilterBar
```

### Components

1. **Geocoder Module** (Rust): Offline reverse geocoding using embedded database
2. **Location Extractor** (Rust): Extracts and caches country from GPS coordinates
3. **Photo Model** (Rust/TypeScript): Extended with country field
4. **Location Filter UI** (React): Country dropdown in FilterBar
5. **Filter Logic** (TypeScript): Client-side country filtering

## Data Models

### Photo Struct (Extended)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub path: String,
    pub date_created: i64,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub exif: Option<ExifData>,
    pub is_raw: bool,
    pub raw_format: Option<String>,
    pub dominant_colors: Option<Vec<RgbColor>>,
    pub country: Option<String>,        // NEW: ISO country code (e.g., "US")
    pub country_name: Option<String>,   // NEW: Full country name (e.g., "United States")
}
```

### LocationCache

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationCache {
    pub entries: HashMap<String, CachedLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedLocation {
    pub country_code: String,
    pub country_name: String,
    pub cached_at: i64,
}
```

### TypeScript Interface

```typescript
export interface Photo {
  // ... existing fields
  country?: string;       // ISO country code
  country_name?: string;  // Full country name
}
```

## Components and Interfaces

### 1. Geocoder Module (`src-tauri/src/geocoder.rs`)

**Purpose**: Offline reverse geocoding using embedded country boundaries database

**Dependencies**: 
- `reverse_geocoder` crate (embedded database, no network required)
- `lazy_static` for singleton instance

**Interface**:
```rust
pub struct Geocoder {
    searcher: ReverseGeocoder,
}

impl Geocoder {
    pub fn new() -> Result<Self, String>;
    
    pub fn lookup_country(
        &self, 
        latitude: f64, 
        longitude: f64
    ) -> Result<(String, String), String>; // Returns (code, name)
}

// Singleton access
pub fn get_geocoder() -> Result<&'static Geocoder, String>;
```

### 2. Location Extractor (`src-tauri/src/location_extractor.rs`)

**Purpose**: Extract country from GPS coordinates with caching

**Interface**:
```rust
pub fn extract_country_from_gps(
    latitude: &str,
    longitude: &str
) -> Result<(String, String), String>;

pub fn load_location_cache() -> Result<LocationCache, String>;
pub fn save_location_cache(cache: &LocationCache) -> Result<(), String>;
```

### 3. Tauri Commands (`src-tauri/src/commands/location_commands.rs`)

```rust
#[tauri::command]
pub async fn reindex_locations(window: Window) -> Result<usize, String>;

#[tauri::command]
pub fn get_country_statistics(photos: Vec<Photo>) -> Result<Vec<(String, String, usize)>, String>;
```

### 4. Location Filter UI (`src/components/filters/LocationFilter.tsx`)

```typescript
interface LocationFilterProps {
  selectedCountry: string | null;
  onCountrySelect: (countryCode: string | null) => void;
  photos: Photo[];
}

export const LocationFilter: React.FC<LocationFilterProps>;
```

### 5. Updated Filter Hook (`src/hooks/useFilteredPhotos.ts`)

```typescript
// Add country filtering logic
const filtered = photos.filter(photo => {
  if (countryFilter && photo.country !== countryFilter) return false;
  // ... existing filters
  return true;
});
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: GPS Coordinate Validity

*For any* GPS coordinates with valid latitude (-90 to 90) and longitude (-180 to 180), the geocoder should return a valid country code or an error, never crash or hang.

**Validates: Requirements 1.4, 1.5**

### Property 2: Offline Operation

*For any* GPS coordinates, the reverse geocoding operation should complete without network access and return results within 10 milliseconds.

**Validates: Requirements 3.1, 3.2**

### Property 3: Cache Consistency

*For any* GPS coordinates that have been looked up before, subsequent lookups should return the same country without performing reverse geocoding again.

**Validates: Requirements 3.3**

### Property 4: Filter Combination

*For any* combination of active filters (country, date, color), the filtered photo set should contain only photos matching all active filter criteria.

**Validates: Requirements 5.1, 5.2, 5.3**

### Property 5: Country Count Accuracy

*For any* country in the dropdown, the displayed photo count should equal the number of photos with that country code in the library.

**Validates: Requirements 6.1, 6.3**

### Property 6: Data Persistence

*For any* photo with extracted country data, closing and reopening the application should preserve the country information without re-extraction.

**Validates: Requirements 7.2, 7.3**

### Property 7: Graceful Degradation

*For any* photo without GPS coordinates, the system should continue normal operation and exclude the photo from location-based filtering without errors.

**Validates: Requirements 1.3, 6.5**

## Error Handling

### GPS Parsing Errors
- Invalid coordinate format → Log warning, set country to None
- Missing GPS data → Set country to None, no error
- Coordinates out of range → Log error, set country to None

### Geocoding Errors
- Coordinates in ocean/uninhabited area → Return "Unknown" or None
- Geocoder initialization failure → Disable location features, log error
- Lookup timeout → Retry once, then cache failure

### Cache Errors
- Cache file corrupted → Rebuild cache from scratch
- Cache write failure → Continue without caching, log error
- Cache read failure → Start with empty cache

### UI Errors
- No countries available → Hide location filter
- Filter application failure → Show error toast, reset filter

## Testing Strategy

### Unit Tests (Rust)

1. **Geocoder Tests**
   - Test valid coordinates return correct countries
   - Test edge cases (poles, date line, borders)
   - Test invalid coordinates return errors
   - Test performance (<10ms per lookup)

2. **Location Extractor Tests**
   - Test GPS string parsing
   - Test cache hit/miss scenarios
   - Test concurrent access to cache
   - Test cache persistence

3. **Command Tests**
   - Test reindex with various photo sets
   - Test statistics calculation
   - Test error handling

### Integration Tests (TypeScript)

1. **Filter Tests**
   - Test country filter alone
   - Test country + date filters
   - Test country + color filters
   - Test all filters combined
   - Test filter clearing

2. **UI Tests**
   - Test dropdown population
   - Test country selection
   - Test photo count display
   - Test empty state handling

### Property-Based Tests

1. **GPS Coordinate Property Test**
   - Generate random valid coordinates
   - Verify geocoder returns valid country or error
   - Verify no crashes or hangs

2. **Cache Consistency Property Test**
   - Generate random coordinates
   - Lookup twice
   - Verify same result both times

3. **Filter Combination Property Test**
   - Generate random filter combinations
   - Verify filtered results match all criteria
   - Verify count matches filtered set size

## Performance Considerations

### Geocoding Performance
- **Target**: <10ms per lookup
- **Strategy**: Use embedded database (no network I/O)
- **Optimization**: Cache results in memory and on disk

### Re-indexing Performance
- **Target**: Process 1000 photos in <5 seconds
- **Strategy**: Parallel processing with rayon
- **Progress**: Emit events every 50 photos

### Memory Usage
- **Geocoder**: ~50MB for embedded database
- **Cache**: ~1KB per 100 unique locations
- **Impact**: Minimal for typical libraries

### Startup Impact
- **Geocoder initialization**: ~100ms (lazy loaded)
- **Cache loading**: ~10ms for 1000 entries
- **Index loading**: +5% for country fields

## Implementation Notes

### Reverse Geocoder Crate

Using `reverse_geocoder` crate:
- Embedded database (no network required)
- Fast lookups (<1ms typical)
- Accurate country boundaries
- No API keys or rate limits

```toml
[dependencies]
reverse_geocoder = "3.0"
lazy_static = "1.4"
```

### GPS Coordinate Parsing

EXIF GPS format: "41 deg 53' 24.00\" N" → 41.89

```rust
fn parse_gps_coordinate(coord_str: &str, reference: &str) -> Result<f64, String> {
    // Parse degrees, minutes, seconds
    // Apply N/S/E/W reference
    // Return decimal degrees
}
```

### Cache Strategy

- **Key**: Rounded coordinates (4 decimal places ≈ 11m precision)
- **Storage**: JSON file in app data directory
- **Expiry**: Never (country boundaries rarely change)
- **Size limit**: 10,000 entries (auto-prune oldest if exceeded)

### Privacy Considerations

- All processing is local (no data sent to servers)
- GPS coordinates never leave the user's machine
- Cache is stored locally
- User can clear location data from Settings

## Future Enhancements

1. **City/Region Filtering**: Extract city and state/province
2. **Map View**: Display photos on interactive map
3. **Hierarchical Filtering**: Country → State → City drill-down
4. **Location Editing**: Manual location assignment for photos without GPS
5. **Nearby Photos**: Find photos taken within X km of a location
6. **Location Clustering**: Group nearby photos automatically
