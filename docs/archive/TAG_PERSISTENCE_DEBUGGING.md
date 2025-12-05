# Tag Persistence Debugging Guide

## Issue
Tags are being saved but don't appear after reopening the app.

## Code Changes Made ✅
1. Added `tags: Option<Vec<Tag>>` to Rust Photo struct
2. Updated `get_photos()` to load tags for each photo
3. Updated `get_photo()` to load tags for single photo
4. Removed duplicate tag commands from photo_commands.rs

## Debugging Steps

### 1. Verify the App Was Rebuilt
The Rust changes need to be compiled. Check:
```bash
cargo build --manifest-path src-tauri/Cargo.toml
```

Or rebuild the entire app:
```bash
npm run tauri dev
```

### 2. Check Browser Console on Startup
When the app loads, you should see:
```
Loading cached index...
Loaded X photos from cache
```

Look for any errors related to tag loading.

### 3. Check if Tags Are in the Database
Open the SQLite database and verify tags exist:

**Database Location**: 
- Windows: `%LOCALAPPDATA%\picasera\picasera.db`
- Mac: `~/Library/Application Support/picasera/picasera.db`
- Linux: `~/.local/share/picasera/picasera.db`

**SQL Query**:
```sql
-- Check if tags table exists and has data
SELECT * FROM tags LIMIT 10;

-- Check if photo_tags associations exist
SELECT * FROM photo_tags LIMIT 10;

-- Check a specific photo's tags
SELECT t.* 
FROM tags t
JOIN photo_tags pt ON t.id = pt.tag_id
WHERE pt.photo_path = 'YOUR_PHOTO_PATH_HERE';
```

### 4. Add Debug Logging
Add console.log in the frontend to see what's being loaded:

**In App.tsx** (around line 30):
```typescript
const cachedPhotos = await loadIndex();
console.log('📸 Loaded photos:', cachedPhotos.length);
console.log('🏷️  First photo tags:', cachedPhotos[0]?.tags);
console.log('⭐ First photo rating:', cachedPhotos[0]?.rating);
```

### 5. Check Rust Console Output
When running `npm run tauri dev`, check the terminal for Rust output:
- Look for "Loading existing ratings from database..."
- Look for any errors from `get_photo_tags()`

### 6. Test Tag Loading Directly
Open browser console and test:
```javascript
// Test loading tags for a specific photo
const photo = useAppStore.getState().photos[0];
const tags = await window.__TAURI__.invoke('get_photo_tags_command', { 
  photoPath: photo.path 
});
console.log('Tags for photo:', tags);
```

### 7. Verify Command Registration
The tag commands should be registered in `lib.rs`:
- `save_photo_tags_command` ✅
- `get_photo_tags_command` ✅
- `get_all_tags_command` ✅
- `search_tags_command` ✅
- `batch_save_tags_command` ✅

## Common Issues

### Issue 1: App Not Rebuilt
**Symptom**: Changes don't take effect
**Solution**: Stop the app completely and run `npm run tauri dev` again

### Issue 2: Old Build Cache
**Symptom**: Changes still don't take effect
**Solution**: 
```bash
cd src-tauri
cargo clean
cd ..
npm run tauri dev
```

### Issue 3: Tags in Database But Not Loading
**Symptom**: SQL query shows tags, but they don't appear in UI
**Solution**: Check if `get_photos()` is actually being called with the updated code

### Issue 4: Frontend Calling Wrong Command
**Symptom**: "Command not found" errors
**Solution**: Verify frontend calls use `_command` suffix:
- `save_photo_tags_command` (not `save_photo_tags`)
- `get_photo_tags_command` (not `get_photo_tags`)

## Expected Behavior After Fix

1. **On App Startup**:
   - Photos load from database
   - Each photo's tags are loaded via `get_photo_tags()`
   - Tags appear in photo.tags array

2. **In Tag Tooltip**:
   - Hover over photo → see tags
   - Tags come from photo.tags array

3. **In Tag Editor**:
   - Click "Edit Tags" → see existing tags
   - Tags loaded from photo.tags array

4. **After Saving Tags**:
   - Tags saved to database
   - Photo object updated with new tags
   - Tags persist after app restart

## Next Steps

If tags still don't appear:
1. Check all debugging steps above
2. Verify the app was completely rebuilt
3. Check browser console for errors
4. Check Rust console for errors
5. Verify database contains the tags
6. Test tag loading command directly

## Files to Check

- `src-tauri/src/models.rs` - Photo struct definition
- `src-tauri/src/database.rs` - get_photos() and get_photo() methods
- `src-tauri/src/repository.rs` - load_index() function
- `src-tauri/src/commands/index_commands.rs` - load_index_command
- `src-tauri/src/commands/tag_commands.rs` - tag command implementations
- `src-tauri/src/lib.rs` - command registration
- `src/App.tsx` - photo loading on startup
- `src/hooks/useTauri.ts` - tag command wrappers
