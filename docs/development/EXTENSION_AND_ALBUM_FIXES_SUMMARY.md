# Extension and Album Fixes Summary

## Overview

This document summarizes two critical issues identified and their solutions:

1. **Folder-Based Albums Not Working** - Backend complete, frontend not calling correct command
2. **Extension Toolbar Integration** - New feature spec to provide reliable extension access

---

## Issue 1: Folder-Based Albums Not Working

### Problem

When users scan a new folder, albums are NOT being created automatically from the folder structure, even though the folder-based albums feature is marked as complete in the spec.

### Root Cause

The frontend is calling `scan_directory_command` instead of `scan_directory_with_albums_command`.

**Evidence:**
- ✅ Backend implementation exists and is complete
- ✅ FolderScanner creates albums from folder structure
- ✅ UI components (AlbumTree, AlbumTreeNode) are ready
- ❌ Frontend never calls the album-creating command

### Solution Required

Update frontend to call `scan_directory_with_albums_command` when scanning directories.

**Files to Update:**

1. **src/hooks/useTauri.ts** - Add function:
```typescript
export const scanDirectoryWithAlbums = async (path: string): Promise<ScanResult> => {
  return await invoke<ScanResult>('scan_directory_with_albums_command', { path });
};
```

2. **src/types/index.ts** - Add type:
```typescript
export interface ScanResult {
  photos: Photo[];
  albums: Album[];
}
```

3. **Components that trigger scanning** - Update to use new command:
   - Initial setup/scan dialog
   - Rescan functionality  
   - Folder change functionality

### Expected Behavior After Fix

When scanning a directory like:
```
/Photos
  /Vacation 2024
    /Beach
      photo1.jpg
    /Mountains
      photo2.jpg
  /Work
    photo3.jpg
```

Should automatically create:
- Album: "Vacation 2024" (parent)
  - Album: "Beach" (child with photo1)
  - Album: "Mountains" (child with photo2)
- Album: "Work" (with photo3)

### Testing Checklist

- [ ] Scan a new directory with nested folders
- [ ] Verify albums appear in sidebar
- [ ] Verify album hierarchy matches folder structure
- [ ] Verify clicking album filters photos correctly
- [ ] Verify expand/collapse works
- [ ] Verify folder icons appear
- [ ] Verify manual albums still work

### Priority

**HIGH** - Core feature that users expect to work

### Related Files

- ✅ `src-tauri/src/commands/photo_commands.rs` (scan_directory_with_albums_command)
- ✅ `src-tauri/src/indexer/folder_scanner.rs` (FolderScanner)
- ✅ `src/components/albums/AlbumTree.tsx` (UI ready)
- ✅ `src/components/albums/AlbumTreeNode.tsx` (UI ready)
- ❌ Frontend scan invocation (needs update)

---

## Issue 2: Extension Toolbar Integration

### Problem

Extensions are not appearing in context menus reliably, making them difficult for users to access and use.

### Solution

Create a dedicated extension toolbar button in both gallery and viewer that opens a dropdown menu with available extensions.

### Spec Created

Complete specification created at `.kiro/specs/extension-toolbar-integration/`:
- ✅ `requirements.md` - 10 requirements with acceptance criteria
- ✅ `design.md` - Complete architecture and component design
- ✅ `tasks.md` - 26 implementation tasks in 9 phases

### Key Features

1. **Extension Toolbar Button**
   - Appears in gallery header when gallery extensions available
   - Appears in viewer header when viewer extensions available
   - Hidden when no relevant extensions installed
   - Shows loading spinner during processing

2. **Extension Menu**
   - Dropdown showing available extensions
   - Filtered by context (gallery vs viewer)
   - Shows extension icons and names
   - Groups actions under each extension
   - Disabled states with explanatory tooltips

3. **Smart Filtering**
   - Gallery: Shows only gallery_view and gallery_toolbar hooks
   - Viewer: Shows only viewer_toolbar hooks
   - Disables actions when requirements not met (e.g., no photos selected)
   - Shows disabled reasons in tooltips

4. **Photo Handling**
   - Gallery: Passes all selected photo paths
   - Viewer: Passes current photo path
   - Supports batch processing with progress
   - Handles failures gracefully

5. **User Experience**
   - Click outside to close
   - Escape key to close
   - Keyboard navigation support
   - Success/error notifications
   - Loading states and progress

### Implementation Phases

1. **Phase 1-2**: Core components and store (Tasks 1-6)
2. **Phase 3-4**: Gallery and viewer integration (Tasks 7-10)
3. **Phase 5-6**: Polish and batch processing (Tasks 11-15)
4. **Phase 7-9**: Testing, accessibility, documentation (Tasks 16-26)

### Priority

**MEDIUM-HIGH** - Provides reliable alternative to broken context menu integration

### Next Steps

1. **Immediate**: Fix folder-based albums (simple frontend change)
2. **Short-term**: Implement extension toolbar (follow task list)

---

## Recommendations

### For Folder-Based Albums

This is a quick fix that should be done immediately:
1. Update scan invocation to use `scan_directory_with_albums_command`
2. Handle the returned `ScanResult` with both photos and albums
3. Update album store with returned albums
4. Test with nested folder structure

**Estimated effort**: 1-2 hours

### For Extension Toolbar

This is a more substantial feature but provides better UX:
1. Start with Phase 1-2 (core components)
2. Then Phase 3-4 (integration)
3. Phase 5-6 for polish
4. Phases 7-9 can be done incrementally

**Estimated effort**: 1-2 days for MVP, 3-4 days for complete implementation

---

## Documentation Created

1. **FOLDER_ALBUMS_FIX_NEEDED.md** - Detailed fix instructions for folder albums
2. **.kiro/specs/extension-toolbar-integration/requirements.md** - Requirements spec
3. **.kiro/specs/extension-toolbar-integration/design.md** - Design document
4. **.kiro/specs/extension-toolbar-integration/tasks.md** - Implementation tasks
5. **EXTENSION_AND_ALBUM_FIXES_SUMMARY.md** - This summary document

---

## Questions?

Both issues are now fully documented with clear paths forward. The folder-based albums fix is straightforward, while the extension toolbar provides a robust long-term solution for extension access.
