# Folder-Based Albums Implementation

## Overview

Folder-based albums automatically create a hierarchical album structure from your photo directory's folder organization. When you scan a directory, Picasera creates albums for each folder containing photos, maintaining parent-child relationships that mirror your file system.

## Features

### Automatic Album Creation
- Albums are automatically created from folder structure during directory scanning
- Each folder containing photos becomes an album
- Empty parent folders become parent albums (containers for child albums)
- Folder hierarchy is preserved in the album tree

### Album Types

**Folder-Based Albums** (Gray folder icon)
- Created automatically from directory structure
- Linked to source folder path
- Updated when rescanning

**Manual Albums** (Blue folder+ icon)
- Created manually by users
- Can have optional parent albums
- Not linked to any folder

**Orphaned Albums** (Yellow warning icon)
- Folder-based albums whose source folder was deleted
- Preserved to prevent data loss
- Can be deleted manually

### Hierarchical Organization

**Tree View**
- Albums displayed in expandable/collapsible tree
- Visual indentation shows hierarchy depth
- Expand/collapse buttons for parent albums
- Photo counts show direct photos only (not from children)

**Navigation**
- Click album name to view its photos
- Click expand button to show/hide children
- Drag photos to any album to add them

### Album Management

**Context Menu** (Right-click or ⋮ button)
- Rename album
- Delete album

**Drag and Drop**
- Drag photos from gallery to albums
- Visual feedback during drag operation
- Works with both folder-based and manual albums

## Usage

### Scanning with Albums

Use the new scan command to create albums automatically:

```typescript
const { scanDirectoryWithAlbums } = useTauri();
const result = await scanDirectoryWithAlbums('/path/to/photos');
// Returns: { photos: Photo[], albums: Album[] }
```

### Creating Manual Albums

Create albums with optional parent:

```typescript
const { createAlbum } = useTauri();
const album = await createAlbum('Vacation 2024', parentAlbumId);
```

### Working with Album Tree

```typescript
import { AlbumTree } from './components/albums';

<AlbumTree
  albums={albums}
  selectedAlbumId={selectedAlbumId}
  onSelectAlbum={handleSelectAlbum}
  onDeleteAlbum={handleDeleteAlbum}
  onRenameAlbum={handleRenameAlbum}
  onDrop={handleDrop}
/>
```

## Data Model

### Album Interface

```typescript
interface Album {
  id: string;
  name: string;
  photo_paths: string[];
  created_at: number;
  parent_id: string | null;      // Parent album ID
  folder_path: string | null;    // Source folder path
  is_manual: boolean;            // Manual vs folder-based
  is_orphaned: boolean;          // Folder deleted flag
}
```

### Database Schema

```sql
CREATE TABLE albums (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    parent_id TEXT,
    folder_path TEXT,
    is_manual BOOLEAN NOT NULL DEFAULT 1,
    is_orphaned BOOLEAN NOT NULL DEFAULT 0,
    FOREIGN KEY (parent_id) REFERENCES albums(id) ON DELETE SET NULL
);

-- Indexes for performance
CREATE INDEX idx_albums_parent ON albums(parent_id);
CREATE INDEX idx_albums_folder_path ON albums(folder_path);
```

## Architecture

### Backend (Rust)

**FolderScanner** (`src-tauri/src/indexer/folder_scanner.rs`)
- Scans directory structure
- Builds folder tree
- Converts to album hierarchy
- Handles duplicate folder names

**Repository** (`src-tauri/src/repository.rs`)
- Validates hierarchy (referential integrity)
- Detects circular references
- Saves/loads albums with hierarchy

**Commands** (`src-tauri/src/commands/`)
- `scan_directory_with_albums_command` - Scan and create albums
- `create_album_command` - Create manual album with parent
- Standard album CRUD operations

### Frontend (React/TypeScript)

**Components** (`src/components/albums/`)
- `AlbumTree` - Main tree container with expansion state
- `AlbumTreeNode` - Individual album node with interactions
- Recursive rendering for nested structure

**Utilities** (`src/utils/albumTree.ts`)
- `buildAlbumTree()` - Converts flat list to tree
- `getChildAlbumIds()` - Gets all descendants
- `getParentAlbum()` - Gets parent album

**Store** (`src/stores/appStore.ts`)
- `expandedAlbumIds` - Tracks expanded albums
- `toggleAlbumExpansion()` - Toggle expand/collapse
- Album selection and filtering

## Performance

### Optimizations
- Database indexes on parent_id and folder_path
- useMemo for tree building
- Set-based expansion tracking
- Efficient recursive rendering (only visible nodes)
- Batch album creation during scan

### Scalability
- Handles 1000+ albums efficiently
- Tree rendering optimized for deep hierarchies
- Database queries use indexed lookups

## Future Enhancements

### Rescan Functionality
- Detect new folders and create albums
- Update album names when folders renamed
- Mark albums as orphaned when folders deleted
- Preserve manually added photos

### Advanced Features
- Bulk album operations
- Album templates
- Smart album suggestions
- Folder watching for auto-updates

## Troubleshooting

### Albums Not Appearing
- Ensure folder contains photos (directly or in subfolders)
- Check that scan completed successfully
- Verify database has album entries

### Orphaned Albums
- Source folder was deleted or moved
- Album preserved to prevent data loss
- Can be deleted manually or will update on rescan if folder returns

### Duplicate Names
- Albums with same folder name get disambiguated
- Format: "FolderName (ParentName)"
- Ensures unique identification

## Technical Notes

### Hierarchy Validation
- Prevents circular parent-child references
- Validates all parent_id references exist
- Maintains referential integrity

### Migration
- Existing albums treated as manual albums
- No data loss during upgrade
- Backward compatible

### Security
- Path validation prevents traversal attacks
- Folder paths canonicalized before storage
- Permission checks on file operations
