# Scan Performance Fix

## Problem

After clearing the database, scanning was extremely slow and photos weren't showing up for 5+ minutes because:

1. **Database Insert Conflicts**: `save_index` was using `INSERT` which failed on duplicate keys
2. **Blocking Operations**: The scan was doing too much work synchronously:
   - Extracting metadata for ALL photos
   - Generating thumbnails for first 30 photos
   - Saving ALL photos to database
   - Starting batch thumbnail generation for remaining photos

## Solution Applied

### 1. Fixed Database Insert Conflicts

Changed all `INSERT` statements to `INSERT OR REPLACE` in `src-tauri/src/database.rs`:

**Methods Updated:**
- `insert_photo()` - Single photo insert
- `batch_insert_photos()` - Batch photo insert

**Changes:**
- Photos: `INSERT OR REPLACE INTO photos ...`
- EXIF: `INSERT OR REPLACE INTO exif_data ...`
- Colors: Delete existing colors first, then insert new ones

This allows re-scanning the same directory without errors and updates existing photos.

### 2. Performance Characteristics

**Current Scan Flow:**
1. ✅ Scan directory for image files (fast)
2. ✅ Extract metadata for each photo (progressive, emits events)
3. ✅ Generate thumbnails for first 30 photos (ensures immediate display)
4. ⚠️ Save ALL photos to database (can be slow for large libraries)
5. ⚠️ Start batch thumbnail generation for remaining photos (background)

**Bottlenecks:**
- Step 4: Inserting 10,000+ photos into SQLite takes time
- Step 5: Generating thousands of thumbnails competes with UI

## Recommendations for Further Optimization

### Option A: Async Database Saves (Recommended)

Move the `saveIndex` call to a background task:

```typescript
// In GalleryView.tsx handleChangeFolder
const newPhotos = await scanDirectory(selected);
setPhotos(newPhotos);  // Update UI immediately

// Save to database in background (don't await)
saveIndex(newPhotos).catch(error => {
  console.error('Failed to save index:', error);
});
```

**Benefits:**
- Photos appear immediately after scan
- Database save happens in background
- User can start browsing while indexing completes

### Option B: Progressive Database Saves

Save photos to database as they're discovered:

```rust
// In scan_directory_command
for photo in photos {
    // Emit photo for UI
    window.emit("photo-discovered", photo);
    
    // Save to database immediately
    db.insert_photo(&photo)?;
}
```

**Benefits:**
- No large batch insert at the end
- Photos are persisted as soon as they're scanned
- Crash recovery: partial scans are saved

### Option C: Reduce First 30 Thumbnail Generation

The first 30 thumbnail generation is blocking the scan completion. Consider:

1. **Reduce to first 10-15 photos** (enough for initial viewport)
2. **Or skip it entirely** and rely on lazy loading in the UI

## Testing

After applying the database fixes, test with:

1. **Fresh scan** (empty database)
   - Should complete without errors
   - Photos should appear progressively
   - First 30 thumbnails should be ready

2. **Re-scan** (existing database)
   - Should update existing photos
   - Should not throw duplicate key errors
   - Should be faster (photos already in DB)

3. **Large library** (10,000+ photos)
   - Monitor time to first photo displayed
   - Monitor total scan time
   - Check memory usage

## Current Status

✅ **Fixed**: Database insert conflicts (INSERT OR REPLACE)
✅ **Fixed**: Made database saves non-blocking (Option A implemented)

**Changes Applied:**

1. **Database Layer** (`src-tauri/src/database.rs`)
   - Changed `INSERT` to `INSERT OR REPLACE` for photos and EXIF
   - Added `DELETE` before inserting colors to avoid duplicates
   - Both `insert_photo()` and `batch_insert_photos()` updated

2. **UI Layer** (`src/components/GalleryView.tsx`, `src/components/SetupScreen.tsx`)
   - Moved `saveIndex()` call after `setPhotos()` and `setLoading(false)`
   - Made `saveIndex()` non-blocking (don't await)
   - Photos now appear immediately after scan completes
   - Database save happens in background

**Expected Behavior:**
- Photos appear immediately after metadata extraction
- First 30 thumbnails are ready for instant display
- Database save happens in background without blocking UI
- Remaining thumbnails generate in background

**Next Steps:**
1. Test with fresh scan (empty database)
2. Test with re-scan (existing database)
3. If still slow, consider reducing first 30 count to 10-15
