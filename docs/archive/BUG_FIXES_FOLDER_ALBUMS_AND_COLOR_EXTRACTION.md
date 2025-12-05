# Bug Fixes: Folder Albums & Color Extraction

## Issue 1: Folder Albums Not Updating Dynamically ✅ FIXED

### Problem
When importing folders, folder-based albums were being created in the database but not showing in the UI until restart. Albums also appeared empty when they should contain the recently imported photos.

### Root Cause
`GalleryView.tsx` was calling `scanDirectory()` instead of `scanDirectoryWithAlbums()` when changing folders. This meant:
1. Photos were scanned and indexed
2. Folder albums were NOT created
3. UI tried to reload albums but there were none to load

### Fix Applied
Updated `GalleryView.tsx` line ~728:

**Before:**
```typescript
const newPhotos = await scanDirectory(selected);
// ... later ...
await loadAlbums(); // This would find nothing
```

**After:**
```typescript
const result = await scanDirectoryWithAlbums(selected);
setPhotos(result.photos);
setAlbums(result.albums); // Immediately update UI with new albums
// ... later ...
await loadAlbums(); // Reload to get photo counts
```

### What Changed
1. Now uses `scanDirectoryWithAlbums()` which creates folder albums during scan
2. Immediately updates the albums store with the newly created albums
3. Albums appear instantly in the UI with their photos
4. Second `loadAlbums()` call refreshes to get accurate photo counts

### Testing
1. Click "Change Folder" button
2. Select a folder with subfolders
3. Albums should appear immediately as photos are scanned
4. Albums should show correct photo counts

---

## Issue 2: Color Extraction Status

### Investigation Results

Color extraction IS running automatically after scans. The code is correct:

1. **Auto-start is triggered**: `auto_start_color_extraction()` is called after every scan
2. **Parallel processing**: Uses 3 threads to extract colors
3. **Database saves**: Colors are saved immediately to `photo_colors` table
4. **Loading works**: Colors are loaded back when photos are retrieved

### Possible Issues

#### A. Slow Performance
Color extraction processes 3 photos at a time in parallel. For large libraries (1000+ photos), this can take several minutes.

**Check if it's running:**
- Look for console message: `🎨 Auto-starting color extraction for X photos...`
- Watch for completion: `✓ Color extraction complete for X photos`
- Check Settings → Color Extraction section for progress

#### B. Photos Already Have Colors
The auto-start only processes photos WITHOUT color data:
```rust
let photos_to_process: Vec<Photo> = photos
    .into_iter()
    .filter(|p| p.dominant_colors.is_none())  // Only photos without colors
    .collect();
```

If you've scanned before, photos may already have colors.

#### C. Database Query Issue
Colors are stored in a separate `photo_colors` table and joined when loading photos.

**To verify colors are in database:**
1. Open the SQLite database (location shown in Settings)
2. Run: `SELECT COUNT(*) FROM photo_colors;`
3. Should show 5 rows per photo (5 dominant colors each)

### Debugging Steps

1. **Check if extraction is running:**
   - Open DevTools console
   - Look for: `🎨 Auto-starting color extraction for X photos...`
   - If X = 0, all photos already have colors

2. **Check database:**
   - Settings → Show Database Location
   - Open with SQLite browser
   - Query: `SELECT COUNT(DISTINCT photo_path) FROM photo_colors;`
   - This shows how many photos have color data

3. **Test color filtering:**
   - Open console (F12)
   - Click a color in the color filter
   - Look for debug output:
     ```
     🎨 Color Filter Active:
       Target: RGB(...)
       Threshold: 70% (max distance: 105.0)
       Photos with color data: X / Y
       ✓ Matches found: Z
     ```

4. **Force re-extraction:**
   - Settings → Color Extraction
   - Click "Extract Colors" button
   - Watch progress indicator

### Color Matching Algorithm

The color filter uses Euclidean distance in RGB space:
- Threshold 100% = max distance 150 (very loose matching)
- Threshold 70% = max distance 105 (default)
- Threshold 50% = max distance 75 (strict matching)
- Threshold 10% = max distance 15 (very strict)

If you're not getting matches, try:
1. Increase threshold to 80-90%
2. Check console for "Photos with color data" count
3. Verify sample colors are being logged

### Next Steps

1. **Test the folder album fix** - should work immediately
2. **Check color extraction status** - look for console messages
3. **Verify database has colors** - query photo_colors table
4. **Try different thresholds** - 80-90% for more matches

If color filtering still doesn't work after these checks, we may need to:
- Add more debug logging to the Rust color matching function
- Check if the color distance calculation is correct
- Verify the color data format in the database

## Files Modified

1. ✅ `src/components/GalleryView.tsx` - Fixed folder album creation

## Files to Check (for color debugging)

1. `src-tauri/src/commands/color_commands.rs` - Auto-start logic
2. `src-tauri/src/database.rs` - Color save/load
3. `src/hooks/useFilteredPhotos.ts` - Frontend filtering (has debug logs)
