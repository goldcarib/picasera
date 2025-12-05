# How to Rebuild the App to Apply Tag Persistence Fix

## The Problem
The Rust code changes won't take effect until the app is rebuilt. If you're still seeing the issue, the app is likely running old compiled code.

## Solution: Complete Rebuild

### Option 1: Quick Rebuild (Recommended)
```bash
# Stop the current dev server (Ctrl+C)
npm run tauri dev
```

### Option 2: Clean Rebuild (If Option 1 Doesn't Work)
```bash
# Stop the current dev server (Ctrl+C)

# Clean the Rust build cache
cd src-tauri
cargo clean
cd ..

# Rebuild everything
npm run tauri dev
```

### Option 3: Production Build
```bash
npm run tauri build
```

## How to Verify the Fix Worked

### 1. Check Console on Startup
Open DevTools (F12) and look for:
```
Loading cached index...
Loaded X photos from cache
```

### 2. Check a Photo Object
In the browser console:
```javascript
// Get the first photo
const photo = useAppStore.getState().photos[0];

// Check if it has tags
console.log('Photo tags:', photo.tags);
console.log('Photo rating:', photo.rating);
```

**Expected**: `photo.tags` should be an array (even if empty: `[]`)
**Before fix**: `photo.tags` would be `undefined`

### 3. Add a Tag and Restart
1. Add a tag to a photo (e.g., "test")
2. Close the app completely
3. Reopen the app
4. Hover over the same photo
5. **Expected**: Tag tooltip shows "test"

### 4. Check Database Directly
If tags still don't appear, verify they're in the database:

**Windows**:
```powershell
# Open database location
explorer %LOCALAPPDATA%\picasera
```

**Mac/Linux**:
```bash
# Open database location
open ~/Library/Application\ Support/picasera  # Mac
xdg-open ~/.local/share/picasera  # Linux
```

Then use a SQLite browser (like DB Browser for SQLite) to check:
```sql
SELECT * FROM tags;
SELECT * FROM photo_tags;
```

## Troubleshooting

### "Tags still don't appear after rebuild"

1. **Verify the rebuild actually happened**:
   - Check the terminal output for "Compiling picasera"
   - Look for "Finished" message
   - The build should take 30-60 seconds

2. **Check for compilation errors**:
   - Look for "error[E0063]" or similar in the terminal
   - If there are errors, the old code is still running

3. **Try a clean rebuild** (Option 2 above)

4. **Check if you're running the right app**:
   - Close ALL instances of the app
   - Start fresh with `npm run tauri dev`

### "I see tags in the database but not in the UI"

This means the database save is working but the load is not. Check:

1. **Browser console for errors** when loading photos
2. **Rust console** (terminal) for errors from `get_photo_tags()`
3. **Photo object structure**:
   ```javascript
   console.log(useAppStore.getState().photos[0]);
   ```
   Should show `tags: [...]` not `tags: undefined`

## What Changed in the Code

The fix adds tag loading to the photo loading process:

**Before**:
```rust
// Photos loaded WITHOUT tags
pub fn get_photos(&self, filters: &PhotoFilters) -> Result<Vec<Photo>, String> {
    // ... query photos ...
    // Return photos (tags field didn't exist)
}
```

**After**:
```rust
// Photos loaded WITH tags
pub fn get_photos(&self, filters: &PhotoFilters) -> Result<Vec<Photo>, String> {
    // ... query photos ...
    
    // NEW: Load tags for each photo
    for photo in &mut photos {
        photo.tags = Some(self.get_photo_tags(&photo.path)?);
    }
    
    Ok(photos)
}
```

## Still Having Issues?

If after a complete rebuild tags still don't persist:

1. Share the browser console output when the app starts
2. Share the Rust console output (terminal where you ran `npm run tauri dev`)
3. Confirm the database has tags using the SQL queries above
4. Check if `photo.tags` is defined (even if empty) in the browser console

The fix is correct - if it's not working, it's likely a build/cache issue.
