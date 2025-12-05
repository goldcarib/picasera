# Design Document

## Overview

The photo rating system allows users to assign 1-5 star ratings to photos for quality assessment and organization. Ratings are displayed on thumbnails, editable on hover, visible in fullscreen viewer, and filterable from the toolbar. The system is designed to be fast, intuitive, and visually appealing.

## Architecture

### Data Flow

```
User Action (Click Star)
    ↓
StarRating Component
    ↓
Tauri Command (set_photo_rating)
    ↓
Database (UPDATE photos SET rating = ?)
    ↓
Update Store (Zustand)
    ↓
UI Refresh (Show new rating)
```

### Database Schema

```sql
-- Add rating column to existing photos table
ALTER TABLE photos ADD COLUMN rating INTEGER DEFAULT 0;

-- Index for fast filtering and sorting
CREATE INDEX idx_photos_rating ON photos(rating);

-- Rating values:
-- 0 = Unrated
-- 1-5 = Star rating
```

## Components and Interfaces

### Frontend Components

#### 1. StarRating
**Purpose:** Interactive star rating widget

**Props:**
```typescript
interface StarRatingProps {
  rating: number;              // Current rating (0-5)
  onChange?: (rating: number) => void;  // Callback when rating changes
  readonly?: boolean;          // Display only, no interaction
  size?: 'small' | 'medium' | 'large';
  showCount?: boolean;         // Show number next to stars
  hoverPreview?: boolean;      // Show preview on hover
}
```

**Features:**
- 5 clickable stars
- Hover preview (highlights stars up to hover position)
- Click to set rating
- Click same star to clear rating
- Keyboard support (1-5 keys, 0 to clear)
- Smooth animations

#### 2. RatingOverlay
**Purpose:** Hover overlay on photo thumbnails for quick rating

**Props:**
```typescript
interface RatingOverlayProps {
  photo: Photo;
  onRatingChange: (rating: number) => void;
  visible: boolean;
}
```

**Features:**
- Appears on hover over photo
- Semi-transparent background
- Star rating widget
- Saves immediately on click
- Fades in/out smoothly

#### 3. RatingFilter
**Purpose:** Toolbar filter for filtering by rating

**Props:**
```typescript
interface RatingFilterProps {
  selectedRating: RatingFilterOption | null;
  onRatingSelect: (option: RatingFilterOption | null) => void;
  photoStats: RatingStats;
}

type RatingFilterOption = 
  | '5-stars'
  | '4-plus'
  | '3-plus'
  | '2-plus'
  | '1-plus'
  | 'unrated';

interface RatingStats {
  unrated: number;
  oneStar: number;
  twoStar: number;
  threeStar: number;
  fourStar: number;
  fiveStar: number;
}
```

**Features:**
- Dropdown with rating options
- Shows count for each rating level
- Visual star representation
- "Clear filter" option

#### 4. BatchRatingDialog
**Purpose:** Dialog for rating multiple photos at once

**Props:**
```typescript
interface BatchRatingDialogProps {
  photoCount: number;
  onRatingSelect: (rating: number) => Promise<void>;
  onClose: () => void;
}
```

**Features:**
- Shows number of photos being rated
- Large star rating widget
- Confirm and Cancel buttons
- Progress indicator during save

### Backend Commands

#### 1. set_photo_rating
```rust
#[tauri::command]
pub fn set_photo_rating(
    photo_path: String,
    rating: i32
) -> Result<(), String>
```

**Logic:**
1. Validate rating (0-5)
2. Update photos table: `UPDATE photos SET rating = ? WHERE path = ?`
3. Return success/error

#### 2. batch_set_rating
```rust
#[tauri::command]
pub fn batch_set_rating(
    photo_paths: Vec<String>,
    rating: i32
) -> Result<usize, String>
```

**Logic:**
1. Validate rating (0-5)
2. Start transaction
3. Update each photo in batch
4. Commit transaction
5. Return count of updated photos

#### 3. get_rating_statistics
```rust
#[tauri::command]
pub fn get_rating_statistics() -> Result<RatingStats, String>
```

**Logic:**
1. Query: `SELECT rating, COUNT(*) FROM photos GROUP BY rating`
2. Build RatingStats struct
3. Return statistics

## Data Models

### TypeScript Types

```typescript
// Add to Photo interface
export interface Photo {
  // ... existing fields ...
  rating: number;  // 0-5
}

export interface RatingStats {
  unrated: number;
  oneStar: number;
  twoStar: number;
  threeStar: number;
  fourStar: number;
  fiveStar: number;
  total: number;
}

export type RatingFilterOption = 
  | '5-stars'
  | '4-plus'
  | '3-plus'
  | '2-plus'
  | '1-plus'
  | 'unrated';
```

### Rust Structs

```rust
// Rating already part of Photo struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    // ... existing fields ...
    pub rating: i32,  // 0-5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingStats {
    pub unrated: i32,
    pub one_star: i32,
    pub two_star: i32,
    pub three_star: i32,
    pub four_star: i32,
    pub five_star: i32,
    pub total: i32,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Rating persistence
*For any* photo and rating value (0-5), after setting a rating, retrieving that photo SHALL return the same rating value.

**Validates: Requirements 1.3**

### Property 2: Rating bounds
*For any* rating operation, the system SHALL only accept values between 0 and 5 inclusive, rejecting all other values.

**Validates: Requirements 8.1**

### Property 3: Filter correctness
*For any* rating filter option, the filtered results SHALL contain only photos matching the filter criteria (e.g., "4+" shows only 4 and 5 star photos).

**Validates: Requirements 3.2, 3.3, 3.4**

### Property 4: Batch consistency
*For any* set of photos, when batch rating is applied, all photos SHALL receive the same rating atomically (all succeed or all fail).

**Validates: Requirements 4.3**

### Property 5: Statistics accuracy
*For any* library state, the sum of all rating statistics SHALL equal the total number of photos.

**Validates: Requirements 5.1, 5.2**

### Property 6: Search correctness
*For any* rating search query (e.g., "rating:5"), results SHALL include all and only photos with that rating.

**Validates: Requirements 6.1, 6.2**

## Error Handling

### Frontend Errors
- **Invalid rating:** Validate 0-5 before sending to backend
- **Network errors:** Show toast notification with retry option
- **Batch operation failures:** Show which photos succeeded/failed

### Backend Errors
- **Database errors:** Return user-friendly error messages
- **Invalid photo path:** Return "Photo not found" error
- **Transaction failures:** Rollback and return error

## Testing Strategy

### Unit Tests

1. **Rating validation:**
   - Test valid ratings (0-5)
   - Test invalid ratings (negative, >5)
   - Test boundary values

2. **Database operations:**
   - Test rating update
   - Test rating retrieval
   - Test batch updates
   - Test statistics calculation

3. **Filter logic:**
   - Test each filter option
   - Test filter combinations
   - Test unrated filter

### Integration Tests

1. **End-to-end rating:**
   - Set rating on photo
   - Verify rating appears in UI
   - Filter by rating
   - Verify photo appears in results

2. **Batch operations:**
   - Select multiple photos
   - Set rating in batch
   - Verify all photos have rating

3. **Fullscreen rating:**
   - Open photo in fullscreen
   - Change rating
   - Verify thumbnail updates

## UI/UX Design

### Star Rating Widget

```
Unrated:  ☆ ☆ ☆ ☆ ☆
1 Star:   ★ ☆ ☆ ☆ ☆
2 Stars:  ★ ★ ☆ ☆ ☆
3 Stars:  ★ ★ ★ ☆ ☆
4 Stars:  ★ ★ ★ ★ ☆
5 Stars:  ★ ★ ★ ★ ★

Hover (3rd star):  ★ ★ ★̲ ☆ ☆  (underlined = hover)
```

### Thumbnail Overlay (on hover)

```
┌─────────────────┐
│                 │
│     Photo       │
│                 │
│  ★ ★ ★ ☆ ☆     │  ← Rating overlay
└─────────────────┘
```

### Fullscreen Viewer

```
┌──────────────────────────────────────┐
│  [<] Photo.jpg [>]              [X]  │
│                                      │
│  Rating: ★ ★ ★ ★ ☆                  │  ← Prominent display
│                                      │
│         [Large Photo Display]        │
│                                      │
└──────────────────────────────────────┘
```

### Rating Filter Dropdown

```
┌─────────────────────────────┐
│ Filter by Rating            │
├─────────────────────────────┤
│ ★ ★ ★ ★ ★  5 Stars (42)    │
│ ★ ★ ★ ★ +  4+ Stars (156)  │
│ ★ ★ ★ +    3+ Stars (389)  │
│ ★ ★ +      2+ Stars (521)  │
│ ★ +        1+ Stars (634)  │
│ ☆          Unrated (128)    │
├─────────────────────────────┤
│ Clear Filter                │
└─────────────────────────────┘
```

### Batch Rating Dialog

```
┌─────────────────────────────────────┐
│  Rate 15 Photos                 [X] │
├─────────────────────────────────────┤
│                                     │
│  Select Rating:                     │
│                                     │
│      ★ ★ ★ ★ ★                     │
│   (Click to rate 1-5 stars)        │
│                                     │
│         [Cancel]  [Apply]           │
└─────────────────────────────────────┘
```

## Performance Considerations

### Database Optimization
- Add index on rating column for fast filtering
- Use single UPDATE query for batch operations
- Include rating in main photo query (no JOIN needed)
- Cache rating statistics (refresh on rating change)

### Frontend Optimization
- Debounce hover rating display (100ms)
- Batch UI updates when rating multiple photos
- Use CSS for star rendering (not images)
- Memoize filtered photo lists

### Scalability
- System should handle rating 1000+ photos in batch
- Filter should complete in <50ms
- Rating change should update UI in <100ms
- Statistics calculation should complete in <200ms

## Migration Strategy

### Database Migration

```rust
pub fn migrate_add_rating_column() -> Result<(), String> {
    let db = Database::new()?;
    
    // Add rating column if it doesn't exist
    db.conn.execute(
        "ALTER TABLE photos ADD COLUMN IF NOT EXISTS rating INTEGER DEFAULT 0",
        []
    ).map_err(|e| format!("Failed to add rating column: {}", e))?;
    
    // Create index for fast filtering
    db.conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_photos_rating ON photos(rating)",
        []
    ).map_err(|e| format!("Failed to create rating index: {}", e))?;
    
    Ok(())
}
```

### Backward Compatibility
- Existing photos default to rating = 0 (unrated)
- No data loss - just adds new column
- Old app versions ignore rating column

## Keyboard Shortcuts

```
Gallery View:
- 1-5: Rate selected photo(s)
- 0: Clear rating

Fullscreen Viewer:
- 1-5: Rate current photo
- 0: Clear rating
- Shift+1-5: Rate and advance to next photo
```

## Accessibility

- Star buttons have aria-labels ("Rate 1 star", "Rate 2 stars", etc.)
- Keyboard navigation supported
- Screen reader announces current rating
- Sufficient color contrast for stars
- Focus indicators on star buttons

## Future Enhancements

1. **Half-star ratings:** Support 0.5 increments (1.5, 2.5, etc.)
2. **Rating history:** Track when ratings were changed
3. **Auto-rating:** AI-suggested ratings based on image quality
4. **Rating presets:** Quick buttons for common workflows
5. **Rating export:** Include ratings in metadata export
6. **Smart collections:** Auto-update albums based on ratings
7. **Rating trends:** Show rating patterns over time
8. **Comparison mode:** Rate photos side-by-side
