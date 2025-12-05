# Design Document

## Overview

The Background Color Extraction system enhances Picasero's color filtering feature by automatically extracting dominant colors from photos after the initial directory scan completes. This design separates the fast metadata extraction phase from the slower color analysis phase, ensuring users can browse photos immediately while color data is populated in the background.

The system consists of three main components:
1. **Parallel Scanner** - Fast metadata extraction using multi-threaded processing
2. **Background Color Worker** - Asynchronous color extraction service
3. **Progress UI** - Real-time status updates and filter availability management

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Frontend (React)                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │ GalleryView  │  │  FilterBar   │  │ ColorFilter  │      │
│  │              │  │  (Progress)  │  │  (Disabled)  │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
                          │ Tauri Events
                          │ (progress, complete)
┌─────────────────────────────────────────────────────────────┐
│                     Backend (Rust)                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │   Scanner    │  │ Color Worker │  │   Database   │      │
│  │  (Parallel)  │→ │ (Background) │→ │ (SQLite)     │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### Component Interaction Flow

```
1. User scans directory
   ↓
2. Scanner: Parallel metadata extraction (2-4 seconds)
   ↓
3. Return photos to frontend → Gallery displays immediately
   ↓
4. Auto-start ColorExtractionWorker in background
   ↓
5. Worker: Extract colors for photos without color data
   ↓
6. Emit progress events every 5 photos
   ↓
7. Save color data to database incrementally
   ↓
8. Emit completion event → Enable color filter
```

## Components and Interfaces

### 1. Parallel Scanner Enhancement

**File**: `src-tauri/src/indexer/scanner.rs`

**Purpose**: Extract metadata from multiple photos concurrently using thread pools

**Key Functions**:
```rust
/// Extract metadata for multiple photos in parallel
pub fn extract_metadata_parallel(paths: &[PathBuf]) -> Vec<Photo> {
    paths
        .par_iter()
        .filter_map(|path| extract_metadata(path).ok())
        .collect()
}
```

**Dependencies**:
- `rayon` - Parallel iterator library
- Existing `extract_metadata()` function
- Existing `scan_directory()` function

**Performance Target**: 4-8x faster than sequential processing

### 2. Color Extraction Worker

**File**: `src-tauri/src/color_extraction_worker.rs` (new)

**Purpose**: Background service for asynchronous color extraction

**Interface**:
```rust
pub struct ColorExtractionWorker {
    is_running: Arc<Mutex<bool>>,
    is_paused: Arc<Mutex<bool>>,
}

impl ColorExtractionWorker {
    pub fn new() -> Self;
    
    /// Start color extraction for photos without color data
    pub fn start(&self, app_handle: AppHandle) -> Result<(), String>;
    
    /// Pause extraction (saves progress)
    pub fn pause(&self) -> Result<(), String>;
    
    /// Resume extraction from saved state
    pub fn resume(&self, app_handle: AppHandle) -> Result<(), String>;
    
    /// Stop extraction gracefully
    pub fn stop(&self) -> Result<(), String>;
    
    /// Check if extraction is running
    pub fn is_running(&self) -> bool;
}
```

**Key Responsibilities**:
- Query database for photos without color data
- Extract colors using existing `color_extractor::extract_dominant_colors()`
- Save colors to database incrementally
- Emit progress events every 5 photos
- Handle errors gracefully (log and continue)
- Support pause/resume functionality
- Throttle processing (10ms delay between photos)

### 3. Enhanced Photo Commands

**File**: `src-tauri/src/commands/photo_commands.rs`

**Modifications**:
```rust
#[tauri::command]
pub async fn scan_directory_command(
    path: String, 
    window: Window
) -> Result<Vec<Photo>, String> {
    // 1. Scan directory (existing)
    // 2. Extract metadata in parallel (NEW)
    // 3. Return photos immediately
    // 4. Auto-start color extraction worker (NEW)
    
    // After returning photos:
    tokio::spawn(async move {
        let worker = ColorExtractionWorker::new();
        worker.start(window).await;
    });
    
    Ok(photos)
}
```

### 4. Color Extraction Commands

**File**: `src-tauri/src/commands/color_commands.rs`

**New Commands**:
```rust
/// Get color extraction status
#[tauri::command]
pub fn get_color_extraction_status() -> Result<ColorExtractionStatus, String>;

/// Pause color extraction
#[tauri::command]
pub fn pause_color_extraction() -> Result<(), String>;

/// Resume color extraction
#[tauri::command]
pub fn resume_color_extraction(window: Window) -> Result<(), String>;

/// Get count of photos without color data
#[tauri::command]
pub fn get_photos_without_colors() -> Result<usize, String>;
```

**Status Structure**:
```rust
#[derive(Debug, Clone, Serialize)]
pub struct ColorExtractionStatus {
    pub is_running: bool,
    pub is_paused: bool,
    pub completed: usize,
    pub total: usize,
    pub current_path: Option<String>,
}
```

### 5. Frontend State Management

**File**: `src/stores/appStore.ts`

**New State**:
```typescript
interface AppStore {
  // Existing state...
  
  // Color extraction status
  colorExtractionStatus: {
    isRunning: boolean;
    isPaused: boolean;
    completed: number;
    total: number;
    currentPath?: string;
  } | null;
  
  // Actions
  setColorExtractionStatus: (status: ColorExtractionStatus | null) => void;
}
```

### 6. Progress UI Component

**File**: `src/components/FilterBar.tsx`

**Enhancements**:
```typescript
// Show extraction progress
{colorExtractionStatus?.isRunning && (
  <div className="flex items-center gap-2 text-xs text-gray-400">
    <div className="w-2 h-2 bg-blue-500 rounded-full animate-pulse" />
    <span>
      Extracting colors: {colorExtractionStatus.completed}/{colorExtractionStatus.total}
    </span>
    {colorExtractionStatus.isPaused && (
      <span className="text-yellow-500">(Paused)</span>
    )}
  </div>
)}

// Disable color filter during extraction
<ColorFilter
  disabled={colorExtractionStatus?.isRunning && !allColorsExtracted}
  tooltip={
    colorExtractionStatus?.isRunning
      ? `Extracting colors: ${colorExtractionStatus.completed}/${colorExtractionStatus.total}`
      : undefined
  }
  // ... other props
/>
```

### 7. Settings Control Panel

**File**: `src/components/settings/IndexingTab.tsx`

**New Section**:
```typescript
<div className="space-y-4">
  <h3 className="text-lg font-medium">Color Extraction</h3>
  
  {colorExtractionStatus?.isRunning && (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <span>Progress: {completed}/{total}</span>
        <button onClick={handlePause}>
          {isPaused ? 'Resume' : 'Pause'}
        </button>
      </div>
      <div className="w-full bg-gray-700 rounded-full h-2">
        <div 
          className="bg-blue-500 h-2 rounded-full transition-all"
          style={{ width: `${(completed / total) * 100}%` }}
        />
      </div>
    </div>
  )}
  
  <button onClick={handleReExtractColors}>
    Re-extract All Colors
  </button>
</div>
```

## Data Models

### Photo Model Enhancement

**File**: `src-tauri/src/models.rs`

**Existing Structure** (no changes needed):
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub path: String,
    pub date_created: i64,
    pub width: u32,
    pub height: u32,
    pub dominant_colors: Option<Vec<RgbColor>>, // Already exists
    // ... other fields
}
```

### Database Schema

**File**: `src-tauri/src/schema.sql`

**Existing Tables** (no changes needed):
```sql
-- Photos table already has color support
CREATE TABLE IF NOT EXISTS photos (
    path TEXT PRIMARY KEY,
    -- ... other fields
);

-- Color data table already exists
CREATE TABLE IF NOT EXISTS photo_colors (
    photo_path TEXT NOT NULL,
    r INTEGER NOT NULL,
    g INTEGER NOT NULL,
    b INTEGER NOT NULL,
    position INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Index for fast color queries
CREATE INDEX IF NOT EXISTS idx_photo_colors_path 
ON photo_colors(photo_path);
```

### Query Functions

**File**: `src-tauri/src/repository.rs`

**New Functions**:
```rust
/// Get all photos without color data
pub fn get_photos_without_colors() -> Result<Vec<Photo>, String> {
    // Query photos where dominant_colors is NULL
}

/// Check if a photo has color data
pub fn has_color_data(photo_path: &str) -> Result<bool, String> {
    // Check if photo_colors table has entries for this path
}

/// Save color data for a single photo
pub fn save_photo_colors(
    photo_path: &str, 
    colors: &[RgbColor]
) -> Result<(), String> {
    // Insert into photo_colors table
    // Use INSERT OR REPLACE to handle re-extraction
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: No colors during initial scan
*For any* directory scan operation, when the scan completes, no photos in the returned set should have color data populated (dominant_colors should be None).
**Validates: Requirements 1.3**

### Property 2: Photos available immediately after scan
*For any* directory scan operation, when the scan completes, all discovered photos should be available in the application state immediately without waiting for color extraction.
**Validates: Requirements 1.5**

### Property 3: Auto-start color extraction after scan
*For any* directory scan operation, when the scan completes successfully, the color extraction worker should automatically start processing photos without color data.
**Validates: Requirements 2.1**

### Property 4: Only process photos without colors
*For any* color extraction run, only photos that lack color data in the database should be processed for color extraction.
**Validates: Requirements 2.3**

### Property 5: Colors saved immediately after extraction
*For any* photo that undergoes color extraction, the extracted color data should be immediately saved to the database before processing the next photo.
**Validates: Requirements 2.4**

### Property 6: Resume extraction after restart
*For any* application restart, if there are photos without color data in the database, the color extraction worker should automatically resume processing those photos.
**Validates: Requirements 2.5**

### Property 7: Progress events accuracy
*For any* color extraction run, the progress events emitted should accurately reflect the number of photos processed and the total count, with completed ≤ total at all times.
**Validates: Requirements 3.1**

### Property 8: Completion event emission
*For any* color extraction run, when all photos have been processed, a completion event should be emitted to the frontend.
**Validates: Requirements 3.4**

### Property 9: Color filter uses cached data
*For any* color filter query, the system should retrieve color data from the database cache and not perform real-time color extraction.
**Validates: Requirements 4.4**

### Property 10: Five colors stored per photo
*For any* photo that undergoes color extraction, exactly 5 dominant colors should be stored in the database (or fewer if the image has fewer distinct colors).
**Validates: Requirements 5.1**

### Property 11: Complete color data storage
*For any* extracted color, the stored data should contain valid RGB values (0-255) and a position index (0-4).
**Validates: Requirements 5.2**

### Property 12: Preserve colors on re-scan
*For any* photo that is re-scanned, if the file modification time is unchanged, the existing color data should be preserved and not re-extracted.
**Validates: Requirements 5.3**

### Property 13: Skip photos with existing colors
*For any* color extraction run, photos that already have color data in the database should be skipped and not re-processed.
**Validates: Requirements 5.5**

### Property 14: Graceful stop and save progress
*For any* color extraction run, when the application closes or extraction is stopped, the current progress should be saved and no data should be lost.
**Validates: Requirements 6.4**

### Property 15: Continue after extraction errors
*For any* set of photos including some that fail color extraction, the extraction process should continue processing remaining photos and not terminate early.
**Validates: Requirements 7.1**

### Property 16: Database write retry
*For any* database write failure during color extraction, the system should retry the operation up to 3 times before skipping that photo.
**Validates: Requirements 7.3**

### Property 17: Error event emission
*For any* color extraction run with repeated errors (3+ consecutive failures), an error event should be emitted to the frontend with failure details.
**Validates: Requirements 7.4**

### Property 18: Pause preserves state
*For any* color extraction run, when paused, the current progress should be saved and extraction should stop processing new photos.
**Validates: Requirements 8.2**

### Property 19: Resume continues from saved state
*For any* paused color extraction, when resumed, the extraction should continue from the last saved state without re-processing already completed photos.
**Validates: Requirements 8.3**

### Property 20: Re-scan triggers full extraction
*For any* re-scan operation, color extraction should be triggered for all photos regardless of existing color data.
**Validates: Requirements 8.4**

### Property 21: Clear database removes all colors
*For any* database clear operation, all color data should be removed and color extraction should restart on the next scan.
**Validates: Requirements 8.5**

## Error Handling

### Color Extraction Errors

**Scenarios**:
1. Image file corrupted or unreadable
2. Image format not supported by color extractor
3. Insufficient memory for image processing
4. File deleted during extraction

**Strategy**:
```rust
match color_extractor::extract_dominant_colors(photo_path, 5) {
    Ok(colors) => {
        // Save to database with retry logic
        for attempt in 1..=3 {
            match repository::save_photo_colors(&photo.path, &colors) {
                Ok(_) => break,
                Err(e) if attempt < 3 => {
                    eprintln!("DB write failed (attempt {}): {}", attempt, e);
                    thread::sleep(Duration::from_millis(100));
                }
                Err(e) => {
                    eprintln!("Failed to save colors after 3 attempts: {}", e);
                    error_count += 1;
                }
            }
        }
    }
    Err(e) => {
        eprintln!("Color extraction failed for {}: {}", photo.path, e);
        error_count += 1;
        
        // Emit error event if too many failures
        if error_count >= 3 {
            let _ = app_handle.emit("color-extraction-error", {
                "message": "Multiple color extraction failures",
                "count": error_count,
            });
        }
    }
}
```

### Database Errors

**Scenarios**:
1. Database locked by another process
2. Disk full
3. Database corruption

**Strategy**:
- Retry database operations up to 3 times with exponential backoff
- Log errors but continue processing
- Emit error events to frontend for user notification
- Gracefully degrade (skip problematic photos)

### Resource Exhaustion

**Scenarios**:
1. Out of memory
2. CPU overload
3. Disk I/O saturation

**Strategy**:
- Throttle processing with 10ms delay between photos
- Monitor system resources (future enhancement)
- Allow user to pause extraction
- Process photos sequentially (not in parallel) to limit memory usage

## Testing Strategy

### Unit Tests

**Scanner Tests**:
- Test parallel metadata extraction produces same results as sequential
- Test path validation and error handling
- Test file extension filtering

**Color Worker Tests**:
- Test worker starts and stops correctly
- Test pause/resume functionality
- Test progress tracking accuracy
- Test error handling and recovery

**Database Tests**:
- Test saving and retrieving color data
- Test querying photos without colors
- Test color data preservation on re-scan

### Property-Based Tests

The following property-based tests will be implemented using the `quickcheck` crate for Rust and appropriate testing libraries for TypeScript:

**Property 1: No colors during initial scan**
- Generate random directory structures
- Scan and verify no photos have color data
- **Feature: background-color-extraction, Property 1**

**Property 2: Photos available immediately**
- Scan directory and verify photos are returned before color extraction completes
- **Feature: background-color-extraction, Property 2**

**Property 3: Only process photos without colors**
- Create mix of photos with and without colors
- Verify extraction only processes photos without colors
- **Feature: background-color-extraction, Property 4**

**Property 4: Colors saved immediately**
- Extract colors for random photos
- Verify database contains color data immediately after extraction
- **Feature: background-color-extraction, Property 5**

**Property 5: Progress events accuracy**
- Monitor progress events during extraction
- Verify completed ≤ total at all times
- Verify final completed == total
- **Feature: background-color-extraction, Property 7**

**Property 6: Five colors stored**
- Extract colors for random photos
- Verify exactly 5 colors (or fewer) stored per photo
- **Feature: background-color-extraction, Property 10**

**Property 7: Preserve colors on re-scan**
- Scan photos, extract colors
- Re-scan without modifying files
- Verify color data unchanged
- **Feature: background-color-extraction, Property 12**

**Property 8: Pause and resume**
- Start extraction, pause at random point
- Resume and verify continues from saved state
- **Feature: background-color-extraction, Property 18, 19**

**Property 9: Continue after errors**
- Include corrupted files in test set
- Verify extraction continues for valid files
- **Feature: background-color-extraction, Property 15**

### Integration Tests

**End-to-End Flow**:
1. Scan directory with 100 photos
2. Verify photos appear in gallery immediately
3. Verify color extraction starts automatically
4. Monitor progress events
5. Verify color filter becomes available after completion
6. Test color filtering functionality

**Pause/Resume Flow**:
1. Start color extraction
2. Pause after 50% completion
3. Restart application
4. Verify extraction resumes from 50%
5. Verify completion

**Error Recovery Flow**:
1. Include corrupted images in test directory
2. Verify extraction continues despite errors
3. Verify error events are emitted
4. Verify valid photos have color data

### Performance Tests

**Parallel Scanning**:
- Measure scan time with 1000 photos
- Compare sequential vs parallel (expect 4-8x improvement)
- Target: < 5 seconds for 1000 photos

**Color Extraction**:
- Measure extraction time per photo (expect 50-200ms)
- Measure total time for 1000 photos (expect 50-200 seconds)
- Verify UI remains responsive during extraction

**Database Performance**:
- Measure color data query time (expect < 1ms per photo)
- Test with 10,000+ photos
- Verify filter response time < 100ms

## Performance Optimization

### Parallel Metadata Extraction

**Current**: Sequential processing (~10-15 seconds for 1000 photos)
**Target**: Parallel processing (~2-4 seconds for 1000 photos)

**Implementation**:
```rust
use rayon::prelude::*;

let photos: Vec<Photo> = image_paths
    .par_iter()
    .filter_map(|path| extract_metadata(path).ok())
    .collect();
```

**Benefits**:
- 4-8x faster on multi-core CPUs
- Better CPU utilization
- Faster time-to-first-photo

### Throttled Color Extraction

**Strategy**: Add small delay between photos to prevent CPU saturation

**Implementation**:
```rust
for photo in photos_to_process {
    // Extract colors
    extract_and_save_colors(&photo);
    
    // Small delay to prevent overwhelming system
    thread::sleep(Duration::from_millis(10));
}
```

**Benefits**:
- Maintains UI responsiveness
- Prevents system slowdown
- Allows other processes to run

### Incremental Database Writes

**Strategy**: Save color data immediately after extraction (not in batch)

**Benefits**:
- Progress is never lost
- Faster recovery from crashes
- Enables pause/resume functionality

**Trade-off**: More database writes, but SQLite handles this efficiently

### Database Indexing

**Existing Indexes**:
```sql
CREATE INDEX idx_photo_colors_path ON photo_colors(photo_path);
```

**Query Optimization**:
- Use indexed queries for photos without colors
- Use prepared statements for repeated queries
- Batch color data inserts where possible

## Security Considerations

### Path Validation

All photo paths must be validated before processing:
```rust
let validated_path = validate_path(&path)?;
```

### Resource Limits

- Limit concurrent color extractions (sequential processing)
- Throttle processing to prevent CPU exhaustion
- Monitor memory usage (future enhancement)

### Error Information

- Don't expose internal paths in error messages to frontend
- Log detailed errors server-side only
- Provide user-friendly error messages

## Future Enhancements

### Adaptive Throttling

Monitor system resources and adjust extraction speed dynamically:
- Slow down if CPU > 80%
- Pause if memory > 90%
- Speed up if system is idle

### Parallel Color Extraction

Currently sequential to limit resource usage. Future enhancement:
- Extract colors for multiple photos in parallel
- Use thread pool with configurable size
- Monitor memory usage to prevent exhaustion

### Smart Prioritization

Extract colors for visible photos first:
- Prioritize photos in current view
- Extract colors for recently viewed photos
- Background extraction for rest of library

### Color Extraction Quality Settings

Allow users to choose extraction quality:
- Fast: Smaller sample size, fewer colors
- Balanced: Current implementation
- High Quality: Larger sample size, more accurate colors

### Progress Persistence

Save extraction progress to database:
- Resume after crashes
- Show progress across sessions
- Track extraction history

## Implementation Notes

### Rayon Configuration

```rust
// Configure rayon thread pool
rayon::ThreadPoolBuilder::new()
    .num_threads(num_cpus::get())
    .build_global()
    .unwrap();
```

### Event Emission

```rust
// Emit progress every 5 photos
if processed % 5 == 0 {
    let _ = app_handle.emit("color-extraction-progress", {
        "completed": processed,
        "total": total,
        "current_path": photo.path,
    });
}
```

### Frontend Event Listeners

```typescript
// Listen for progress events
useEffect(() => {
  const unlisten = listen('color-extraction-progress', (event) => {
    setColorExtractionStatus(event.payload);
  });
  
  return () => {
    unlisten.then(fn => fn());
  };
}, []);
```

### Database Queries

```rust
// Get photos without colors
pub fn get_photos_without_colors() -> Result<Vec<Photo>, String> {
    let conn = get_connection()?;
    
    let mut stmt = conn.prepare(
        "SELECT * FROM photos 
         WHERE path NOT IN (SELECT DISTINCT photo_path FROM photo_colors)"
    )?;
    
    let photos = stmt.query_map([], |row| {
        // Map row to Photo struct
    })?;
    
    Ok(photos.collect()?)
}
```

## Migration Strategy

### Phase 1: Add Parallel Processing
- Update scanner to use rayon
- Test with existing codebase
- No breaking changes

### Phase 2: Implement Color Worker
- Create ColorExtractionWorker
- Add auto-start after scan
- Add progress events

### Phase 3: Update UI
- Add progress indicator to FilterBar
- Disable color filter during extraction
- Add pause/resume controls in Settings

### Phase 4: Testing and Optimization
- Run property-based tests
- Performance testing with large libraries
- Optimize based on results

## Success Criteria

- ✅ Initial scan completes in < 5 seconds for 1000 photos
- ✅ Photos appear in gallery immediately after scan
- ✅ Color extraction runs in background without blocking UI
- ✅ Progress indicator shows accurate status
- ✅ Color filter becomes available automatically after extraction
- ✅ Extraction can be paused and resumed
- ✅ Errors are handled gracefully without crashing
- ✅ Color data persists across application restarts
- ✅ Re-scans preserve existing color data for unchanged files
- ✅ All property-based tests pass
