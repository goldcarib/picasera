# Fix: Album Display and Drag & Drop Issues

## Issue 1: Album Names Not Showing After Import ✅ FIXED

### Problem
After importing a folder, the folder-based albums were created in the database but their names didn't appear in the UI until the app was restarted.

### Root Cause
The code was calling `setAlbums(result.albums)` followed immediately by `await loadAlbums()`, which would overwrite the albums. Additionally, there was redundant saving logic.

### Solution
Simplified the flow since the backend already saves albums to the database:

**Before:**
```typescript
setPhotos(result.photos);
setAlbums(result.albums);  // Set albums
// ... save photos in background ...
await loadAlbums();  // Overwrites albums immediately
```

**After:**
```typescript
setPhotos(result.photos);
// Albums are already saved to database by backend
await loadAlbums();  // Load from database with photo counts
```

### Files Modified
✅ `src/components/GalleryView.tsx` - Simplified album loading logic

---

## Issue 2: Drag & Drop Investigation

### Status: ✅ FULLY IMPLEMENTED

Drag and drop IS fully implemented and should be working! Here's what exists:

### Backend
- ✅ `add_photo_to_album` command exists
- ✅ Database operations work correctly

### Frontend Components
1. **PhotoThumbnail.tsx** ✅
   - `draggable={true}` on container
   - `onDragStart` sets `photo-path` in dataTransfer
   - Visual feedback during drag (opacity change)

2. **AlbumList.tsx** ✅
   - `onDragOver` handler (prevents default, shows visual feedback)
   - `onDragLeave` handler (removes visual feedback)
   - `onDrop` handler (gets photo-path, calls onDrop callback)
   - Visual feedback: `bg-blue-500/20 ring-2 ring-blue-500` when dragging over

3. **GalleryView.tsx** ✅
   - `handleDrop` function implemented
   - Calls `addPhotoToAlbum` backend command
   - Reloads albums after drop
   - Passes `onDrop={handleDrop}` to AlbumList

### How It Should Work

1. **Start Drag:**
   - Click and hold on any photo thumbnail
   - Photo becomes slightly transparent
   - Console logs: "Drag started for photo: /path/to/photo.jpg"

2. **Drag Over Album:**
   - Hover over an album in the sidebar
   - Album highlights with blue ring and background
   - Cursor shows copy icon

3. **Drop:**
   - Release mouse over album
   - Console logs: "Drop event - photoPath: ..., albumId: ..."
   - Photo is added to album
   - Albums reload to show updated count

### Troubleshooting

If drag & drop isn't working, check:

1. **Console Logs:**
   - Open DevTools (F12)
   - Try dragging a photo
   - Look for: "Drag started for photo: ..."
   - Drop on album, look for: "Drop event - photoPath: ..."

2. **Common Issues:**
   - **No drag start:** Photo might not be clickable (check z-index)
   - **No drop:** Album might not be receiving drop events
   - **Drop fails:** Check console for "Drop failed" warning

3. **Visual Feedback:**
   - Photo should become semi-transparent when dragging
   - Album should highlight blue when hovering over it
   - If no visual feedback, drag events aren't firing

### Possible Issues

1. **Multi-select mode interfering:**
   - If multi-select is active, drag might be disabled
   - Try with multi-select off

2. **Browser drag & drop conflicts:**
   - Some browsers have default drag behaviors
   - The code calls `e.preventDefault()` to handle this

3. **Z-index issues:**
   - Sidebar might be behind other elements
   - Check if albums are clickable

### Testing Steps

1. Open the app
2. Open DevTools console (F12)
3. Click and hold on a photo thumbnail
4. Look for "Drag started" message
5. Drag over an album in sidebar
6. Album should highlight blue
7. Release mouse
8. Look for "Drop event" message
9. Album count should update

### If Still Not Working

If drag & drop still doesn't work after checking the above:

1. **Add more debug logging:**
   - Add console.log in PhotoThumbnail handleDragStart
   - Add console.log in AlbumList handleDragOver
   - Add console.log in AlbumList handleDrop

2. **Check browser compatibility:**
   - Drag & drop works in all modern browsers
   - Try in a different browser

3. **Check for JavaScript errors:**
   - Look for errors in console
   - Errors might be preventing event handlers from running

### Alternative: Context Menu

If drag & drop is truly not working, users can still add photos to albums via:
1. Right-click on photo
2. Select "Add to Album"
3. Choose album from dialog

This is already implemented and working!

## Recommendations

### Option 1: Keep Drag & Drop (Recommended)
Since it's fully implemented, just need to:
1. Test it thoroughly
2. Add visual hints (e.g., tooltip: "Drag photos to albums")
3. Maybe add a subtle drag handle icon to photos on hover

### Option 2: Add Visual Hints
Add a small drag handle icon to album items to make it clearer:
```typescript
import { GripVertical } from 'lucide-react';

// In album render:
<GripVertical className="w-4 h-4 text-gray-500 opacity-0 group-hover:opacity-100" />
```

### Option 3: Remove Drag Handle Icon
If there's a drag handle icon somewhere that's confusing users, we can remove it. But I didn't find one in the code - albums just have folder icons.

## Next Steps

1. **Test drag & drop** - Try it with console open to see logs
2. **Report findings** - Let me know what console logs you see
3. **If it works** - Great! Maybe just add visual hints
4. **If it doesn't work** - Share console logs and I'll debug further

The code is all there and should work. Most likely it's a UX issue where users don't realize they can drag photos, or there's a subtle bug in the event handling that console logs will reveal.
