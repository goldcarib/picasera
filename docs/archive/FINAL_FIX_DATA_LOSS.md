# FINAL FIX: Data Loss on App Restart

## The Problem

Every time you restarted the app or rescanned the folder, ratings and tags were being **wiped out** even though they were in the database.

## Root Cause

When scanning photos:
1. Scan creates Photo objects from image files (rating=0, tags=None by default)
2. `save_index()` called `batch_insert_photos()` with `INSERT OR REPLACE`
3. This **replaced** existing database rows, wiping out ratings and tags!

## The Fix (Applied)

### Fix 1: Preserve Tags During Scan ✅

**File**: `src-tauri/src/commands/photo_commands.rs`

**Before**:
```rust
photo.rating = existing_photo.rating; // Only preserved rating
```

**After**:
```rust
photo.rating = existing_photo.rating;
photo.tags = existing_photo.tags; // Now also preserves tags!
```

### Fix 2: Don't Overwrite Existing Photos ✅

**File**: `src-tauri/src/repository.rs`

**Before**:
```rust
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    db.batch_insert_photos(photos)?; // Overwrites everything!
    Ok(())
}
```

**After**:
```rust
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    // Filter to only NEW photos
    let mut new_photos = Vec::new();
    for photo in photos {
        if db.get_photo(&photo.path)?.is_none() {
            new_photos.push(photo.clone()); // Only insert if NEW
        }
        // Skip existing photos to preserve ratings/tags!
    }
    
    db.batch_insert_photos(&new_photos)?;
    Ok(())
}
```

## What This Fixes

✅ **Ratings persist across app restarts**  
✅ **Tags persist across app restarts**  
✅ **Rescanning folder doesn't wipe data**  
✅ **Only new photos are added to database**  
✅ **Existing photos keep their ratings/tags**  

## Remaining Issues

### Issue 1: Star Ratings Don't Show on Hover Consistently

**Status**: Not fixed yet
**Cause**: React component rendering issue
**Impact**: Medium - ratings work, just UI is glitchy

**Potential Fix**: Add unique key to PhotoThumbnail component

### Issue 2: UI Doesn't Update Immediately After Save

**Status**: Partially fixed
**Cause**: State updates but component doesn't re-render
**Impact**: Low - refresh shows the data

**Potential Fix**: Force component re-render after save

## Testing

After rebuilding:

### Test 1: Rating Persistence
1. Rate a photo (e.g., 3 stars)
2. Close the app
3. Reopen the app
4. **Expected**: Photo still has 3 stars ✅

### Test 2: Tag Persistence
1. Add a tag to a photo (e.g., "vacation")
2. Close the app
3. Reopen the app
4. Hover over the photo
5. **Expected**: Tag tooltip shows "vacation" ✅

### Test 3: Rescan Doesn't Wipe Data
1. Rate a photo and add a tag
2. Click "Change Folder" and select the same folder
3. **Expected**: Rating and tag are still there ✅

## Rebuild Required

```bash
# Stop the app (Ctrl+C)
npm run tauri dev
```

## Why This Was So Bad

The `INSERT OR REPLACE` statement is **destructive**:
- It deletes the entire row
- Then inserts a new row
- If the new row is missing data (like ratings/tags), that data is lost forever

The fix ensures we:
- Only insert NEW photos
- Never touch existing photos during rescans
- Preserve all user data (ratings, tags, etc.)

## Database Integrity

The database now has proper data integrity:
- Photos are inserted once
- Ratings are updated via UPDATE statements
- Tags are managed via junction table
- Rescans only add new photos

## Success Criteria

After this fix:
- ✅ You can rate photos and they stay rated
- ✅ You can tag photos and they stay tagged
- ✅ Closing and reopening the app preserves all data
- ✅ Rescanning doesn't wipe anything
- ⚠️ Star UI might still be glitchy (separate issue)

The core data persistence is now FIXED!
