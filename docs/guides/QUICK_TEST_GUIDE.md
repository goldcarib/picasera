# Quick Test Guide - Extension Toolbar & Album Hierarchy

## Extension Toolbar in Viewer

### What to Test
1. Open any photo in fullscreen viewer (click a photo thumbnail)
2. Look at the header toolbar
3. Find the Puzzle icon button (should be between edit tools and slideshow button)
4. Click the Puzzle icon
5. Menu should open showing available extensions

### Expected Behavior
- **Button visible**: Puzzle icon appears in viewer header
- **Menu opens**: Clicking button shows dropdown with extensions
- **Extensions listed**: Should see "Batch Converter", "Photo Collage", "Duplicate Finder"
- **Context filtering**: Only extensions with viewer support should appear
- **Invocation works**: Clicking an extension should process the current photo

### If It Doesn't Work
- Check browser console for errors
- Verify extensions are enabled in Settings
- Check that extension manifests have `toolbar` or `viewer_toolbar` hooks
- Ensure ExtensionToolbarButton component loaded correctly

---

## Album Hierarchy

### What to Test
1. Scan a folder that has subdirectories (nested folders)
2. Look at the Albums sidebar on the left
3. Albums should show in tree structure with indentation
4. Parent albums should have chevron icons (▶ or ▼)
5. Click chevron to expand/collapse children

### Expected Behavior
- **Tree structure**: Albums organized by folder hierarchy
- **Indentation**: Child albums indented 20px from parent
- **Expand/collapse**: Chevron toggles visibility of children
- **Alphabetical**: Albums sorted by name at each level
- **Real-time**: New albums appear immediately after scan
- **No restart**: Changes visible without closing app

### Example Structure
```
📁 All Photos
📁 Vacation 2024          ▼ (expanded)
  📁 Beach                  (child, indented)
  📁 Mountains              (child, indented)
📁 Work Photos            ▶ (collapsed)
📁 Family                 ▼ (expanded)
  📁 Birthdays              (child, indented)
  📁 Holidays             ▼ (expanded)
    📁 Christmas 2024         (grandchild, double indented)
```

### If It Doesn't Work
- Check if albums have `parent_id` field set correctly
- Verify folder scanning creates albums with hierarchy
- Check browser console for errors
- Look for `expandedAlbumIds` in store state
- Verify `toggleAlbumExpansion` function is called

---

## Quick Verification Commands

### Check Extension Store
```javascript
// In browser console
useExtensionStore.getState().extensions
useExtensionStore.getState().loading
```

### Check Album Store
```javascript
// In browser console
useAppStore.getState().albums
useAppStore.getState().expandedAlbumIds
```

### Check for Errors
```javascript
// In browser console - should be empty
console.log('Errors:', window.errors || 'None');
```

---

## Common Issues

### Extension Button Not Visible
- **Cause**: No extensions installed or all disabled
- **Fix**: Enable extensions in Settings > Extensions

### Extensions Not Appearing in Menu
- **Cause**: Wrong hook type in manifest
- **Fix**: Ensure manifest has `"type": "toolbar"` in `ui_hooks`

### Album Hierarchy Flat
- **Cause**: Albums missing `parent_id` field
- **Fix**: Re-scan folder to regenerate albums with hierarchy

### Albums Not Updating
- **Cause**: Album reload not triggered after scan
- **Fix**: Check that `loadAlbums()` is called after `scanDirectory()`

### Chevron Not Showing
- **Cause**: Album has no children
- **Fix**: This is correct - only parent albums show chevrons

---

## Success Indicators

### Extension Toolbar ✅
- [ ] Puzzle icon visible in viewer header
- [ ] Button positioned between edit tools and slideshow
- [ ] Menu opens on click
- [ ] Extensions listed with icons and names
- [ ] Clicking extension invokes it on current photo
- [ ] Success/error toast appears after invocation

### Album Hierarchy ✅
- [ ] Albums show in tree structure
- [ ] Parent albums have chevron icons
- [ ] Clicking chevron expands/collapses children
- [ ] Child albums indented under parents
- [ ] Albums sorted alphabetically
- [ ] New albums appear immediately after scan
- [ ] No app restart needed
- [ ] Drag-and-drop still works
- [ ] Context menu (rename/delete) still works

---

## Performance Notes

### Extension Toolbar
- Menu should open instantly (<100ms)
- Extension invocation may take 1-5 seconds depending on operation
- Loading spinner should show during processing

### Album Hierarchy
- Tree rendering should be instant for <100 albums
- Expand/collapse should be instant
- May slow down with 500+ albums (consider virtualization)

---

## Debugging Tips

### Enable Debug Logging
Look for these console messages:

**Extension Toolbar**:
```
Extension button context: viewer
Selected photos: ["/path/to/photo.jpg"]
Filtered extensions: [...]
```

**Album Hierarchy**:
```
Album tree: { rootAlbums: [...], childrenMap: Map {...} }
Expanded album IDs: Set {...}
Reloading albums after folder scan...
```

### Check Component Rendering
```javascript
// In React DevTools
// Find ExtensionToolbarButton component
// Check props: context, selectedPhotos

// Find AlbumList component  
// Check props: albums, expandedAlbumIds, onToggleExpand
```

---

## Rollback Instructions

If issues occur, revert these files:

1. `src/components/viewer/FullscreenViewer.tsx`
   - Remove ExtensionToolbarButton import
   - Remove ExtensionToolbarButton from header

2. `src/components/albums/AlbumList.tsx`
   - Revert to flat list rendering
   - Remove tree logic and recursive rendering

3. `src/components/GalleryView.tsx`
   - Remove expandedAlbumIds and onToggleExpand props
   - Remove album reload after scan

---

## Contact

If you encounter issues not covered here:
1. Check browser console for errors
2. Check `EXTENSION_TOOLBAR_AND_ALBUM_HIERARCHY_FIXES.md` for detailed info
3. Review extension manifests for correct hook types
4. Verify database has correct album parent_id values
