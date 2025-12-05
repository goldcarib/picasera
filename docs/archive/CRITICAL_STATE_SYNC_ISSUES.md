# Critical State Synchronization Issues - Complete Analysis

## Summary of Problems

1. ✅ **Data writes to database correctly** - Tags and ratings are being saved
2. ❌ **Data doesn't show in UI** - React state is out of sync with database
3. ❌ **Photos disappear after rating** - Rescanning wipes out ratings/tags
4. ❌ **Star ratings don't show on hover** - React component rendering issue

## Root Causes

### Issue 1: React State Not Updated After Save

**Problem**: When you save a rating or tag, the database is updated but the Photo object in React state still has old values.

**Why**: The save operations update the database but don't reload the photo data into state.

**Current Flow**:
```
1. User rates photo → Database updated ✅
2. updatePhotoRating() called → State updated ✅
3. Component re-renders → Shows new rating ✅
4. User closes app → State lost ❌
5. User reopens app → Photos loaded from DB
6. BUT: Scan overwrites ratings! ❌
```

### Issue 2: Scan Overwrites Ratings and Tags

**CRITICAL PROBLEM**: When photos are scanned (on app startup or folder change), the scan creates NEW Photo objects with default values (rating=0, tags=None), then saves them with `INSERT OR REPLACE`, which **deletes the existing ratings and tags**!

**The Deadly Flow**:
```rust
// scan_directory_command creates photos with defaults:
Photo {
    path: "photo.jpg",
    rating: 0,  // ← DEFAULT, not from database!
    tags: None, // ← DEFAULT, not from database!
    // ... other fields from file
}

// Then saves them:
batch_insert_photos() // Uses INSERT OR REPLACE
// This REPLACES the existing row, wiping out ratings/tags!
```

**Why This Happens**:
1. Scan extracts metadata from image files
2. Image files don't contain ratings/tags (those are in the database)
3. New Photo objects have default values
4. `INSERT OR REPLACE` replaces the entire row
5. Ratings and tags are lost!

### Issue 3: Star Ratings Don't Show on Hover

**Problem**: The hover overlay appears inconsistently or on wrong photos.

**Possible Causes**:
1. React.memo comparison not detecting changes
2. Hover state getting stuck between components
3. Photo objects being recreated (breaking reference equality)

## The Fix Strategy

### Fix 1: Preserve Ratings/Tags During Scan ✅ (Partially Done)

The scan command already tries to do this:

```rust
// Load existing ratings from database for these photos
for photo in &mut all_photos {
    if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
        photo.rating = existing_photo.rating;
        // BUT: tags are not preserved!
    }
}
```

**Need to add**:
```rust
photo.tags = existing_photo.tags;
```

### Fix 2: Don't Use INSERT OR REPLACE for Rescans

**Current**: `INSERT OR REPLACE` deletes and recreates rows
**Better**: Use `INSERT ... ON CONFLICT DO UPDATE` to only update changed fields

**Or Even Better**: Don't re-save photos that already exist in the database during a rescan!

```rust
// Only insert NEW photos, don't touch existing ones
for photo in photos {
    if !db.photo_exists(&photo.path)? {
        db.insert_photo(&photo)?;
    }
}
```

### Fix 3: Reload Photos After Save

After saving ratings/tags, reload the photo from the database to ensure state is in sync:

```typescript
// After saving rating
await setPhotoRating(photo.path, rating);

// Reload the photo from database
const updatedPhoto = await getPhoto(photo.path);
updatePhotoInStore(updatedPhoto);
```

### Fix 4: Fix Star Rating Hover

Add a unique key to force proper re-rendering:

```typescript
<PhotoThumbnail
  key={`${photo.path}-${photo.rating}-${photo.tags?.length || 0}`}
  photo={photo}
  // ...
/>
```

## Immediate Actions Required

### Action 1: Fix Scan to Preserve Tags

**File**: `src-tauri/src/commands/photo_commands.rs`

In `scan_directory_command`, after loading ratings, also load tags:

```rust
for photo in &mut all_photos {
    if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
        photo.rating = existing_photo.rating;
        photo.tags = existing_photo.tags; // ← ADD THIS
    }
}
```

### Action 2: Don't Rescan Existing Photos

**File**: `src-tauri/src/repository.rs`

Change `save_index` to only insert new photos:

```rust
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    for photo in photos {
        // Check if photo already exists
        if db.get_photo(&photo.path)?.is_none() {
            // Only insert if it's a new photo
            db.insert_photo(photo)?;
        }
        // Don't update existing photos during scan!
    }
    
    Ok(())
}
```

### Action 3: Add Proper State Reload

**File**: `src/hooks/useTauri.ts`

After saving, reload the photo:

```typescript
setPhotoRating: async (photoPath: string, rating: number): Promise<void> => {
  await invoke('set_photo_rating', { photoPath, rating });
  
  // Reload the photo to ensure state is in sync
  const updatedPhoto = await invoke<Photo>('get_photo_command', { photoPath });
  if (updatedPhoto) {
    useAppStore.getState().updatePhoto(updatedPhoto);
  }
}
```

## Testing After Fixes

1. **Rate a photo** → Should show immediately
2. **Close app** → 
3. **Reopen app** → Rating should still be there ✅
4. **Add a tag** → Should show immediately
5. **Close app** →
6. **Reopen app** → Tag should still be there ✅
7. **Hover over photos** → Stars should appear consistently ✅

## Why This Is So Broken

The fundamental issue is that the app has TWO sources of truth:
1. **Image files** (width, height, EXIF, etc.)
2. **Database** (ratings, tags, albums, etc.)

When scanning, the app reads from image files and creates Photo objects, but it **forgets** to merge in the database data before saving. This causes data loss.

**The scan should**:
1. Read image file metadata
2. Check if photo exists in database
3. If yes: MERGE file metadata with database data
4. If no: Insert new photo
5. Never use `INSERT OR REPLACE` for existing photos!

## Priority

🔴 **CRITICAL**: Fix scan to preserve ratings/tags (Action 1 & 2)
🟡 **HIGH**: Add state reload after save (Action 3)
🟢 **MEDIUM**: Fix star hover UI (Action 4)

Without fixing the scan, every app restart will wipe your data!
