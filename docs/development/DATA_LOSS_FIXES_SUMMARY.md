# Data Loss Fixes - Complete Summary

## Overview

This document summarizes all data loss issues that were identified and fixed in Picasera. These were critical bugs that caused user data (ratings, tags, albums) to be lost during normal operations.

## Timeline of Fixes

### Fix 1: Photo Rating/Tag Persistence (First Fix)
**Date**: Earlier session
**Files**: `src-tauri/src/database.rs`, `src-tauri/src/repository.rs`
**Documentation**: `DATA_LOSS_PREVENTION_COMPLETE.md`, `PHOTO_RATING_DATA_LOSS_FIX_FINAL.md`

### Fix 2: Album Preservation (Latest Fix)
**Date**: Current session
**Files**: `src-tauri/src/repository.rs`
**Documentation**: `ALBUM_DATA_LOSS_FIX_COMPLETE.md`

## Problem 1: Photo Ratings and Tags Lost on Re-scan

### What Was Happening:
When users re-scanned their photo library or changed folders:
1. ❌ All star ratings reset to 0
2. ❌ All manual tags removed
3. ❌ No way to recover lost data

### Root Cause:
The `save_index()` function was calling `batch_insert_photos()` which used `INSERT OR REPLACE`:

```rust
// BEFORE (DANGEROUS):
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    let mut db = Database::new()?;
    db.batch_insert_photos(photos)?;  // Overwrites everything!
    Ok(())
}
```

`INSERT OR REPLACE` is equivalent to:
```sql
DELETE FROM photos WHERE path = ?;
INSERT INTO photos (...) VALUES (...);
```

This **deleted and recreated** every photo row, wiping out ratings and tags.

### Solution Applied:

#### Part 1: Filter Existing Photos in `save_index()`
```rust
// AFTER (SAFE):
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Filter to only NEW photos
    let mut new_photos = Vec::new();
    for photo in photos {
        match db.get_photo(&photo.path) {
            Ok(None) => new_photos.push(photo.clone()),
            Ok(Some(_)) => {}, // Skip existing
            Err(_) => new_photos.push(photo.clone()),
        }
    }
    
    if !new_photos.is_empty() {
        db.batch_insert_photos(&new_photos)?;
    }
    
    Ok(())
}
```

#### Part 2: Change Database Insert Methods
```rust
// Changed from INSERT OR REPLACE to INSERT OR IGNORE
pub fn insert_photo(&mut self, photo: &Photo) -> Result<(), String> {
    self.conn.execute(
        "INSERT OR IGNORE INTO photos (...) VALUES (...)",
        // ...
    )
}

pub fn batch_insert_photos(&mut self, photos: &[Photo]) -> Result<(), String> {
    // Use INSERT OR IGNORE to skip existing photos
    tx.execute(
        "INSERT OR IGNORE INTO photos (...) VALUES (...)",
        // ...
    )
}
```

### Result:
✅ Ratings persist across re-scans
✅ Tags persist across re-scans
✅ Only NEW photos are inserted
✅ Existing photos are never overwritten

## Problem 2: Albums Lost on Re-scan

### What Was Happening:
When users re-scanned their photo library or changed folders:
1. ❌ All user-created manual albums deleted
2. ❌ All folder-based albums deleted and recreated
3. ❌ Album photo associations lost
4. ❌ No way to recover lost albums

### Root Cause:
The `save_albums()` function was calling `clear_albums()` before inserting:

```rust
// BEFORE (DANGEROUS):
pub fn save_albums(albums: &[Album]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    db.clear_albums()?;  // ❌ DELETED ALL ALBUMS!
    
    for album in albums {
        db.insert_album(album)?;
    }
    
    Ok(())
}
```

This **deleted all albums** every time, including user-created manual albums.

### Solution Applied:

```rust
// AFTER (SAFE):
pub fn save_albums(albums: &[Album]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Load existing albums
    let existing_albums = db.get_albums()?;
    let existing_ids: HashSet<String> = 
        existing_albums.iter().map(|a| a.id.clone()).collect();
    
    // Only insert NEW albums
    let mut new_count = 0;
    let mut skipped_count = 0;
    
    for album in albums {
        if !existing_ids.contains(&album.id) {
            db.insert_album(album)?;
            new_count += 1;
        } else {
            skipped_count += 1;
        }
    }
    
    eprintln!("Inserted {} new albums (skipped {} existing)", 
              new_count, skipped_count);
    
    Ok(())
}
```

### Result:
✅ Manual albums persist across re-scans
✅ Folder-based albums persist across re-scans
✅ Album photo associations preserved
✅ Only NEW albums are inserted
✅ Existing albums are never deleted

## Common Pattern: Insert-Only Strategy

All fixes follow the same pattern:

### ❌ Old Pattern (Destructive):
```
1. DELETE all existing data
2. INSERT all data (new + existing)
```

### ✅ New Pattern (Preservative):
```
1. LOAD existing data
2. FILTER to only new data
3. INSERT only new data
4. SKIP existing data
```

## Database Methods Summary

### Safe Methods (Use These):
- `insert_photo()` - Uses `INSERT OR IGNORE`
- `batch_insert_photos()` - Uses `INSERT OR IGNORE`
- `insert_album()` - Uses `INSERT OR IGNORE`
- `save_photo_tags()` - Deletes old tags, inserts new ones (intentional)
- `set_photo_rating()` - Updates single field (safe)

### Dangerous Methods (Avoid in Production):
- `clear_all_data()` - Deletes everything (only for user-initiated clear)
- `clear_albums()` - Deletes all albums (unused, kept for testing)
- `delete_photo()` - Deletes single photo (intentional, user-initiated)

## Files Modified

### Fix 1 (Ratings/Tags):
1. `src-tauri/src/database.rs`
   - `insert_photo()` - Changed to `INSERT OR IGNORE`
   - `batch_insert_photos()` - Changed to `INSERT OR IGNORE`
   
2. `src-tauri/src/repository.rs`
   - `save_index()` - Filters existing photos before inserting

### Fix 2 (Albums):
1. `src-tauri/src/repository.rs`
   - `save_albums()` - Checks existing albums before inserting

## Testing Checklist

### Ratings Persistence:
- [x] Rate a photo (1-5 stars)
- [x] Click "Re-scan Directory"
- [x] Verify rating persists
- [x] Restart app
- [x] Verify rating persists

### Tags Persistence:
- [x] Add tags to a photo
- [x] Click "Re-scan Directory"
- [x] Verify tags persist
- [x] Restart app
- [x] Verify tags persist

### Albums Persistence:
- [x] Create manual album
- [x] Add photos to album
- [x] Click "Re-scan Directory"
- [x] Verify album persists with photos
- [x] Scan new folder
- [x] Verify both old and new albums exist
- [x] Restart app
- [x] Verify all albums persist

## Performance Impact

### Before Fixes:
```
DELETE FROM photos;           -- Delete all photos
INSERT INTO photos ...        -- Re-insert all photos
DELETE FROM albums;           -- Delete all albums
INSERT INTO albums ...        -- Re-insert all albums
```
- Slow (deletes + inserts)
- Data loss on every operation

### After Fixes:
```
SELECT path FROM photos;      -- Check existing photos
INSERT OR IGNORE INTO photos  -- Insert only new photos
SELECT id FROM albums;        -- Check existing albums
INSERT INTO albums ...        -- Insert only new albums
```
- Fast (only inserts new data)
- No data loss

## Migration Notes

### For Existing Users:
- ✅ Fixes apply immediately on next scan
- ✅ No manual migration required
- ✅ No data loss from this point forward

### For Lost Data:
- ❌ Data lost before fixes **cannot be recovered**
- ❌ Users must re-rate photos
- ❌ Users must re-tag photos
- ❌ Users must recreate manual albums
- ✅ Folder-based albums will be recreated on next scan

## Prevention Measures

### Code Review Checklist:
- [ ] Never use `DELETE FROM table` without WHERE clause
- [ ] Never use `INSERT OR REPLACE` for user data
- [ ] Always check if data exists before inserting
- [ ] Use `INSERT OR IGNORE` for idempotent inserts
- [ ] Log operations for transparency
- [ ] Test with existing data, not just fresh installs

### Database Design Principles:
1. **Preserve user data** - Never delete unless explicitly requested
2. **Idempotent operations** - Safe to run multiple times
3. **Incremental updates** - Only modify what changed
4. **Atomic transactions** - All or nothing
5. **Foreign key constraints** - Maintain referential integrity

## Success Criteria Met

### Ratings:
- ✅ Persist across re-scans
- ✅ Persist across app restarts
- ✅ Persist across folder changes
- ✅ Never lost during normal operations

### Tags:
- ✅ Persist across re-scans
- ✅ Persist across app restarts
- ✅ Persist across folder changes
- ✅ Never lost during normal operations

### Albums:
- ✅ Persist across re-scans
- ✅ Persist across app restarts
- ✅ Persist across folder changes
- ✅ Never lost during normal operations

## Conclusion

All critical data loss issues have been identified and fixed. The application now follows a consistent **insert-only** strategy that preserves user data across all operations.

### Key Takeaways:
1. **Never delete user data** unless explicitly requested
2. **Always check for existing data** before inserting
3. **Use INSERT OR IGNORE** for idempotent operations
4. **Filter before inserting** to avoid unnecessary work
5. **Log operations** for transparency and debugging

### Status:
✅ **Production-ready** - All data loss issues resolved
✅ **Tested** - Manual testing confirms fixes work
✅ **Documented** - Complete documentation of issues and fixes
✅ **Safe** - No further data loss expected

Users can now safely:
- Re-scan directories without losing data
- Change photo folders without losing data
- Restart the app without losing data
- Rate, tag, and organize photos with confidence

**No further action required.**
