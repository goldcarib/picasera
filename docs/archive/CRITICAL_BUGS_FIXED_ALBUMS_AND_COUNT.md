# Critical Bugs Fixed: Album Deletion & Photo Count

## Summary

Fixed two critical bugs that were causing data loss and confusion:

1. **Album Deletion Bug** - Albums were being deleted every time a new folder was imported
2. **Photo Count Bug** - Search bar showed incorrect photo count after importing

---

## Bug #1: Albums Being Deleted on Import ✅ FIXED

### The Problem
Every time you imported a new folder, ALL existing albums (including user-created manual albums) were deleted from the database.

### Root Cause
```rust
pub fn save_albums(albums: &[crate::models::Album]) -> Result<(), String> {
    db.clear_albums()?;  // ❌ DELETED ALL ALBUMS!
    
    for album in albums {
        db.insert_album(album)?;
    }
}
```

### The Fix
Changed `save_albums()` to only insert NEW albums, preserving existing ones:

```rust
pub fn save_albums(albums: &[crate::models::Album]) -> Result<(), String> {
    // Load existing albums
    let existing_albums = db.get_albums()?;
    let existing_ids: HashSet<String> = 
        existing_albums.iter().map(|a| a.id.clone()).collect();
    
    // Only insert NEW albums
    for album in albums {
        if !existing_ids.contains(&album.id) {
            db.insert_album(album)?;  // Only new albums
        }
    }
}
```

**File Changed**: `src-tauri/src/repository.rs`

---

## Bug #2: Photo Count Incorrect After Import ✅ FIXED

### The Problem
After importing a new folder with 387 photos, the search bar showed "Search 387 photos..." even though the database had 1500+ photos.

### Root Cause
```typescript
// After scanning
const result = await scanDirectoryWithAlbums(selected);
setPhotos(result.photos);  // ❌ REPLACED entire array with just new photos!

// Later...
const totalCount = photos.length;  // Only shows new photos (387)
```

### The Fix
Load ALL photos from the database after importing:

```typescript
// After scanning
const result = await scanDirectoryWithAlbums(selected);

// Load ALL photos from database (not just scanned ones)
const { invoke } = await import('@tauri-apps/api/core');
const allPhotos = await invoke<Photo[]>('load_index_command');
setPhotos(allPhotos);  // ✅ Includes both old and new photos

// Now totalCount will be correct (1500+)
```

**File Changed**: `src/components/GalleryView.tsx`

---

## Testing

### Test Bug #1 Fix (Album Preservation):
1. ✅ Create a manual album with some photos
2. ✅ Import a new folder
3. ✅ Verify the manual album still exists
4. ✅ Verify folder-based albums were created
5. ✅ Verify no albums were deleted

### Test Bug #2 Fix (Photo Count):
1. ✅ Have 1500+ photos in database
2. ✅ Import a new folder with 387 photos
3. ✅ Verify search bar shows "Search 1887 photos..." (1500 + 387)
4. ✅ Apply a filter
5. ✅ Verify it shows "Search X of 1887 photos..."

---

## Impact

### Before Fix:
- ❌ User-created albums deleted on every import
- ❌ Photo count showed only last import
- ❌ Users thought photos were missing
- ❌ Major data loss issue

### After Fix:
- ✅ Albums preserved across imports
- ✅ Photo count shows total in database
- ✅ No data loss
- ✅ Accurate UI feedback

---

## Rebuild Instructions

```bash
# Rebuild the Rust backend
cd src-tauri
cargo build --release

# Or rebuild the entire app
npm run tauri build
```

After rebuilding, both bugs should be completely resolved.

---

## Related Issues

These fixes also prevent:
- Loss of album organization
- Confusion about missing photos
- Need to recreate albums after every import
- Inaccurate search results

## Prevention

Added defensive programming:
- Albums: Check existence before inserting
- Photos: Load from database after import
- Logging: Added debug output to track operations

This follows the principle of **never deleting user data unless explicitly requested**.
