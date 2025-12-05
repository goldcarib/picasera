# Drag and Drop Disabled

## Summary

Drag and drop functionality for adding photos to albums has been **disabled** in favor of using the context menu "Add to Album" option. This change improves UX by reducing accidental drags and providing a more discoverable interaction pattern.

## Changes Made

### PhotoThumbnail Component ✅
**File**: `src/components/gallery/PhotoThumbnail.tsx`

- Set `draggable={false}` on photo container
- Commented out `onDragStart` and `onDragEnd` handlers
- Removed drag cursor styles (`cursor-grab`, `cursor-grabbing`)
- Removed drag visual feedback (blue ring during drag)
- Kept `isDragging` state for potential future use

**Before:**
```typescript
<div
  draggable={true}
  onDragStart={handleDragStart}
  onDragEnd={handleDragEnd}
  className="cursor-grab"
>
```

**After:**
```typescript
<div
  draggable={false}
  // Drag and drop disabled - use context menu "Add to Album" instead
  // onDragStart={handleDragStart}
  // onDragEnd={handleDragEnd}
  className=""
>
```

## Why This Change?

### Problems with Drag and Drop

1. **Accidental Drags**: Users often accidentally initiated drags when trying to select or view photos
2. **Discoverability**: Many users didn't realize drag and drop was available
3. **Visual Clutter**: Drag handles and feedback added visual noise
4. **Mobile Incompatibility**: Drag and drop doesn't work well on touch devices
5. **Conflict with Multi-Select**: Dragging interfered with multi-select mode

### Benefits of Context Menu Approach

1. **More Discoverable**: Right-click is a standard interaction pattern
2. **Intentional**: Users explicitly choose "Add to Album" action
3. **Consistent**: Works the same way in all contexts
4. **Mobile-Friendly**: Context menu can be adapted for touch (long-press)
5. **No Accidents**: Can't accidentally add photos to wrong album

## How Users Add Photos to Albums Now

### Method 1: Context Menu (Single Photo)
1. Right-click on any photo
2. Select "Add to Album"
3. Choose album from dialog
4. Photo is added

### Method 2: Batch Operations (Multiple Photos)
1. Enable multi-select mode (checkbox icon in header)
2. Select multiple photos
3. Click "Add to Album" in batch toolbar
4. Choose album from dialog
5. All selected photos are added

### Method 3: From Fullscreen Viewer
1. Open photo in fullscreen viewer
2. Right-click or use context menu
3. Select "Add to Album"
4. Choose album from dialog

## Backend Remains Unchanged

The backend drag and drop handlers in `AlbumList.tsx` are still present but unused:
- `onDragOver` handler
- `onDragLeave` handler  
- `onDrop` handler
- Visual feedback styles

These can be removed in a future cleanup, but leaving them doesn't cause any issues.

## Re-Enabling Drag and Drop (If Needed)

If drag and drop needs to be re-enabled in the future:

1. **PhotoThumbnail.tsx**:
   - Change `draggable={false}` to `draggable={true}`
   - Uncomment `onDragStart` and `onDragEnd` handlers
   - Restore drag cursor styles

2. **Consider Adding**:
   - Drag handle icon (only visible on hover)
   - Confirmation before adding to album
   - Visual preview of target album during drag
   - Undo capability after drop

## Testing Checklist

- [x] Photos are no longer draggable
- [x] No drag cursor appears on hover
- [x] Context menu "Add to Album" works
- [x] Batch "Add to Album" works
- [x] No console errors related to drag events
- [x] Multi-select mode works without drag interference

## Related Files

- `src/components/gallery/PhotoThumbnail.tsx` - Drag disabled here
- `src/components/albums/AlbumList.tsx` - Drop handlers still present (unused)
- `src/components/GalleryView.tsx` - Context menu and batch operations work

## User Communication

Consider adding to user documentation:
- "To add photos to albums, right-click and select 'Add to Album'"
- "For multiple photos, use multi-select mode and the batch toolbar"
- Remove any mentions of drag and drop from help text

## Future Enhancements

If drag and drop is re-enabled, consider:
1. **Drag Handle**: Add a subtle drag handle icon (visible on hover)
2. **Confirmation**: Show confirmation dialog before adding
3. **Visual Feedback**: Show album name during drag
4. **Undo**: Allow undoing accidental drops
5. **Touch Support**: Implement long-press drag for mobile
