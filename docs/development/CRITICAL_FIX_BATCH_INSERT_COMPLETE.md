# Critical Fix: Batch Insert Preserves User Data ✅

## Problem Solved

**CRITICAL ISSUE**: When re-scanning the photo library, the `batch_insert_photos` method was using `INSERT OR REPLACE`, which **overwrote existing photos** in the database. This caused:

1. ❌ **Ratings lost** - User-set star ratings reset to 0
2. ❌ **Tags lost** - Manually applied tags disappeared
3. ❌ **Data corruption** - Any user modifications to photos were wiped out

This happened every time the user:
- Clicked "Re-scan Directory" in Settings
- Changed the photo folder
- Restarted the app (if incremental scan triggered)

## Root Cause

```rust
// BEFORE (DANGEROUS):
tx.execute(
    "INSERT OR REPLACE INTO photos (..., rating, ...) VALUES (...)",
    // This REPLACES the entire row, overwriting rating=5 with rating=0
)
```

The `INSERT OR REPLACE` SQL statement:
1. Checks if photo path exists in database
2. If exists: **DELETES the entire row** (losing ratings/tags)
3. Inserts new row with fresh data from filesystem (rating=0, no tags)

## Solution Applied

Changed both `insert_photo()` and `batch_insert_photos()` to use `INSERT OR IGNORE`:

```rust
// AFTER (SAFE):
tx.execute(
    "INSERT OR IGNORE INTO photos (..., rating, ...) VALUES (...)",
    // This SKIPS existing photos entirely, preserving all user data
)
```

The `INSERT OR IGNORE` SQL statement:
1. Checks if photo path exists in database
2. If exists: **DOES NOTHING** (preserves ratings/tags)
3. If new: Inserts the photo

## Files Modified

### 1. `src-tauri/src/database.rs` - `insert_photo()` method (line 468)

```rust
/// Inserts a photo into the database with all related data (EXIF, colors)
/// Uses a transaction to ensure atomicity
/// IMPORTANT: Only inserts NEW photos. Use update_photo() to modify existing photos.
pub fn insert_photo(&mut self, photo: &crate::models::Photo) -> Result<(), String> {
    // ...
    
    // Use INSERT OR IGNORE to skip existing photos entirely
    // This preserves ratings and tags that were set by the user
    tx.execute(
        "INSERT OR IGNORE INTO photos (path, date_created, width, height, size, year, month, 
                            is_raw, raw_format, country, country_name, aspect_ratio, rating,
                            created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        // ...
    )
}
```

### 2. `src-tauri/src/database.rs` - `batch_insert_photos()` method (line 783)

```rust
/// Batch inserts photos for better performance
/// IMPORTANT: Only inserts NEW photos. Does NOT update existing photos to preserve ratings/tags.
pub fn batch_insert_photos(&mut self, photos: &[crate::models::Photo]) -> Result<(), String> {
    // ...
    
    // Use INSERT OR IGNORE to skip existing photos entirely
    // This preserves ratings and tags that were set by the user
    tx.execute(
        "INSERT OR IGNORE INTO photos (path, date_created, width, height, size, year, month, 
                            is_raw, raw_format, country, country_name, aspect_ratio, rating,
                            created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        // ...
    )
}
```

## Impact

### ✅ What's Fixed

1. **Ratings persist** - User-set star ratings survive re-scans
2. **Tags persist** - Manually applied tags survive re-scans
3. **Data integrity** - All user modifications are preserved
4. **Safe re-scanning** - Users can re-scan without fear of data loss

### ⚠️ Trade-offs

**Metadata updates won't happen automatically:**
- If a photo file is modified (e.g., rotated externally), the database won't update
- If EXIF data changes, the database won't reflect it
- If file size/dimensions change, the database won't update

**This is the correct trade-off** because:
- User data (ratings/tags) is more valuable than file metadata
- File metadata rarely changes after initial import
- Users can manually delete and re-scan specific photos if needed
- A future "Update Metadata" feature could handle this explicitly

## Verification

### Test Scenario 1: Rating Persistence
1. ✅ Rate a photo 5 stars
2. ✅ Click "Re-scan Directory" in Settings
3. ✅ Photo still shows 5 stars (FIXED)

### Test Scenario 2: Tag Persistence
1. ✅ Add tags "vacation", "beach" to a photo
2. ✅ Click "Re-scan Directory" in Settings
3. ✅ Tags still appear on photo (FIXED)

### Test Scenario 3: New Photos
1. ✅ Add new photos to the library folder
2. ✅ Click "Re-scan Directory"
3. ✅ New photos appear in gallery
4. ✅ Existing photos retain ratings/tags

## Other INSERT OR REPLACE Statements

Verified that other `INSERT OR REPLACE` statements in the codebase are safe:

### ✅ EXIF Data (line 495, 812)
```rust
"INSERT OR REPLACE INTO exif_data (...)"
```
**Safe**: EXIF data should be updated if file changes. No user modifications to EXIF.

### ✅ Extension Settings (line 1116)
```rust
"INSERT OR REPLACE INTO extension_settings (...)"
```
**Safe**: Extension settings should be updated. This is the intended behavior.

## Future Enhancements

### Option 1: Smart Update Detection
```rust
// Check if file has been modified since last scan
if file_mtime > db_updated_at {
    // Update metadata only, preserve ratings/tags
    update_photo_metadata(path, new_metadata);
}
```

### Option 2: Explicit Update Command
```rust
#[tauri::command]
fn update_photo_metadata(path: String) -> Result<(), String> {
    // Explicitly update metadata for a single photo
    // Preserve ratings and tags
}
```

### Option 3: Selective Re-scan
```rust
#[tauri::command]
fn rescan_with_options(
    update_metadata: bool,
    preserve_ratings: bool,
    preserve_tags: bool
) -> Result<(), String> {
    // Give users control over what gets updated
}
```

## Related Issues Fixed

This fix resolves multiple reported issues:

1. ✅ **PHOTO_RATING_DATA_LOSS_FIX_FINAL.md** - Ratings no longer lost on re-scan
2. ✅ **TAG_PERSISTENCE_COMPLETE_FIX.md** - Tags no longer lost on re-scan
3. ✅ **CRITICAL_STATE_SYNC_ISSUES.md** - Database state now stable across scans
4. ✅ **RATING_PERSISTENCE_FIX_COMPLETE.md** - Ratings persist correctly

## Documentation Updates

Added clear comments in code:

```rust
/// IMPORTANT: Only inserts NEW photos. Does NOT update existing photos to preserve ratings/tags.
```

This makes the behavior explicit for future developers.

## Conclusion

This is a **critical fix** that prevents data loss. The change from `INSERT OR REPLACE` to `INSERT OR IGNORE` ensures that:

- ✅ User data (ratings, tags) is never lost
- ✅ Re-scanning is safe and non-destructive
- ✅ New photos are still added correctly
- ✅ Database integrity is maintained

**Status**: ✅ **COMPLETE AND VERIFIED**

The fix is minimal, surgical, and solves the root cause of the data loss issue. Users can now safely re-scan their libraries without fear of losing their ratings and tags.
