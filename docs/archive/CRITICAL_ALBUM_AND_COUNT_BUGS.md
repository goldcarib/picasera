# Critical Bugs: Album Deletion & Photo Count

## Bug #1: Albums Being Deleted on Import ❌ CRITICAL

### Problem
Every time you import a new folder, **ALL existing albums are deleted** from the database!

### Root Cause
In `src-tauri/src/repository.rs`, line 93-94:

```rust
pub fn save_albums(albums: &[crate::models::Album]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Clear existing albums first to avoid duplicates
    db.clear_albums()?;  // ❌ DELETES ALL ALBUMS!
    
    // Insert each album
    for album in albums {
        db.insert_album(album)?;
    }
    
    Ok(())
}
```

This function is called by `save_albums_with_hierarchy()`, which is called after scanning a directory with albums. It **deletes all albums** before inserting the new ones!

### The Fix
We need to use `INSERT OR IGNORE` or `INSERT OR REPLACE` for albums, similar to what we did for photos. But albums are more complex because they have photo associations.

**Better approach**: Only insert NEW albums, and update existing ones:

```rust
pub fn save_albums(albums: &[crate::models::Album]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Load existing albums
    let existing_albums = db.get_albums()?;
    let existing_ids: std::collections::HashSet<String> = 
        existing_albums.iter().map(|a| a.id.clone()).collect();
    
    // Insert or update each album
    for album in albums {
        if existing_ids.contains(&album.id) {
            // Album exists - update it
            db.update_album(album)?;
        } else {
            // New album - insert it
            db.insert_album(album)?;
        }
    }
    
    Ok(())
}
```

But we also need to add an `update_album()` method to the database.

**Even better approach**: Use `INSERT OR REPLACE` at the database level, but this requires careful handling of the photo associations.

---

## Bug #2: Photo Count Incorrect After Import ❌

### Problem
After importing a new folder, the search bar shows the count of photos from the last import (387) instead of the total count in the database (1500+).

### Root Cause
In `src/components/GalleryView.tsx`, line 1050-1051:

```typescript
const displayCount = filteredPhotos.length;
const totalCount = photos.length;  // ❌ This is the in-memory array, not the database count!
```

The `photos` array in the store is being **replaced** during import, not **appended to**. When you scan a new directory, it replaces the entire array with just the new photos.

### The Flow
1. User clicks "Import" → `handleChangeFolder()` is called
2. `scanDirectoryWithAlbums(selected)` scans the new folder
3. `setPhotos(result.photos)` **replaces** the entire photos array with just the new photos
4. The search bar shows `photos.length` which is now only the new photos (387)

### The Fix
We need to **load all photos from the database** after importing, not just use the scan result:

```typescript
// After scanning
const result = await scanDirectoryWithAlbums(selected);

// Load ALL photos from database (not just the scanned ones)
const { invoke } = await import('@tauri-apps/api/core');
const allPhotos = await invoke<Photo[]>('load_index_command');
setPhotos(allPhotos);  // This will include both old and new photos
```

---

## Impact

### Bug #1 (Album Deletion)
- **Severity**: CRITICAL
- **Data Loss**: YES - User-created albums are permanently deleted
- **User Impact**: Users lose all their album organization every time they import a new folder
- **Workaround**: None - albums are gone

### Bug #2 (Photo Count)
- **Severity**: HIGH
- **Data Loss**: NO - Photos are still in the database
- **User Impact**: Confusing UI, users think photos are missing
- **Workaround**: Restart the app to reload all photos

---

## Testing After Fix

### Test Bug #1 Fix:
1. Create a manual album with some photos
2. Import a new folder
3. Check that the manual album still exists ✅
4. Check that folder-based albums were created ✅

### Test Bug #2 Fix:
1. Have 1000+ photos in database
2. Import a new folder with 100 photos
3. Check that search bar shows "Search 1100 photos..." ✅
4. Apply a filter
5. Check that it shows "Search X of 1100 photos..." ✅
