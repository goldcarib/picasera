# Drag-and-Drop and Album Management Fixes

## Issues Fixed

### 1. Drag-and-Drop Not Working
**Problem**: Photos couldn't be dragged to albums - blocked cursor appeared and no drop events fired.

**Root Causes**:
- Images are draggable by default in browsers, capturing drag events before custom handlers
- Drag handlers were on `<button>` element which can block drag events
- Missing visual feedback during drag

**Solutions**:
- Set `draggable={false}` on the `<img>` element to prevent default browser drag behavior
- Moved drag event handlers (`onDragOver`, `onDragLeave`, `onDrop`) from button to parent div
- Added visual feedback: `opacity-30`, blue ring, and `cursor-grabbing` during drag
- Added `select-none` class to prevent text selection interference
- Set `e.dataTransfer.dropEffect = 'copy'` in dragOver handler

**Files Modified**:
- `src/components/gallery/PhotoThumbnail.tsx` - Fixed draggable attributes and visual feedback
- `src/components/albums/AlbumList.tsx` - Moved drag handlers to parent div

### 2. Cluttered Toolbar When Album Selected
**Problem**: Album name appeared in toolbar redundantly (already shown in filter chips).

**Solution**: Removed the album name display from the toolbar.

**Files Modified**:
- `src/components/GalleryView.tsx` - Removed lines 1015-1019 (album name display)

### 3. No Option to Remove Photo from Album
**Problem**: Users couldn't remove photos from albums via context menu.

**Solution**: 
- Added "Remove from Album" option to context menu (only visible when viewing an album)
- Wired up existing backend command `remove_photo_from_album_command`
- Added handler in GalleryView

**Files Modified**:
- `src/components/gallery/PhotoContextMenu.tsx` - Added remove option with conditional rendering
- `src/components/GalleryView.tsx` - Added `handleRemoveFromAlbum` handler and wired it up

### 4. Removed Obsolete Cache Repair Call
**Problem**: Error in console about missing `repair_cache_metadata_command` (no longer needed with SQLite).

**Solution**: Removed the auto-repair cache call after thumbnail generation.

**Files Modified**:
- `src/components/GalleryView.tsx` - Removed repair cache call from thumbnail completion listener

## Testing

**Drag-and-Drop**:
1. Drag a photo from the gallery
2. Hover over an album in the sidebar
3. Should see visual feedback (photo becomes transparent with blue ring)
4. Should see copy cursor (not blocked)
5. Drop to add photo to album
6. Console should show: "Drag started for photo: ..." and "Drag over album: ..."

**Remove from Album**:
1. Select an album from sidebar
2. Right-click a photo in the album
3. Should see "Remove from Album" option (orange text)
4. Click to remove photo from album

## Notes

- The backend command `remove_photo_from_album_command` already existed in `src-tauri/src/commands/album_commands.rs`
- The frontend hook `removePhotoFromAlbum` already existed in `src/hooks/useTauri.ts`
- Just needed to wire up the UI components
