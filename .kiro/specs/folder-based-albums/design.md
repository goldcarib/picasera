# Design Document: Folder-Based Albums

## Overview

This feature extends the existing album system to automatically create albums from folder structures during directory scanning. It introduces a hierarchical album model with parent-child relationships that mirror the file system organization, while maintaining compatibility with manually created albums.

The design focuses on three key aspects:
1. **Automatic album generation** from folder structure during scanning
2. **Hierarchical data model** to represent parent-child album relationships
3. **Unified album management** that handles both folder-based and manual albums

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Frontend (React)                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ AlbumList    │  │ AlbumTree    │  │ GalleryView  │      │
│  │ Component    │  │ Component    │  │ Component    │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────────┐
│                     Backend (Rust)                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ Album        │  │ Folder       │  │ Album        │      │
│  │ Commands     │  │ Scanner      │  │ Repository   │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
                          │
                    SQLite Database
                          │
                  ┌───────────────┐
                  │  albums table │
                  │  - id         │
                  │  - name       │
                  │  - parent_id  │
                  │  - folder_path│
                  │  - is_manual  │
                  └───────────────┘
```

### Data Flow

**Folder Scanning Flow:**
```
User scans directory
    ↓
Scanner walks directory tree
    ↓
For each folder with photos:
  - Create album record
  - Set folder_path
  - Link to parent album if nested
    ↓
Save album hierarchy to database
    ↓
Return albums to frontend
    ↓
Frontend renders hierarchical album tree
```

**Album Selection Flow:**
```
User selects album
    ↓
Frontend requests photos for album
    ↓
Backend filters photos by album ID
    ↓
Return only direct photos (not from children)
    ↓
Frontend displays filtered gallery
```

## Components and Interfaces

### Backend Components

#### 1. Enhanced Album Model

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub photo_paths: Vec<String>,
    pub created_at: i64,
    pub parent_id: Option<String>,      // NEW: Parent album ID
    pub folder_path: Option<String>,    // NEW: Source folder path
    pub is_manual: bool,                // NEW: Manual vs folder-based
    pub is_orphaned: bool,              // NEW: Folder deleted flag
}
```

#### 2. Folder Scanner Module

```rust
pub struct FolderScanner {
    root_path: PathBuf,
}

impl FolderScanner {
    /// Scans directory and creates album hierarchy
    pub fn scan_and_create_albums(&self) -> Result<Vec<Album>, String>;
    
    /// Builds folder tree structure
    fn build_folder_tree(&self) -> Result<FolderNode, String>;
    
    /// Converts folder tree to album hierarchy
    fn folder_tree_to_albums(&self, tree: &FolderNode) -> Vec<Album>;
    
    /// Generates unique album name for duplicate folder names
    fn generate_unique_name(&self, base_name: &str, path: &Path) -> String;
}

struct FolderNode {
    path: PathBuf,
    name: String,
    photos: Vec<String>,
    children: Vec<FolderNode>,
}
```

#### 3. Album Repository Extensions

```rust
impl AlbumRepository {
    /// Saves albums with hierarchy
    pub fn save_albums_with_hierarchy(&self, albums: &[Album]) -> Result<(), String>;
    
    /// Loads albums and reconstructs hierarchy
    pub fn load_albums_with_hierarchy(&self) -> Result<Vec<Album>, String>;
    
    /// Updates album hierarchy after rescan
    pub fn update_hierarchy_from_scan(&self, new_albums: Vec<Album>) -> Result<(), String>;
    
    /// Marks albums as orphaned when folders are deleted
    pub fn mark_orphaned_albums(&self, existing_paths: &[String]) -> Result<(), String>;
    
    /// Validates referential integrity of parent-child relationships
    pub fn validate_hierarchy(&self, albums: &[Album]) -> Result<(), String>;
}
```

#### 4. Tauri Commands

```rust
/// Scans directory and creates folder-based albums
#[tauri::command]
pub fn scan_directory_with_albums(path: String) -> Result<ScanResult, String>;

/// Gets albums with hierarchy information
#[tauri::command]
pub fn get_albums_hierarchy() -> Result<Vec<Album>, String>;

/// Creates a manual album with optional parent
#[tauri::command]
pub fn create_manual_album(name: String, parent_id: Option<String>) -> Result<Album, String>;

/// Updates album hierarchy after folder changes
#[tauri::command]
pub fn rescan_album_folders() -> Result<Vec<Album>, String>;

struct ScanResult {
    photos: Vec<Photo>,
    albums: Vec<Album>,
}
```

### Frontend Components

#### 1. Album Tree Component

```typescript
interface AlbumTreeProps {
  albums: Album[];
  selectedAlbumId: string | null;
  onSelectAlbum: (albumId: string | null) => void;
  onAlbumsChanged: () => void;
}

export const AlbumTree: React.FC<AlbumTreeProps> = ({
  albums,
  selectedAlbumId,
  onSelectAlbum,
  onAlbumsChanged,
}) => {
  const [expandedAlbums, setExpandedAlbums] = useState<Set<string>>(new Set());
  
  // Build tree structure from flat album list
  const albumTree = useMemo(() => buildAlbumTree(albums), [albums]);
  
  // Render recursive tree
  return <AlbumTreeNode nodes={albumTree} ... />;
};
```

#### 2. Album Tree Node Component

```typescript
interface AlbumTreeNodeProps {
  album: Album;
  level: number;
  isExpanded: boolean;
  isSelected: boolean;
  onToggleExpand: (albumId: string) => void;
  onSelect: (albumId: string) => void;
  children?: Album[];
}

export const AlbumTreeNode: React.FC<AlbumTreeNodeProps> = ({
  album,
  level,
  isExpanded,
  isSelected,
  onToggleExpand,
  onSelect,
  children = [],
}) => {
  const hasChildren = children.length > 0;
  const indentStyle = { paddingLeft: `${level * 20}px` };
  
  return (
    <>
      <div style={indentStyle} className={isSelected ? 'selected' : ''}>
        {hasChildren && (
          <button onClick={() => onToggleExpand(album.id)}>
            {isExpanded ? '▼' : '▶'}
          </button>
        )}
        <AlbumIcon album={album} />
        <span onClick={() => onSelect(album.id)}>{album.name}</span>
        <span className="photo-count">({album.photo_paths.length})</span>
      </div>
      {isExpanded && children.map(child => (
        <AlbumTreeNode key={child.id} album={child} level={level + 1} ... />
      ))}
    </>
  );
};
```

#### 3. Album Icon Component

```typescript
interface AlbumIconProps {
  album: Album;
}

export const AlbumIcon: React.FC<AlbumIconProps> = ({ album }) => {
  if (album.is_orphaned) {
    return <AlertTriangle className="text-yellow-500" title="Folder deleted" />;
  }
  
  if (album.is_manual) {
    return <FolderPlus className="text-blue-400" title="Manual album" />;
  }
  
  return (
    <Folder 
      className="text-gray-400" 
      title={album.folder_path || 'Folder-based album'} 
    />
  );
};
```

#### 4. Enhanced Album Store

```typescript
interface AlbumStore {
  albums: Album[];
  selectedAlbumId: string | null;
  expandedAlbumIds: Set<string>;
  
  setAlbums: (albums: Album[]) => void;
  selectAlbum: (albumId: string | null) => void;
  toggleAlbumExpansion: (albumId: string) => void;
  expandAlbum: (albumId: string) => void;
  collapseAlbum: (albumId: string) => void;
  
  // Helper to get album hierarchy
  getAlbumTree: () => AlbumNode[];
  getChildAlbums: (parentId: string) => Album[];
  getParentAlbum: (albumId: string) => Album | null;
}

interface AlbumNode {
  album: Album;
  children: AlbumNode[];
}
```

## Data Models

### Database Schema

```sql
-- Enhanced albums table
CREATE TABLE IF NOT EXISTS albums (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    parent_id TEXT,
    folder_path TEXT,
    is_manual INTEGER NOT NULL DEFAULT 0,
    is_orphaned INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (parent_id) REFERENCES albums(id) ON DELETE SET NULL
);

-- Album photos junction table (unchanged)
CREATE TABLE IF NOT EXISTS album_photos (
    album_id TEXT NOT NULL,
    photo_path TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (album_id, photo_path),
    FOREIGN KEY (album_id) REFERENCES albums(id) ON DELETE CASCADE
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_albums_parent ON albums(parent_id);
CREATE INDEX IF NOT EXISTS idx_albums_folder_path ON albums(folder_path);
CREATE INDEX IF NOT EXISTS idx_album_photos_album ON album_photos(album_id);
```

### TypeScript Types

```typescript
export interface Album {
  id: string;
  name: string;
  photo_paths: string[];
  created_at: number;
  parent_id: string | null;      // NEW
  folder_path: string | null;    // NEW
  is_manual: boolean;            // NEW
  is_orphaned: boolean;          // NEW
}

export interface AlbumHierarchy {
  album: Album;
  children: AlbumHierarchy[];
  depth: number;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Album creation from folders
*For any* directory structure with photos, scanning should create an album for each folder that contains photos (directly or in subfolders).
**Validates: Requirements 1.1, 1.2**

### Property 2: Album naming from folders
*For any* folder scanned, the created album name should match the folder name.
**Validates: Requirements 1.3**

### Property 3: Unique album names for duplicate folders
*For any* directory structure with duplicate folder names in different paths, each should generate a unique album name.
**Validates: Requirements 1.4**

### Property 4: Parent-child relationship storage
*For any* nested folder structure, child albums should have their parent_id set to the parent album's ID.
**Validates: Requirements 2.1**

### Property 5: Album photo filtering
*For any* album selection, the filtered photos should include only photos with paths in that album's photo_paths, not from child albums.
**Validates: Requirements 2.5, 3.4**

### Property 6: Direct photo count
*For any* album with children, the photo count should equal the length of photo_paths, excluding child album photos.
**Validates: Requirements 3.5, 8.4**

### Property 7: Folder path storage
*For any* folder-based album, the folder_path field should contain the source folder's path.
**Validates: Requirements 4.1, 6.4**

### Property 8: Rescan updates hierarchy
*For any* modified folder structure, rescanning should update album relationships to match the new structure.
**Validates: Requirements 4.2**

### Property 9: Folder rename updates album
*For any* renamed folder, rescanning should update the corresponding album name.
**Validates: Requirements 4.3**

### Property 10: Deleted folder marks orphaned
*For any* deleted folder, rescanning should set is_orphaned to true for the corresponding album.
**Validates: Requirements 4.4**

### Property 11: New folders create albums
*For any* new subfolder added to a scanned directory, rescanning should create a new child album.
**Validates: Requirements 4.5**

### Property 12: Manual album distinction
*For any* manually created album, is_manual should be true and folder_path should be null.
**Validates: Requirements 5.1**

### Property 13: Mixed album retrieval
*For any* album query, the result should include both manual and folder-based albums.
**Validates: Requirements 5.2**

### Property 14: Manual album hierarchy support
*For any* manually created album with a parent, the parent_id should be set correctly.
**Validates: Requirements 5.3**

### Property 15: Photo addition to folder-based albums
*For any* photo added to a folder-based album, it should appear in photo_paths.
**Validates: Requirements 5.4**

### Property 16: Manual photo preservation on rescan
*For any* manually added photo to a folder-based album, rescanning should preserve it even if not in the source folder.
**Validates: Requirements 5.5**

### Property 17: Hierarchy persistence
*For any* album hierarchy saved to the database, loading should restore the exact same structure.
**Validates: Requirements 6.1, 6.2**

### Property 18: Parent ID storage
*For any* album with a parent, the parent_id field should contain a valid album ID.
**Validates: Requirements 6.3**

### Property 19: Referential integrity
*For any* saved album hierarchy, all parent_id values should reference existing album IDs or be null.
**Validates: Requirements 6.5**

## Error Handling

### Backend Error Scenarios

1. **Invalid folder path during scan**
   - Validate path exists and is readable
   - Return user-friendly error message
   - Continue scanning other folders

2. **Circular parent-child relationships**
   - Detect cycles during hierarchy construction
   - Reject invalid hierarchy
   - Log error for debugging

3. **Orphaned parent references**
   - Validate parent_id references during load
   - Set parent_id to null if parent doesn't exist
   - Log warning

4. **Database constraint violations**
   - Handle foreign key violations gracefully
   - Provide clear error messages
   - Maintain data consistency

### Frontend Error Handling

1. **Failed album hierarchy load**
   - Display error message to user
   - Provide retry option
   - Fall back to flat album list

2. **Album selection errors**
   - Clear selection on error
   - Show toast notification
   - Log error details

## Testing Strategy

### Unit Testing

**Backend (Rust):**
- Test folder tree building with various directory structures
- Test album name generation with duplicates
- Test hierarchy validation logic
- Test orphaned album detection
- Test referential integrity checks

**Frontend (TypeScript):**
- Test album tree building from flat list
- Test expansion/collapse state management
- Test album filtering logic
- Test icon selection based on album type

### Property-Based Testing

Use `proptest` (Rust) and `fast-check` (TypeScript) for property-based tests:

**Backend Properties:**
- Generate random directory structures and verify album creation
- Generate hierarchies and verify persistence round-trip
- Generate folder modifications and verify rescan updates

**Frontend Properties:**
- Generate random album lists and verify tree construction
- Generate selection sequences and verify filtering

### Integration Testing

1. **End-to-end folder scanning**
   - Create test directory structure
   - Scan and verify albums created
   - Verify hierarchy matches folder structure

2. **Rescan workflow**
   - Initial scan
   - Modify folders (add, delete, rename)
   - Rescan and verify updates

3. **Mixed album management**
   - Create folder-based albums
   - Create manual albums
   - Verify both types work together

### Performance Testing

1. **Large hierarchy loading**
   - Test with 1000+ albums
   - Measure load time
   - Verify under 500ms target

2. **Deep nesting**
   - Test with 10+ levels of nesting
   - Verify UI remains responsive
   - Measure rendering performance

3. **Rescan performance**
   - Test incremental updates
   - Verify UI doesn't block
   - Measure update time

## Implementation Notes

### Phase 1: Data Model and Backend
1. Update Album model with new fields
2. Migrate existing albums to new schema
3. Implement folder scanner
4. Implement hierarchy persistence

### Phase 2: Album Management
1. Update album commands for hierarchy
2. Implement rescan logic
3. Add orphaned album detection
4. Add referential integrity validation

### Phase 3: Frontend UI
1. Create AlbumTree component
2. Implement expansion/collapse
3. Add album icons
4. Update album selection logic

### Phase 4: Integration and Polish
1. Integrate with existing gallery
2. Add tooltips and visual feedback
3. Performance optimization
4. Testing and bug fixes

### Migration Strategy

Existing albums need to be migrated to the new schema:

```rust
fn migrate_albums_to_hierarchical() -> Result<(), String> {
    let albums = load_legacy_albums()?;
    
    let migrated = albums.into_iter().map(|album| Album {
        id: album.id,
        name: album.name,
        photo_paths: album.photo_paths,
        created_at: album.created_at,
        parent_id: None,           // No parent for legacy albums
        folder_path: None,         // No folder path for legacy albums
        is_manual: true,           // Treat as manual albums
        is_orphaned: false,        // Not orphaned
    }).collect();
    
    save_albums_with_hierarchy(&migrated)?;
    Ok(())
}
```

## Security Considerations

1. **Path traversal prevention**
   - Validate all folder paths
   - Canonicalize paths before storage
   - Prevent access outside scanned directories

2. **SQL injection prevention**
   - Use parameterized queries
   - Validate album IDs
   - Sanitize folder paths

3. **Referential integrity**
   - Validate parent_id references
   - Prevent circular relationships
   - Handle orphaned references gracefully

## Performance Optimizations

1. **Lazy loading of child albums**
   - Load only visible albums initially
   - Load children on expansion

2. **Caching album hierarchy**
   - Cache tree structure in memory
   - Invalidate on changes

3. **Efficient filtering**
   - Index album_photos by album_id
   - Use database queries for filtering
   - Avoid loading all photos into memory

4. **Virtualized album list**
   - Render only visible albums
   - Use react-window for large lists
   - Maintain scroll position on updates
