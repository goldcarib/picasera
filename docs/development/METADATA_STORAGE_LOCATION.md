# Metadata Storage Location

## ✅ Confirmed: All Metadata is Stored in SQLite Database

### Primary Storage: SQLite Database

**Location**: `%LOCALAPPDATA%\picasero\picasera.db` (Windows)
- On Windows: `C:\Users\[YourUsername]\AppData\Local\picasero\picasera.db`
- On macOS: `~/Library/Application Support/picasero/picasera.db`
- On Linux: `~/.local/share/picasero/picasera.db`

### What's Stored in the Database

The SQLite database contains **ALL** photo metadata in the following tables:

#### 1. **photos** table (Main metadata)
- `path` - Full file path (PRIMARY KEY)
- `date_created` - Photo creation timestamp
- `width`, `height` - Image dimensions
- `size` - File size in bytes
- `year`, `month` - Extracted date components
- `is_raw` - Whether it's a RAW format
- `raw_format` - RAW format name (CR2, NEF, etc.)
- `country`, `country_name` - Location from GPS
- `aspect_ratio` - Width/height ratio
- `created_at`, `updated_at` - Database timestamps

#### 2. **exif_data** table (Camera metadata)
- `photo_path` - Links to photos table
- `camera_make`, `camera_model` - Camera info
- `iso`, `aperture`, `shutter_speed` - Exposure settings
- `focal_length` - Lens focal length
- `gps_latitude`, `gps_longitude` - GPS coordinates
- `gps_latitude_ref`, `gps_longitude_ref` - GPS references

#### 3. **photo_colors** table (Dominant colors)
- `photo_path` - Links to photos table
- `r`, `g`, `b` - RGB color values (0-255)
- `position` - Color position (0-4, top 5 colors)

#### 4. **albums** table (Virtual albums)
- `id` - Album UUID
- `name` - Album name
- `created_at`, `updated_at` - Timestamps

#### 5. **album_photos** table (Album membership)
- `album_id` - Links to albums
- `photo_path` - Links to photos
- `added_at` - When photo was added to album

#### 6. **face_detections** table (Face detection results)
- Face bounding boxes
- Face embeddings
- Person associations

#### 7. **object_detections** table (Object detection results)
- Detected objects (YOLO)
- Bounding boxes
- Confidence scores

#### 8. **people** table (Face tags)
- Person names
- Face associations

### Legacy/Fallback: JSON Files

**Location**: `%LOCALAPPDATA%\picasero\photo_index.json`

**Purpose**: 
- ⚠️ **Only used as fallback** if SQLite database is empty
- Used for backward compatibility with older versions
- **NOT the primary storage** anymore

**When it's used**:
```rust
pub fn load_index() -> Result<Vec<Photo>, String> {
    let db = Database::new()?;
    
    // Check if database has data
    if !db.is_empty()? {
        // Load from SQLite ✅ PRIMARY
        return db.get_photos(&filters);
    }
    
    // Fallback to JSON if database is empty ⚠️ FALLBACK ONLY
    load_index_json()
}
```

### How Data Flows

#### On Scan:
1. **Extract metadata** from photo files (EXIF, dimensions, etc.)
2. **Emit events** to UI for progressive display
3. **Return photos** to UI immediately
4. **Save to SQLite** in background via `save_index()`
   - Calls `db.batch_insert_photos()`
   - Uses `INSERT OR REPLACE` to handle duplicates
   - Saves to `picasera.db`

#### On Load:
1. **Check SQLite** database first
2. If database has data → **Load from SQLite** ✅
3. If database is empty → Load from JSON (fallback)

### Thumbnail Cache Metadata

**Separate from photo metadata!**

**Location**: `%LOCALAPPDATA%\picasero\thumbnails\metadata.json`

**Purpose**: Tracks thumbnail cache entries
- Cache keys
- File sizes
- Last accessed times
- Used for cache eviction (LRU)

**Not related to photo metadata** - this is just for managing the thumbnail cache.

## Summary

✅ **All photo metadata is stored in SQLite database** (`picasera.db`)
✅ **Includes**: Photos, EXIF, colors, albums, faces, objects
✅ **JSON file** (`photo_index.json`) is only a fallback for backward compatibility
✅ **Thumbnail cache** has its own separate metadata file

The database uses `INSERT OR REPLACE` so re-scanning the same directory updates existing photos without errors.
