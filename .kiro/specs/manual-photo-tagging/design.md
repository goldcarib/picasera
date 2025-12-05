# Design Document

## Overview

The manual photo tagging system allows users to add custom keywords (tags) and organize them into categories. Tags are searchable from the main search field and can be used to filter photos. The system is designed to be fast, intuitive, and scalable to large photo libraries.

## Architecture

### Data Flow

```
User Action (Right-click → Edit Tags)
    ↓
TagEditorDialog (React Component)
    ↓
Tauri Command (save_photo_tags)
    ↓
Database (SQLite - tags, photo_tags tables)
    ↓
Update Store (Zustand)
    ↓
UI Refresh (Show new tags)
```

### Database Schema

```sql
-- Tags table (normalized - each tag stored once)
CREATE TABLE tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    category TEXT,
    usage_count INTEGER DEFAULT 0,
    created_at INTEGER NOT NULL
);

-- Photo-Tag associations (many-to-many)
CREATE TABLE photo_tags (
    photo_path TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (photo_path, tag_id),
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

-- Indexes for fast queries
CREATE INDEX idx_photo_tags_photo ON photo_tags(photo_path);
CREATE INDEX idx_photo_tags_tag ON photo_tags(tag_id);
CREATE INDEX idx_tags_name ON tags(name);
CREATE INDEX idx_tags_category ON tags(category);
```

## Components and Interfaces

### Frontend Components

#### 1. TagEditorDialog
**Purpose:** Modal dialog for adding/editing tags on photos

**Props:**
```typescript
interface TagEditorDialogProps {
  photoPath: string | string[];  // Single photo or array for batch
  currentTags: string[];          // Existing tags
  onSave: (tags: string[], categories: Map<string, string>) => Promise<void>;
  onClose: () => void;
}
```

**Features:**
- Comma-separated tag input
- Autocomplete suggestions from existing tags
- Category dropdown for each tag
- Visual tag chips showing current tags
- Batch editing indicator when multiple photos selected

#### 2. TagChip
**Purpose:** Visual representation of a tag

**Props:**
```typescript
interface TagChipProps {
  tag: string;
  category?: string;
  onRemove?: () => void;
  onClick?: () => void;
  size?: 'small' | 'medium';
}
```

#### 3. TagFilter
**Purpose:** Filter bar component for filtering by tags

**Props:**
```typescript
interface TagFilterProps {
  selectedTags: string[];
  onTagsSelect: (tags: string[]) => void;
  availableTags: Tag[];
}
```

#### 4. TagTooltip
**Purpose:** Shows tags when hovering over photo

**Props:**
```typescript
interface TagTooltipProps {
  tags: Tag[];
  maxVisible?: number;
}
```

### Backend Commands

#### 1. save_photo_tags
```rust
#[tauri::command]
pub fn save_photo_tags(
    photo_path: String,
    tags: Vec<String>,
    categories: HashMap<String, String>
) -> Result<(), String>
```

**Logic:**
1. Start transaction
2. For each tag:
   - Check if tag exists in `tags` table
   - If not, create it with generated ID
   - Update usage_count
3. Delete existing photo_tags for this photo
4. Insert new photo_tags associations
5. Commit transaction

#### 2. get_photo_tags
```rust
#[tauri::command]
pub fn get_photo_tags(photo_path: String) -> Result<Vec<Tag>, String>
```

#### 3. search_tags
```rust
#[tauri::command]
pub fn search_tags(query: String) -> Result<Vec<Tag>, String>
```

**Logic:**
- Search tags.name with LIKE query
- Order by usage_count DESC
- Limit to top 20 results

#### 4. get_all_tags
```rust
#[tauri::command]
pub fn get_all_tags() -> Result<Vec<Tag>, String>
```

#### 5. batch_save_tags
```rust
#[tauri::command]
pub fn batch_save_tags(
    photo_paths: Vec<String>,
    tags_to_add: Vec<String>,
    tags_to_remove: Vec<String>,
    categories: HashMap<String, String>
) -> Result<(), String>
```

## Data Models

### TypeScript Types

```typescript
export interface Tag {
  id: string;
  name: string;
  category?: string;
  usage_count: number;
  created_at: number;
}

export interface PhotoTag {
  photo_path: string;
  tag_id: string;
  tag_name: string;
  category?: string;
  created_at: number;
}

// Add to Photo interface
export interface Photo {
  // ... existing fields ...
  tags?: Tag[];  // Loaded with photo
}
```

### Rust Structs

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub usage_count: i32,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoTag {
    pub photo_path: String,
    pub tag_id: String,
    pub created_at: i64,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Tag persistence
*For any* photo and set of tags, after saving tags to a photo, retrieving that photo's tags SHALL return the same set of tags.

**Validates: Requirements 1.4**

### Property 2: Tag normalization
*For any* tag name, the system SHALL store it only once in the tags table, regardless of how many photos use it.

**Validates: Requirements 8.4**

### Property 3: Search completeness
*For any* tag name, searching for that tag SHALL return all photos that have been tagged with it.

**Validates: Requirements 3.2**

### Property 4: Batch operation consistency
*For any* set of photos, when adding a tag in batch mode, all photos SHALL receive the tag atomically (all succeed or all fail).

**Validates: Requirements 5.3**

### Property 5: Autocomplete accuracy
*For any* partial tag name, autocomplete suggestions SHALL only include tags that start with or contain that partial name.

**Validates: Requirements 4.1**

### Property 6: Category preservation
*For any* tag with a category, deleting the category SHALL preserve the tag but remove its category assignment.

**Validates: Requirements 2.5**

### Property 7: Orphan cleanup
*For any* photo that is deleted, all associated photo_tags entries SHALL be automatically removed via CASCADE delete.

**Validates: Requirements 8.5**

## Error Handling

### Frontend Errors
- **Network/Tauri errors:** Show toast notification with retry option
- **Invalid input:** Validate tags before sending to backend (no empty tags, max length)
- **Batch operation partial failure:** Show which photos succeeded/failed

### Backend Errors
- **Database errors:** Return user-friendly error messages
- **Transaction failures:** Rollback and return error
- **Foreign key violations:** Handle gracefully (photo doesn't exist)

## Testing Strategy

### Unit Tests

1. **Tag parsing:**
   - Test comma-separated input parsing
   - Test whitespace trimming
   - Test duplicate removal
   - Test empty tag filtering

2. **Database operations:**
   - Test tag creation and retrieval
   - Test photo-tag association
   - Test cascade deletes
   - Test transaction rollback

3. **Search functionality:**
   - Test exact tag matches
   - Test partial tag matches
   - Test category searches
   - Test case-insensitive search

### Integration Tests

1. **End-to-end tagging:**
   - Add tags to photo
   - Verify tags appear in UI
   - Search for tagged photo
   - Verify photo appears in results

2. **Batch operations:**
   - Select multiple photos
   - Add tags in batch
   - Verify all photos have tags
   - Remove tags in batch

3. **Autocomplete:**
   - Type partial tag
   - Verify suggestions appear
   - Select suggestion
   - Verify tag is added

## UI/UX Design

### Tag Editor Dialog

```
┌─────────────────────────────────────────┐
│  Edit Tags                          [X] │
├─────────────────────────────────────────┤
│                                         │
│  Photo: sunset.jpg                      │
│  (or "3 photos selected" for batch)    │
│                                         │
│  Tags:                                  │
│  ┌─────────────────────────────────┐   │
│  │ vacation, beach, sunset         │   │
│  │ [Autocomplete dropdown appears] │   │
│  └─────────────────────────────────┘   │
│                                         │
│  Current Tags:                          │
│  [vacation (Events)] [x]                │
│  [beach (Places)] [x]                   │
│  [sunset (Themes)] [x]                  │
│                                         │
│  Category for new tags:                 │
│  [Dropdown: Events, Places, Themes...] │
│  [+ Create New Category]                │
│                                         │
│         [Cancel]  [Save Tags]           │
└─────────────────────────────────────────┘
```

### Tag Display in Gallery

```
┌─────────────────┐
│                 │
│     Photo       │
│                 │
│  [vacation] [beach] │  ← Tags shown on hover
└─────────────────┘
```

### Tag Filter Bar

```
Filter by Tags: [vacation ▼] [beach ▼] [+ Add Tag]
```

### Search Integration

```
Search: "vacation"

Results:
- Filename matches: vacation_2023.jpg
- Tag matches: beach_sunset.jpg (tags: vacation, beach)
```

## Performance Considerations

### Database Optimization
- Use indexes on tag names and photo_path
- Batch insert photo_tags for multiple photos
- Use prepared statements for repeated queries
- Limit autocomplete results to 20 tags

### Frontend Optimization
- Debounce autocomplete queries (300ms)
- Cache tag list in Zustand store
- Lazy load tags (only when needed)
- Virtual scrolling for large tag lists

### Scalability
- System should handle 10,000+ unique tags
- System should handle 100+ tags per photo
- Search should complete in <100ms
- Tag editor should open in <50ms

## Migration Strategy

### Database Migration

```rust
pub fn migrate_add_tags_tables() -> Result<(), String> {
    let db = Database::new()?;
    
    // Create tags table
    db.conn.execute(
        "CREATE TABLE IF NOT EXISTS tags (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            category TEXT,
            usage_count INTEGER DEFAULT 0,
            created_at INTEGER NOT NULL
        )",
        []
    )?;
    
    // Create photo_tags table
    db.conn.execute(
        "CREATE TABLE IF NOT EXISTS photo_tags (
            photo_path TEXT NOT NULL,
            tag_id TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            PRIMARY KEY (photo_path, tag_id),
            FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
            FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
        )",
        []
    )?;
    
    // Create indexes
    db.conn.execute("CREATE INDEX IF NOT EXISTS idx_photo_tags_photo ON photo_tags(photo_path)", [])?;
    db.conn.execute("CREATE INDEX IF NOT EXISTS idx_photo_tags_tag ON photo_tags(tag_id)", [])?;
    db.conn.execute("CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name)", [])?;
    db.conn.execute("CREATE INDEX IF NOT EXISTS idx_tags_category ON tags(category)", [])?;
    
    Ok(())
}
```

## Future Enhancements

1. **Tag hierarchies:** Parent-child tag relationships
2. **Tag colors:** Visual color coding for categories
3. **Tag synonyms:** Map similar tags together
4. **Tag import/export:** Share tag systems between libraries
5. **Smart tagging:** AI-suggested tags based on image content
6. **Tag statistics:** Show most used tags, tag clouds
7. **Tag templates:** Predefined tag sets for common scenarios
