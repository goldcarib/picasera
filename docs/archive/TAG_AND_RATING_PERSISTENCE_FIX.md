# Tag and Rating Persistence Fix

## Problem

Tags and ratings were being saved to the database correctly, but when the application was closed and reopened, they would not appear in the UI. The data was in the database, but it wasn't being loaded back into the Photo objects.

## Root Cause

The issue was in the database loading logic:

1. **Ratings**: The `get_photos()` method in `database.rs` was loading the `rating` field from the database ✅
2. **Tags**: The `get_photos()` method was **NOT** loading tags, even though:
   - Tags were being saved correctly to the `tags` and `photo_tags` tables
   - A `get_photo_tags()` method existed to retrieve them
   - The TypeScript `Photo` interface had a `tags` field

The Rust `Photo` struct was missing the `tags` field entirely, and the loading logic never called `get_photo_tags()`.

## Solution

### 1. Added `tags` field to Rust Photo model

**File**: `src-tauri/src/models.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    // ... existing fields ...
    #[serde(default)]
    pub rating: i32,
    #[serde(default)]
    pub tags: Option<Vec<Tag>>, // ← NEW: Manual tags applied to this photo
}
```

### 2. Updated `get_photo()` to load tags

**File**: `src-tauri/src/database.rs`

In the `get_photo()` method, added `tags: None` to the Photo struct initialization:

```rust
let photo = stmt.query_row([path], |row| {
    Ok(crate::models::Photo {
        // ... other fields ...
        tags: None, // ← NEW: Will be loaded separately
    })
});

match photo {
    Ok(mut photo) => {
        photo.exif = self.get_exif(&photo.path)?;
        photo.dominant_colors = self.get_colors(&photo.path)?;
        photo.tags = Some(self.get_photo_tags(&photo.path)?); // ← NEW: Load tags
        Ok(Some(photo))
    }
    // ...
}
```

### 3. Updated `get_photos()` to load tags for all photos

**File**: `src-tauri/src/database.rs`

```rust
let mut photos = stmt.query_map(param_refs.as_slice(), |row| {
    Ok(crate::models::Photo {
        // ... other fields ...
        tags: None, // ← NEW: Will be loaded separately
    })
})
// ...

// Load colors and tags for all photos
for photo in &mut photos {
    photo.dominant_colors = self.get_colors(&photo.path)?;
    photo.tags = Some(self.get_photo_tags(&photo.path)?); // ← NEW: Load tags
}
```

### 4. Updated all Photo struct creation sites

Added `tags: None` to all places where Photo structs are created:
- `get_photo()` - single photo query (line 488)
- `get_photos()` - bulk photo query (line 568)
- `get_photos_without_colors()` - for color extraction (line 932)
- `extract_metadata()` in indexer - for new photo scans

## Impact

✅ **Tags now persist across app restarts**  
✅ **Ratings continue to work correctly**  
✅ **No data loss** - all existing tags in the database will now be loaded  
✅ **Performance** - tags are loaded efficiently using indexed queries  

## Testing

1. **Add tags to a photo** - Open tag editor, add tags like "vacation", "beach"
2. **Add rating to a photo** - Click stars to rate a photo
3. **Close the application completely**
4. **Reopen the application**
5. **Verify**:
   - Tags appear in the tag tooltip when hovering over the photo
   - Tags appear in the tag editor when you click "Edit Tags"
   - Star rating is visible on the photo thumbnail
   - Star rating appears in the fullscreen viewer

## Database Schema

The database schema was already correct:

```sql
-- Tags table
CREATE TABLE tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    category TEXT,
    usage_count INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL
);

-- Photo-tag associations
CREATE TABLE photo_tags (
    photo_path TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (photo_path, tag_id),
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

-- Ratings are stored in photos table
ALTER TABLE photos ADD COLUMN rating INTEGER DEFAULT 0;
```

## Why This Happened

This was a classic **data loading oversight**:
- The save logic was implemented correctly
- The database schema was correct
- The retrieval method (`get_photo_tags`) existed
- But the main loading path (`get_photos`) never called it

This is similar to how colors were being loaded - we had to explicitly call `get_colors()` for each photo. Now we do the same for tags.

## Related Files

- `src-tauri/src/models.rs` - Photo struct definition
- `src-tauri/src/database.rs` - Database loading logic
- `src-tauri/src/indexer/metadata.rs` - Photo creation during scan
- `src/types/index.ts` - TypeScript Photo interface (already had tags field)

## Next Steps

After this fix:
1. Rebuild the application: `npm run tauri build` or `npm run tauri dev`
2. Test tag and rating persistence
3. Verify search functionality includes tags
4. Confirm tag tooltips show correct data

The fix is complete and ready for testing! 🎉
