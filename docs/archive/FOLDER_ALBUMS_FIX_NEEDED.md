# Folder-Based Albums Not Working - Fix Required

## Problem

When users scan a new folder, albums are NOT being created automatically from the folder structure, even though the folder-based albums feature is marked as complete.

## Root Cause

The frontend is calling `scan_directory_command` instead of `scan_directory_with_albums_command`. 

- ✅ **Backend implementation exists**: `scan_directory_with_albums_command` in `src-tauri/src/commands/photo_commands.rs`
- ✅ **FolderScanner exists**: `src-tauri/src/indexer/folder_scanner.rs` with full album creation logic
- ❌ **Frontend not using it**: No calls to `scan_directory_with_albums` found in TypeScript/React code

## Evidence

```bash
# Search results show NO frontend usage:
$ grep -r "scan_directory_with_albums" src/
# No matches found in src/ directory
```

The backend command exists and works:
```rust
#[tauri::command]
pub async fn scan_directory_with_albums_command(
    path: String,
    window: Window,
) -> Result<ScanResult, String> {
    // ... creates both photos AND albums from folder structure
    let scanner = FolderScanner::new(path_for_scanner);
    let albums = scanner.scan_and_create_albums(&photo_paths)?;
    // ...
}
```

## Solution

Update the frontend to call `scan_directory_with_albums_command` instead of `scan_directory_command` when scanning directories.

### Files to Update

1. **src/hooks/useTauri.ts** or similar - Add/update the scan function:
```typescript
export const scanDirectoryWithAlbums = async (path: string): Promise<ScanResult> => {
  return await invoke<ScanResult>('scan_directory_with_albums_command', { path });
};
```

2. **src/types/index.ts** - Add ScanResult type:
```typescript
export interface ScanResult {
  photos: Photo[];
  albums: Album[];
}
```

3. **Components that trigger scanning** - Update to use new command and handle albums:
   - Initial setup/scan dialog
   - Rescan functionality
   - Folder change functionality

### Expected Behavior After Fix

When a user scans a directory like:
```
/Photos
  /Vacation 2024
    /Beach
      photo1.jpg
      photo2.jpg
    /Mountains
      photo3.jpg
  /Work
    photo4.jpg
```

The system should automatically create:
- Album: "Vacation 2024" (parent album)
  - Album: "Beach" (child album with photo1, photo2)
  - Album: "Mountains" (child album with photo3)
- Album: "Work" (with photo4)

And display them in the sidebar with proper hierarchy (expandable/collapsible tree).

## Testing Checklist

After implementing the fix:

- [ ] Scan a new directory with nested folders
- [ ] Verify albums appear in sidebar
- [ ] Verify album hierarchy matches folder structure
- [ ] Verify album names match folder names
- [ ] Verify clicking an album filters photos correctly
- [ ] Verify parent/child relationships work (expand/collapse)
- [ ] Verify folder icons appear for folder-based albums
- [ ] Verify manual albums still work alongside folder-based albums

## Related Files

- ✅ Backend: `src-tauri/src/commands/photo_commands.rs` (scan_directory_with_albums_command)
- ✅ Backend: `src-tauri/src/indexer/folder_scanner.rs` (FolderScanner implementation)
- ✅ Backend: `src-tauri/src/repository.rs` (save_albums_with_hierarchy)
- ✅ Frontend: `src/components/albums/AlbumTree.tsx` (UI ready)
- ✅ Frontend: `src/components/albums/AlbumTreeNode.tsx` (UI ready)
- ✅ Frontend: `src/utils/albumTree.ts` (tree building logic ready)
- ❌ Frontend: Need to update scan invocation to use new command

## Priority

**HIGH** - This is a core feature that users expect to work. The spec shows it as complete but it's not actually functioning because the frontend isn't calling the right backend command.
