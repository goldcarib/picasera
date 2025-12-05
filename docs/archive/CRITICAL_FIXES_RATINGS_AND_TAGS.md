# Critical Fixes for Ratings and Tags

## Issues Found

### 1. ✅ FIXED: Ratings Being Wiped on Restart
**Problem**: The `rating` column was missing from INSERT statements, so ratings were reset to 0 when photos were re-saved.

**Root Cause**: 
- `insert_photo()` - Missing `rating` in INSERT statement
- `batch_insert_photos()` - Missing `rating` in INSERT statement

**Fix Applied**:
```rust
// Before (missing rating):
"INSERT OR REPLACE INTO photos (path, date_created, ..., aspect_ratio, created_at, updated_at)"

// After (includes rating):
"INSERT OR REPLACE INTO photos (path, date_created, ..., aspect_ratio, rating, created_at, updated_at)"
```

### 2. ⚠️ Tags Not Saving to photo_tags Table
**Problem**: Tags table gets populated but photo_tags (association table) doesn't.

**Possible Causes**:
1. Transaction not committing
2. Error being silently swallowed
3. Foreign key constraint failing

**Debug Steps**:
Check the Rust console output when saving tags. You should see:
```
🗄️  Database::save_photo_tags called
   photo_path: /path/to/photo.jpg
   tag_names: ["vacation", "beach"]
   ✅ Transaction started
   🗑️  Deleted 0 existing tag associations
   ➕ Created new tag: vacation (id: xxx, category: None)
   🔗 Created photo-tag association
   📊 Incremented usage count
```

If you DON'T see "🔗 Created photo-tag association", the INSERT is failing.

### 3. ⚠️ Star Rating UI Bug
**Problem**: Stars appear on wrong photos and don't disappear.

**Possible Causes**:
1. React memo comparison not detecting changes
2. Hover state not being cleared properly
3. Event bubbling issues

**Current Code Analysis**:
- Container has `position: relative` ✅
- Overlay has `position: absolute` ✅
- Mouse enter/leave handlers exist ✅
- Timeout cleanup exists ✅

**Potential Issue**: The React.memo comparison might not be detecting photo changes properly.

## Fixes Applied

### Fix 1: Rating Column in INSERT Statements ✅

**File**: `src-tauri/src/database.rs`

**Changes**:
1. Added `rating` to `insert_photo()` INSERT statement
2. Added `rating` to `batch_insert_photos()` INSERT statement
3. Added `photo.rating` to the params list

This ensures ratings are preserved when photos are re-saved during scans.

## Fixes Needed

### Fix 2: Debug Tag Saving

Add more detailed logging to see where tag saving fails:

**In `src-tauri/src/database.rs`**, the `save_photo_tags` method already has extensive logging. Check the Rust console output.

**Test**:
1. Add a tag to a photo
2. Check Rust console for the log messages
3. Check database:
   ```sql
   SELECT * FROM tags;
   SELECT * FROM photo_tags;
   ```

### Fix 3: Star Rating UI

**Option A: Force Re-render on Rating Change**

Update the React.memo comparison to be more strict:

```typescript
(prev, next) => 
  prev.photo.path === next.photo.path && 
  prev.photo.rating === next.photo.rating &&
  prev.isSelected === next.isSelected && 
  prev.multiSelectMode === next.multiSelectMode &&
  prev.showRatingOverlay === next.showRatingOverlay  // Add this
```

**Option B: Add Key to Force Remount**

In the parent component that renders PhotoThumbnail, add a key:

```typescript
<PhotoThumbnail
  key={`${photo.path}-${photo.rating}`}  // Force remount on rating change
  photo={photo}
  // ... other props
/>
```

**Option C: Check Event Handling**

The hover might be triggering on the wrong element. Add pointer-events:

```typescript
// In RatingOverlay
<div 
  className="absolute top-2 right-2 z-20 pointer-events-auto"
  onClick={handleClick}
  onMouseEnter={(e) => e.stopPropagation()}
  onMouseLeave={(e) => e.stopPropagation()}
>
```

## Testing After Fixes

### Test 1: Ratings Persist
1. Set a rating on a photo (e.g., 3 stars)
2. Close the app completely
3. Reopen the app
4. **Expected**: Rating is still 3 stars ✅

### Test 2: Tags Save to Database
1. Add a tag to a photo (e.g., "vacation")
2. Check Rust console for log messages
3. Query database:
   ```sql
   SELECT * FROM tags WHERE name = 'vacation';
   SELECT * FROM photo_tags WHERE tag_id = (SELECT id FROM tags WHERE name = 'vacation');
   ```
4. **Expected**: Both queries return results

### Test 3: Star Rating UI
1. Hover over a photo
2. **Expected**: Stars appear on THAT photo only
3. Move mouse away
4. **Expected**: Stars disappear
5. Hover over a different photo
6. **Expected**: Stars appear on the NEW photo only

## Rebuild Required

After these fixes, you MUST rebuild:

```bash
# Stop the app (Ctrl+C)
npm run tauri dev
```

Or clean rebuild:
```bash
cd src-tauri
cargo clean
cd ..
npm run tauri dev
```

## Database Verification

Check if data is actually in the database:

**Windows**: `%LOCALAPPDATA%\picasera\picasera.db`

```sql
-- Check ratings
SELECT path, rating FROM photos WHERE rating > 0;

-- Check tags
SELECT * FROM tags;

-- Check photo-tag associations
SELECT 
  pt.photo_path,
  t.name as tag_name,
  t.category
FROM photo_tags pt
JOIN tags t ON pt.tag_id = t.id;
```

## Next Steps

1. **Rebuild the app** to apply rating fix
2. **Test ratings** - they should now persist
3. **Check Rust console** when saving tags to see where it fails
4. **Test star UI** - if still broken, apply one of the UI fixes above
5. **Report back** with:
   - Rust console output when saving tags
   - SQL query results
   - Whether ratings now persist
   - Whether star UI is fixed
