# Design Document

## Overview

Multiple library support allows users to maintain separate photo collections with independent indexes, settings, and metadata. Each library is self-contained with its own database file, cache directory, and configuration.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  Application Layer                       │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  LibrarySwitcher │  │  LibraryManager              ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
┌─────────────────────────────────────────────────────────┐
│                  Library Manager (Rust)                  │
│  ┌──────────────────────────────────────────────────────┐│
│  │  Active Library Context                              ││
│  │  - index_path                                        ││
│  │  - cache_dir                                         ││
│  │  - settings                                          ││
│  └──────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
┌─────────────────────────────────────────────────────────┐
│                  File System                             │
│  ~/.picasero/                                            │
│    ├── libraries.json (library registry)                │
│    ├── library-1/                                        │
│    │   ├── index.json                                   │
│    │   ├── albums.json                                  │
│    │   ├── settings.json                                │
│    │   └── cache/                                        │
│    └── library-2/                                        │
│        ├── index.json                                    │
│        └── ...                                           │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: Library Manager

```rust
pub struct Library {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
    pub created_at: i64,
    pub last_opened: i64,
}

pub struct LibraryManager {
    libraries: Vec<Library>,
    active_library_id: Option<String>,
}

#[tauri::command]
fn create_library(name: String, path: String) -> Result<Library, String>

#[tauri::command]
fn switch_library(library_id: String) -> Result<(), String>

#[tauri::command]
fn get_libraries() -> Result<Vec<Library>, String>

#[tauri::command]
fn delete_library(library_id: String) -> Result<(), String>
```

### Frontend: Library Components

**LibrarySwitcher:** Dropdown showing all libraries
**LibraryManager:** Full library management UI
**LibraryIndicator:** Shows active library in header

## Data Models

### Library Registry

```json
{
    "libraries": [
        {
            "id": "uuid-1",
            "name": "Personal Photos",
            "root_path": "/Users/name/Pictures",
            "created_at": 1234567890,
            "last_opened": 1234567890
        }
    ],
    "last_active_library_id": "uuid-1"
}
```

## Correctness Properties

### Property 1: Library isolation
*For any* two libraries, changes to one library should not affect the other library's data.
**Validates: Requirements 3.1, 3.2**

### Property 2: Switch completeness
*For any* library switch operation, all state should be saved before loading the new library.
**Validates: Requirements 2.3, 2.4**

### Property 3: Library uniqueness
*For any* library name, it should be unique across all libraries.
**Validates: Requirements 1.5**

## Error Handling

- Library path inaccessible: Show error, don't switch
- Corrupted library index: Offer to rebuild or delete
- Last library deleted: Prompt to create new library
- Switch during operations: Queue switch after completion

## Testing Strategy

### Unit Tests
- Test library creation and deletion
- Test library switching logic
- Test library isolation
- Test registry persistence

### Integration Tests
- Test full library lifecycle
- Test switching with active operations
- Test library import/export
- Test performance with multiple large libraries

## Implementation Details

### Library Directory Structure

```
~/.picasero/
  ├── libraries.json          # Registry of all libraries
  ├── library-{uuid}/
  │   ├── index.json          # Photo index
  │   ├── albums.json         # Album definitions
  │   ├── settings.json       # Library-specific settings
  │   ├── cache/              # Thumbnail cache
  │   └── metadata/           # Additional metadata
```

### Library Switching Process

1. Save current library state
2. Close current library resources
3. Load new library registry
4. Initialize new library context
5. Load new library index
6. Update UI with new library data

### Performance Considerations

- Lazy load library metadata (only when needed)
- Cache library statistics
- Async library switching (show loading state)
- Optimize index loading for large libraries

## Future Enhancements

1. Library sync across devices
2. Shared libraries (multi-user)
3. Library templates
4. Automatic library organization
5. Library merge functionality
