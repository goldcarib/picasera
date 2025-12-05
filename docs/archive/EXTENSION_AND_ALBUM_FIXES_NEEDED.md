# Extension Toolbar and Album Hierarchy Fixes Needed

## Issue 1: Extension Toolbar Not Showing in Viewer

**Problem**: The ExtensionToolbarButton component is integrated in GalleryView but NOT in FullscreenViewer. Extensions with "toolbar" hooks should appear in both contexts.

**Current State**:
- ✅ ExtensionToolbarButton integrated in GalleryView
- ❌ ExtensionToolbarButton NOT integrated in FullscreenViewer
- Extensions have toolbar hooks defined in manifests (batch-converter, photo-collage, duplicate-finder)

**Solution Needed**:
1. Add ExtensionToolbarButton to FullscreenViewer header
2. Pass context="viewer" to filter extensions appropriately
3. Ensure extensions load when viewer mounts

## Issue 2: Folder-Based Album Hierarchy Not Working

**Problem**: When folder-based albums are created dynamically, they:
1. Don't display in parent-child hierarchy (flat list instead)
2. Don't update in UI until app restart
3. Should be organized by folder structure

**Current State**:
- ✅ Backend has `parent_id` field in Album model
- ✅ Backend has hierarchy validation in repository
- ✅ Store has `expandedAlbumIds` for tree view
- ❌ AlbumList component renders flat list (no hierarchy)
- ❌ No real-time update when albums are created by folder scanner

**Root Causes**:
1. **AlbumList.tsx** doesn't render hierarchical tree structure - it just maps over albums array
2. **No album refresh** after folder scanning completes
3. **No tree rendering logic** to show parent-child relationships

**Solution Needed**:
1. Update AlbumList to render hierarchical tree with indentation
2. Add expand/collapse functionality for parent albums
3. Trigger album reload after folder scanning
4. Sort albums to show parents before children

## Files to Modify

### For Extension Toolbar:
- `src/components/viewer/FullscreenViewer.tsx` - Add ExtensionToolbarButton

### For Album Hierarchy:
- `src/components/albums/AlbumList.tsx` - Add tree rendering logic
- `src/components/GalleryView.tsx` - Reload albums after folder scan
- `src/hooks/useTauri.ts` - Ensure album loading is available

## Priority
Both issues are important for user experience:
- Extension toolbar in viewer: Medium priority (feature completeness)
- Album hierarchy: High priority (core functionality broken)
