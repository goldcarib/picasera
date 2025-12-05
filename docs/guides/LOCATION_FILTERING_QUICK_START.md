# Location Filtering - Quick Start Guide

## For Users

### Extracting Location Data (One-Time Setup)

1. **Open Settings**
   - Click the gear icon (⚙️) in the top-right corner

2. **Find Location Filtering Section**
   - Scroll to "Location Filtering" section
   - You'll see how many photos have/need location data

3. **Extract Location Data**
   - Click "Extract Location Data" button
   - Confirm the operation
   - Wait for processing to complete (progress bar shows status)
   - You'll see a success message when done

### Using Location Filter

1. **Open Gallery**
   - Your main photo grid view

2. **Click Location Filter**
   - Look for the map pin icon (📍) in the filter bar
   - It's next to the color filter

3. **Select a Country**
   - Search for a country by name
   - Or scroll through the list
   - Each country shows photo count
   - Click to filter

4. **Combine with Other Filters**
   - Works with year/month filters
   - Works with color filter
   - Works with search
   - Works with albums

5. **Clear Filter**
   - Click the X button in the filter bar
   - Or click "Clear location filter" in the dropdown

---

## For Developers

### Backend Architecture

```
GPS Coordinates (EXIF)
    ↓
location_extractor.rs (parse GPS string)
    ↓
geocoder.rs (reverse geocode to country)
    ↓
LocationCache (cache results)
    ↓
Photo.country + Photo.country_name
```

### Key Files

**Backend:**
- `src-tauri/src/geocoder.rs` - Offline reverse geocoding
- `src-tauri/src/location_extractor.rs` - GPS parsing + caching
- `src-tauri/src/commands/location_commands.rs` - Tauri commands

**Frontend:**
- `src/components/filters/LocationFilter.tsx` - Filter UI
- `src/components/Settings.tsx` - LocationIndexingSection
- `src/stores/appStore.ts` - countryFilter state
- `src/hooks/useFilteredPhotos.ts` - Filtering logic

### Tauri Commands

```typescript
// Re-index all photos to extract location data
await invoke<LocationStatistics>('reindex_locations');

// Get country statistics
await invoke<LocationStatistics>('get_country_statistics');
```

### Progress Events

```typescript
// Listen for location re-indexing progress
await listen<LocationReindexProgress>(
  'location-reindex-progress',
  (event) => {
    const { processed, total, updated, errors } = event.payload;
    // Update UI
  }
);
```

### Data Model

```typescript
interface Photo {
  // ... existing fields
  country?: string;        // ISO 3166-1 alpha-2 code (e.g., "US")
  country_name?: string;   // Full name (e.g., "United States")
}

interface LocationStatistics {
  total_photos: number;
  photos_with_location: number;
  photos_without_location: number;
  countries: CountryInfo[];
}

interface CountryInfo {
  code: string;
  name: string;
  photo_count: number;
}
```

### Filter Chain

```typescript
const filtered = useFilteredPhotos(
  photos,
  yearFilter,      // Date filter
  monthFilter,     // Date filter
  colorFilter,     // Color filter
  colorThreshold,  // Color threshold
  countryFilter    // Location filter (NEW)
);
```

---

## Technical Details

### Offline Reverse Geocoding

- Uses `reverse_geocoder` Rust crate
- Embedded country boundaries database
- No network requests required
- Fast lookups (<10ms per coordinate)

### GPS Coordinate Parsing

```rust
// EXIF format: "41 deg 53' 24.00\" N"
// Converts to: 41.89 decimal degrees
```

### Caching Strategy

- Cache key: Rounded coordinates (4 decimal places)
- Storage: JSON file in app data directory
- Never expires (country boundaries rarely change)
- Auto-prune at 10,000 entries

### Performance

- **Geocoding**: <10ms per lookup
- **Re-indexing 10,000 photos**: ~2-5 minutes
- **Filtering**: Instant (client-side)
- **Storage**: ~20 bytes per photo

---

## Troubleshooting

### "No countries available"
- Photos don't have GPS data in EXIF
- Run location extraction in Settings
- Only photos with GPS coordinates will have location data

### "0 photos updated"
- All photos already have location data
- Or no photos have GPS coordinates
- Check EXIF data with "Show Info" in photo viewer

### Slow extraction
- Normal for large libraries (10,000+ photos)
- Processing happens in background
- Can continue using app during extraction

### Wrong country detected
- GPS coordinates may be inaccurate
- Reverse geocoding uses country boundaries
- Photos near borders may be misclassified

---

## Future Enhancements

- City/region filtering
- Map view with photo locations
- Manual location assignment
- Location-based smart albums
- "Nearby photos" feature

---

## Related Features

- **Color Filtering** - Filter by dominant colors
- **Date Filtering** - Filter by year/month
- **Search** - Search by filename, EXIF, date
- **Albums** - Organize photos into collections

All filters work together seamlessly!
