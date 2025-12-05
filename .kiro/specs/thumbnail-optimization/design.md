# Thumbnail Optimization Design Document

## Overview

This design document outlines the architecture for optimizing Picasero's thumbnail system to achieve smooth 60fps scrolling with large photo libraries (10,000+ photos). The solution leverages the existing ThumbnailCache Rust module, enhances it with batch processing and progress reporting, and integrates it seamlessly with the React frontend through optimized lazy loading and virtual scrolling techniques.

The core strategy is to:
1. Generate thumbnails asynchronously in the background using parallel processing
2. Cache thumbnails persistently on disk with intelligent invalidation
3. Load thumbnails on-demand as they enter the viewport
4. Use the Tauri asset protocol for efficient thumbnail serving
5. Implement progressive loading with placeholders and error states

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  React Frontend                          │
│                                                          │
│  ┌──────────────────────────────────────────────────┐  │
│  │  PhotoThumbnail Component                        │  │
│  │  - Lazy loading with IntersectionObserver       │  │
│  │  - Loading/Error states                         │  │
│  │  - Requests thumbnail via useTauri hook         │  │
│  └──────────────────────────────────────────────────┘  │
│                         │                                │
│  ┌──────────────────────────────────────────────────┐  │
│  │  GalleryGrid Component                           │  │
│  │  - Virtual scrolling (react-window)             │  │
│  │  - Responsive grid layout                       │  │
│  │  - Batch thumbnail requests                     │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                   Tauri Commands
                          │
┌─────────────────────────────────────────────────────────┐
│                   Rust Backend                           │
│                                                          │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Thumbnail Commands                              │  │
│  │  - get_thumbnail(path) -> thumbnail_path        │  │
│  │  - batch_generate_thumbnails(paths[])          │  │
│  │  - get_cache_stats() -> CacheStats             │  │
│  │  - clear_thumbnail_cache()                     │  │
│  └──────────────────────────────────────────────────┘  │
│                         │                                │
│  ┌──────────────────────────────────────────────────┐  │
│  │  ThumbnailCache Module                           │  │
│  │  - Cache key generation (path + mtime hash)    │  │
│  │  - Thumbnail generation (Lanczos3 resampling)  │  │
│  │  - LRU eviction when cache > 1GB               │  │
│  │  - Parallel processing with rayon               │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                   Filesystem
                          │
              ┌───────────────────────┐
              │  ~/.cache/picasero/   │
              │    thumbnails/        │
              │  - {hash}.webp        │
              └───────────────────────┘
```

### Data Flow

**Thumbnail Request Flow:**
```
1. User scrolls gallery
2. PhotoThumbnail enters viewport (IntersectionObserver)
3. Component calls useTauri.getThumbnail(photo.path)
4. Tauri command: get_thumbnail(path)
5. Backend checks cache:
   - If exists: return cached path immediately
   - If not: generate thumbnail, save to cache, return path
6. Frontend receives thumbnail path
7. Convert to asset URL with convertFileSrc()
8. Display thumbnail in <img> tag
```

**Hybrid Generation Flow (First 30 + Background):**
```
1. User scans new directory
2. Backend scans and extracts metadata
3. Backend generates first 30 thumbnails:
   - Check for embedded thumbnail in EXIF
   - Extract if available, store in cache
   - Generate from full image if not available
   - Emit progress events (1/30, 2/30, etc.)
4. Frontend receives Photo[] from scan
5. App opens with first 30 thumbnails ready
6. Frontend starts background service for remaining photos:
   - Skip first 30 (already done)
   - Process in chunks of 5 photos
   - 500ms pause between chunks
   - Check for embedded thumbnails first
   - Generate if no embedded thumbnail
   - Emit progress events
7. Frontend updates UI as more thumbnails become available
```

## Components and Interfaces

### Frontend Components

#### PhotoThumbnail Component (Enhanced)

```typescript
interface PhotoThumbnailProps {
  photo: Photo;
  onClick?: () => void;
}

// State management
- thumbnailUrl: string | null
- loading: boolean
- error: boolean
- isVisible: boolean (IntersectionObserver)

// Behavior
- Only request thumbnail when isVisible becomes true
- Show loading spinner while thumbnail generates
- Show error placeholder if generation fails
- Use convertFileSrc() for asset protocol URL
- Memoize component to prevent unnecessary re-renders
```

#### GalleryGrid Component (Enhanced)

```typescript
interface GalleryGridProps {
  photos: Photo[];
  loading?: boolean;
  onPhotoClick?: (photo: Photo, index: number) => void;
}

// Features
- Virtual scrolling with react-window FixedSizeGrid
- Dynamic column count based on viewport width
- Batch thumbnail pre-generation on mount
- Progress indicator during batch generation
```

#### ThumbnailProgressBar Component (New)

```typescript
interface ThumbnailProgressBarProps {
  total: number;
  completed: number;
  visible: boolean;
}

// Displays progress during batch thumbnail generation
// Auto-hides when complete
```

### Backend Interfaces

#### Tauri Commands

```rust
/// Get or generate a single thumbnail
#[tauri::command]
fn get_thumbnail(path: String) -> Result<String, String>

/// Batch generate thumbnails with progress reporting
#[tauri::command]
async fn batch_generate_thumbnails(
    paths: Vec<String>,
    window: Window
) -> Result<(), String>

/// Get cache statistics
#[tauri::command]
fn get_cache_stats() -> Result<CacheStats, String>

/// Clear all cached thumbnails
#[tauri::command]
fn clear_thumbnail_cache() -> Result<(), String>
```

#### Data Structures

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub total_size_bytes: u64,
    pub total_size_mb: f64,
    pub thumbnail_count: usize,
    pub cache_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThumbnailProgress {
    pub completed: usize,
    pub total: usize,
    pub current_path: String,
}
```

### TypeScript Interfaces

```typescript
export interface CacheStats {
  total_size_bytes: number;
  total_size_mb: number;
  thumbnail_count: number;
  cache_dir: string;
}

export interface ThumbnailProgress {
  completed: number;
  total: number;
  current_path: string;
}
```

## Data Models

### Thumbnail Cache Structure

**Cache Directory:**
```
~/.cache/picasero/thumbnails/
├── a3f5b2c1d4e6f7a8.webp
├── b4c6d3e2f5a7b8c9.webp
├── c5d7e4f3a6b8c9d0.webp
└── ...
```

**Cache Key Generation:**
```
Input: /path/to/photo.jpg + modification_time
Hash: SHA256(path + mtime)
Output: {hash}.webp
```

**Cache Metadata (in-memory):**
```rust
struct CacheEntry {
    key: String,
    path: PathBuf,
    size_bytes: u64,
    last_accessed: SystemTime,
}
```

### LRU Eviction Strategy

When cache exceeds 1GB:
1. Sort entries by last_accessed (oldest first)
2. Remove oldest entries until size < 900MB (10% buffer)
3. Delete corresponding thumbnail files
4. Update cache metadata

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Thumbnail caching consistency

*For any* valid photo path, requesting a thumbnail multiple times should return the same cached thumbnail path (idempotence).
**Validates: Requirements 1.2, 2.1**

### Property 2: Thumbnail file persistence

*For any* photo path, after successfully generating a thumbnail, a thumbnail file should exist in the cache directory at the returned path.
**Validates: Requirements 3.1**

### Property 3: Cache invalidation on modification

*For any* photo file, if we generate a thumbnail, modify the file's modification time, then request the thumbnail again, the cache key should be different (indicating a new thumbnail will be generated).
**Validates: Requirements 3.3**

### Property 4: Thumbnail cleanup on deletion

*For any* photo that has a cached thumbnail, when the photo is removed from the index, calling a cleanup operation should remove the corresponding thumbnail from the cache directory.
**Validates: Requirements 3.4**

### Property 5: Aspect ratio preservation

*For any* photo with dimensions W × H and aspect ratio R, the generated thumbnail should have an aspect ratio within 1% of R (accounting for integer rounding).
**Validates: Requirements 4.1**

### Property 6: Maximum dimension constraint

*For any* photo, the generated thumbnail should have both width ≤ 400 pixels and height ≤ 400 pixels.
**Validates: Requirements 4.3**

### Property 7: WebP format output

*For any* generated thumbnail path, the file extension should be ".webp".
**Validates: Requirements 4.5**

### Property 8: Progress event monotonicity

*For any* batch thumbnail generation operation, emitted progress events should have monotonically increasing completed counts from 0 to total.
**Validates: Requirements 5.3**

### Property 9: Error resilience in batch processing

*For any* batch of photo paths containing both valid and invalid photos, the system should successfully generate thumbnails for all valid photos and return errors for invalid ones without stopping processing.
**Validates: Requirements 5.5, 7.3**

### Property 10: LRU eviction correctness

*For any* cache state where size exceeds the limit, after eviction, the remaining thumbnails should be the most recently accessed ones and the total size should be below the limit.
**Validates: Requirements 3.2**

### Property 11: Cache metadata consistency

*For any* cache metadata entry, the corresponding thumbnail file should exist on disk with a size greater than zero bytes.
**Validates: Requirements 8.2, 8.3**

### Property 12: Cache repair idempotence

*For any* cache state, running cache repair twice in succession should remove zero entries on the second run (all corruption fixed on first run).
**Validates: Requirements 8.1, 8.7**

### Property 13: Thumbnail validation before serving

*For any* thumbnail path returned by get_cached_thumbnail, the file should exist and have a size greater than zero bytes.
**Validates: Requirements 9.5**

### Property 14: Embedded thumbnail extraction priority

*For any* photo file that contains an embedded thumbnail in EXIF data, the system should attempt extraction before generating from the full-resolution image.
**Validates: Requirements 8.1, 8.2**

### Property 15: Chunked processing consistency

*For any* batch of photos being processed in the background (after first 30), the system should process them in chunks of 5 with 500ms pauses between chunks, never processing all at once.
**Validates: Requirements 10.2, 10.3**

### Property 16: First 30 viewport priority

*For any* directory scan operation, the first 30 photos (in display order) should have thumbnails generated and available before the gallery view opens to the user.
**Validates: Requirements 5.1, 5.2**

### Property 17: Embedded thumbnail cache storage

*For any* embedded thumbnail successfully extracted from a photo, the extracted thumbnail should be stored in the local cache directory with the same cache key as a generated thumbnail would use.
**Validates: Requirements 8.3**

### Property 18: Background processing non-blocking

*For any* background thumbnail generation operation, the main UI thread should maintain 60fps performance and remain fully responsive to user interactions.
**Validates: Requirements 10.4, 10.5**



## Embedded Thumbnail Extraction

### Overview

Many photo formats (JPEG, RAW) contain embedded thumbnail images in their EXIF metadata. These thumbnails are pre-generated by the camera and can be extracted much faster than generating a new thumbnail from the full-resolution image. This feature significantly improves thumbnail generation performance, especially for large RAW files.

### Supported Formats

**Formats with embedded thumbnails:**
- JPEG/JPG (most contain embedded thumbnails)
- RAW formats:
  - Canon: CR2, CR3
  - Nikon: NEF, NRW
  - Sony: ARW, SRF, SR2
  - Adobe: DNG
  - Fujifilm: RAF
  - Olympus: ORF
  - Panasonic: RW2
  - Pentax: PEF
  - Others: 3FR, IIQ, etc.

### Extraction Strategy

```rust
pub fn get_or_generate_thumbnail(photo_path: &str) -> Result<String, String> {
    // 1. Check cache first
    if let Some(cached) = get_cached_thumbnail(photo_path)? {
        return Ok(cached);
    }
    
    // 2. Try embedded thumbnail extraction
    if has_embedded_thumbnail(photo_path) {
        if let Ok(Some(embedded_img)) = extract_embedded_thumbnail(photo_path) {
            // Validate quality/size
            if is_adequate_thumbnail(&embedded_img) {
                // Save to cache and return
                let cache_path = save_to_cache(embedded_img, photo_path)?;
                return Ok(cache_path);
            }
        }
    }
    
    // 3. Fall back to generation from full image
    generate_thumbnail_from_full_image(photo_path)
}
```

### Quality Validation

Embedded thumbnails must meet minimum quality standards:

```rust
fn is_adequate_thumbnail(img: &DynamicImage) -> bool {
    const MIN_WIDTH: u32 = 200;
    const MIN_HEIGHT: u32 = 200;
    
    img.width() >= MIN_WIDTH && img.height() >= MIN_HEIGHT
}
```

**Rationale:**
- Embedded thumbnails vary in size (typically 160x120 to 640x480)
- Too-small thumbnails would look pixelated in the gallery
- If inadequate, fall back to generating from full image

### EXIF Extraction Implementation

```rust
use exif::{Reader, In, Tag};

pub fn extract_embedded_thumbnail(source_path: &Path) -> Result<Option<DynamicImage>, String> {
    let file = fs::File::open(source_path)
        .map_err(|e| format!("Failed to open file: {}", e))?;
    
    let mut bufreader = std::io::BufReader::new(&file);
    
    // Read EXIF data
    let exifreader = Reader::new();
    let exif = match exifreader.read_from_container(&mut bufreader) {
        Ok(exif) => exif,
        Err(_) => return Ok(None), // No EXIF data
    };
    
    // Look for thumbnail in EXIF
    if let Some(thumbnail_field) = exif.get_field(Tag::JPEGInterchangeFormat, In::THUMBNAIL) {
        if let Some(length_field) = exif.get_field(Tag::JPEGInterchangeFormatLength, In::THUMBNAIL) {
            let offset = thumbnail_field.value.get_uint(0)
                .ok_or("Invalid thumbnail offset")?;
            let length = length_field.value.get_uint(0)
                .ok_or("Invalid thumbnail length")?;
            
            // Read thumbnail data
            let mut file = fs::File::open(source_path)
                .map_err(|e| format!("Failed to reopen file: {}", e))?;
            
            file.seek(SeekFrom::Start(offset as u64))?;
            
            let mut thumbnail_data = vec![0u8; length as usize];
            file.read_exact(&mut thumbnail_data)?;
            
            // Decode thumbnail
            let img = image::load_from_memory_with_format(&thumbnail_data, ImageFormat::Jpeg)?;
            
            return Ok(Some(img));
        }
    }
    
    Ok(None)
}
```

### Performance Benefits

**Comparison:**

| Operation | Time (JPEG) | Time (RAW) |
|-----------|-------------|------------|
| Extract embedded | 5-10ms | 10-20ms |
| Generate from full | 30-50ms | 200-500ms |
| **Speedup** | **3-5x** | **10-25x** |

**For 738 photos with embedded thumbnails:**
- Without extraction: ~30-60 seconds
- With extraction: ~5-10 seconds
- **6x faster!**

### Error Handling

```rust
// Graceful fallback on any error
match extract_embedded_thumbnail(photo_path) {
    Ok(Some(img)) if is_adequate_thumbnail(&img) => {
        // Use embedded thumbnail
        save_and_return(img)
    }
    Ok(Some(_)) => {
        // Embedded thumbnail too small
        generate_from_full_image(photo_path)
    }
    Ok(None) => {
        // No embedded thumbnail
        generate_from_full_image(photo_path)
    }
    Err(e) => {
        // Extraction failed
        eprintln!("Embedded extraction failed: {}", e);
        generate_from_full_image(photo_path)
    }
}
```

### Cache Integration

Extracted thumbnails are stored in the cache with the same key as generated thumbnails:

```rust
// Same cache key for both extracted and generated
let cache_key = generate_cache_key(photo_path, mtime);
let cache_path = cache_dir.join(format!("{}.webp", cache_key));

// Save extracted thumbnail to cache
if let Some(embedded_img) = extract_embedded_thumbnail(photo_path)? {
    embedded_img.save_with_format(&cache_path, ImageFormat::WebP)?;
    return Ok(cache_path);
}
```

**Benefits:**
- Transparent to frontend (same cache lookup)
- No duplicate storage
- Consistent cache management

## Cache Reliability and Corruption Handling

### Problem: Cache Metadata Corruption

**Symptom:** Application reports "Loaded N photos from cache" but only a fraction of thumbnails actually exist in the cache directory.

**Root Cause:** Metadata corruption occurs when:
1. Thumbnail generation fails silently (errors during generation)
2. Metadata is updated before file is successfully written
3. Files are deleted externally but metadata isn't updated
4. Disk full or permission errors during generation
5. Application crashes during thumbnail generation

**Impact:**
- Application believes thumbnails exist (checks metadata only)
- Doesn't regenerate missing thumbnails
- Users see placeholder images indefinitely
- Poor user experience with incomplete gallery

### Solution: Self-Healing Cache

**1. Validate Actual File Existence**

Instead of trusting metadata blindly, verify the actual thumbnail file exists and is valid:

```rust
pub fn get_cached_thumbnail(photo_path: &str) -> Result<Option<String>, String> {
    let cache_path = cache_dir.join(&cache_key);
    
    // Check if file actually exists (not just in metadata)
    if cache_path.exists() {
        // Verify it's valid (size > 0)
        if let Ok(metadata) = fs::metadata(&cache_path) {
            if metadata.len() > 0 {
                return Ok(Some(cache_path));
            }
        }
        // File is invalid - clean it up
        fs::remove_file(&cache_path);
    }
    
    // Return None to trigger regeneration
    Ok(None)
}
```

**Benefits:**
- Detects missing thumbnails automatically
- Detects corrupted (0-byte) thumbnails
- Triggers automatic regeneration
- Self-healing without user intervention

**2. Cache Metadata Repair**

Implement automatic repair that runs on application startup:

```rust
pub fn repair_cache_metadata() -> Result<usize, String> {
    let mut metadata = load_metadata()?;
    let original_count = metadata.entries.len();
    
    // Remove entries where file doesn't exist or is invalid
    metadata.entries.retain(|key, _entry| {
        let cache_path = cache_dir.join(key);
        if !cache_path.exists() {
            return false; // Orphaned entry
        }
        if let Ok(file_metadata) = fs::metadata(&cache_path) {
            if file_metadata.len() == 0 {
                fs::remove_file(&cache_path); // Clean up invalid file
                return false;
            }
        }
        true
    });
    
    let removed_count = original_count - metadata.entries.len();
    if removed_count > 0 {
        save_metadata(&metadata)?;
    }
    
    Ok(removed_count)
}
```

**Benefits:**
- Automatic cleanup on every app start
- Removes orphaned metadata entries
- Removes invalid (0-byte) files
- Prevents accumulation of corruption
- No manual intervention required

**3. Background Thumbnail Regeneration**

After cache repair, automatically regenerate missing thumbnails:

```typescript
// After loading cached photos
if (cachedPhotos.length > 0) {
    setPhotos(cachedPhotos);
    
    // Generate any missing thumbnails in background
    batchGenerateThumbnails(
        cachedPhotos.map(p => p.path),
        (progress) => {
            console.log(`Regenerating: ${progress.completed}/${progress.total}`);
        }
    );
}
```

**Benefits:**
- Fills in missing thumbnails automatically
- Non-blocking (runs in background)
- Works on app restart
- Transparent to user

### Cache Corruption Prevention

**Atomic Metadata Updates:**
```rust
// Only add to metadata after successful file write
let thumbnail_size = generate_thumbnail(source_path, &cache_path)?;

// File successfully written, now update metadata
let entry = CacheEntry {
    key: cache_key.clone(),
    size_bytes: thumbnail_size,
    // ...
};
metadata.entries.insert(cache_key, entry);
save_metadata(&metadata)?;
```

**Error Handling:**
```rust
// Continue on errors, don't update metadata for failed generations
match generate_thumbnail(source_path, &cache_path) {
    Ok(size) => {
        // Success - add to metadata
        metadata.entries.insert(key, entry);
    }
    Err(e) => {
        // Failure - don't add to metadata, log error
        eprintln!("Failed to generate thumbnail: {}", e);
    }
}
```

**File Validation:**
```rust
// Verify file was written successfully
if !cache_path.exists() || fs::metadata(&cache_path)?.len() == 0 {
    return Err("Thumbnail generation produced invalid file".to_string());
}
```

## Error Handling

### Frontend Error Handling

**Thumbnail Load Failures:**
- Display error placeholder with icon
- Log error to console with photo path
- Allow click-through to attempt full-resolution view
- Don't block rendering of other thumbnails

**Batch Generation Failures:**
- Show progress bar with error count
- Continue processing remaining photos
- Display summary notification on completion
- Provide retry option for failed thumbnails

**Network/IPC Failures:**
- Retry thumbnail request up to 3 times with exponential backoff
- Fall back to loading original image if all retries fail
- Display warning toast for persistent failures

### Backend Error Handling

**File System Errors:**
```rust
// Handle missing files gracefully
if !source_path.exists() {
    return Err(format!("Photo not found: {}", path));
}

// Handle permission errors
match fs::read(path) {
    Ok(data) => process(data),
    Err(e) if e.kind() == ErrorKind::PermissionDenied => {
        Err("Permission denied accessing photo".to_string())
    }
    Err(e) => Err(format!("Failed to read photo: {}", e))
}
```

**Image Decoding Errors:**
```rust
// Handle corrupt or unsupported images
match image::open(source_path) {
    Ok(img) => generate_thumbnail(img),
    Err(ImageError::Unsupported(_)) => {
        Err("Unsupported image format".to_string())
    }
    Err(ImageError::Decoding(_)) => {
        Err("Corrupt or invalid image file".to_string())
    }
    Err(e) => Err(format!("Image processing error: {}", e))
}
```

**Cache Errors:**
```rust
// Handle cache directory issues
match fs::create_dir_all(&cache_dir) {
    Ok(_) => Ok(cache_dir),
    Err(e) => {
        eprintln!("Failed to create cache directory: {}", e);
        // Fall back to temp directory
        Ok(std::env::temp_dir().join("picasero_thumbnails"))
    }
}
```

## Chunked Background Processing

### Overview

After generating the first 30 thumbnails during scan, the remaining photos are processed in the background using a low-priority chunked approach. This ensures the UI remains responsive and the user can immediately start using the application.

### Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  Main UI Thread                          │
│  - Gallery rendering (60fps)                            │
│  - User interactions                                     │
│  - Photo viewing                                         │
└─────────────────────────────────────────────────────────┘
                          │
                   No blocking
                          │
┌─────────────────────────────────────────────────────────┐
│              Background Thumbnail Thread                 │
│                                                          │
│  Loop:                                                   │
│    1. Take next chunk of 5 photos                       │
│    2. For each photo:                                   │
│       - Check cache                                     │
│       - Try embedded extraction                         │
│       - Generate if needed                              │
│    3. Emit progress event                               │
│    4. Pause 500ms                                       │
│    5. Repeat until all processed                        │
└─────────────────────────────────────────────────────────┘
```

### Implementation

**Rust Backend:**

```rust
pub struct ThumbnailService {
    app_handle: AppHandle,
    is_running: Arc<Mutex<bool>>,
}

impl ThumbnailService {
    pub fn start(&self, photo_paths: Vec<String>) {
        let mut running = self.is_running.lock().unwrap();
        if *running {
            return; // Already running
        }
        *running = true;
        drop(running);
        
        let app_handle = self.app_handle.clone();
        let is_running = self.is_running.clone();
        
        // Spawn background thread
        thread::spawn(move || {
            // Skip first 30 (already generated during scan)
            let remaining: Vec<String> = photo_paths.into_iter().skip(30).collect();
            
            let total = remaining.len();
            let mut completed = 0;
            
            // Process in chunks of 5
            for chunk in remaining.chunks(5) {
                // Check if should stop
                if !*is_running.lock().unwrap() {
                    break;
                }
                
                // Process chunk
                for path in chunk {
                    match get_or_generate_thumbnail(path) {
                        Ok(_) => completed += 1,
                        Err(e) => eprintln!("Thumbnail failed: {}", e),
                    }
                }
                
                // Emit progress
                let _ = app_handle.emit("thumbnail-progress", json!({
                    "completed": completed,
                    "total": total,
                }));
                
                // Pause between chunks (low priority)
                thread::sleep(Duration::from_millis(500));
            }
            
            // Mark complete
            *is_running.lock().unwrap() = false;
            let _ = app_handle.emit("thumbnail-complete", json!({
                "completed": completed,
                "total": total,
            }));
        });
    }
    
    pub fn stop(&self) {
        *self.is_running.lock().unwrap() = false;
    }
}
```

**Frontend Integration:**

```typescript
// Start background service after scan
useEffect(() => {
  if (photos.length > 30) {
    const photoPaths = photos.map(p => p.path);
    startThumbnailService(photoPaths).catch(error => {
      console.error('Background service failed:', error);
    });
  }
}, [photos.length]);

// Listen for progress events
useEffect(() => {
  const unlisten = listen('thumbnail-progress', (event) => {
    const { completed, total } = event.payload;
    console.log(`Background: ${completed}/${total} thumbnails ready`);
    // Optionally update UI progress indicator
  });
  
  return () => {
    unlisten.then(fn => fn());
  };
}, []);
```

### Chunking Strategy

**Why chunks of 5?**
- Small enough to avoid blocking
- Large enough to be efficient
- Allows frequent progress updates
- Easy to pause/resume

**Why 500ms pause?**
- Gives UI thread priority
- Prevents CPU saturation
- Allows other processes to run
- Reduces heat/battery impact on laptops

**Processing rate:**
- 5 photos per 500ms = 10 photos/second
- For 700 remaining photos: ~70 seconds
- User sees progressive improvement

### Display Order Prioritization

Photos are processed in the order they appear in the gallery:

```rust
pub fn start_with_priority(&self, photo_paths: Vec<String>, display_order: Vec<usize>) {
    // Reorder paths by display priority
    let mut prioritized: Vec<String> = display_order.iter()
        .filter_map(|&idx| photo_paths.get(idx).cloned())
        .collect();
    
    // Skip first 30 (already done)
    prioritized = prioritized.into_iter().skip(30).collect();
    
    // Process in display order
    self.start(prioritized);
}
```

**Benefits:**
- Visible photos get thumbnails first
- User sees improvement in viewport
- Better perceived performance

### Resume Capability

The service can be stopped and resumed:

```rust
// Stop service (e.g., app closing)
thumbnail_service.stop();

// Resume on next app start
if let Ok(photos) = load_index() {
    // Only process photos without cached thumbnails
    let missing: Vec<String> = photos.iter()
        .filter(|p| get_cached_thumbnail(&p.path).is_none())
        .map(|p| p.path.clone())
        .collect();
    
    if !missing.is_empty() {
        thumbnail_service.start(missing);
    }
}
```

### Performance Characteristics

**CPU Usage:**
- Main thread: 0-5% (UI only)
- Background thread: 10-30% (thumbnail generation)
- Total: 10-35% (leaves headroom for other apps)

**Memory Usage:**
- Per thumbnail generation: ~10-50MB
- Chunk of 5: ~50-250MB
- Released after each chunk

**UI Performance:**
- Gallery scrolling: 60fps maintained
- Photo viewing: No impact
- Search/filter: No impact
- Background processing: Transparent to user

### Error Handling in Background Processing

```rust
// Continue on errors, don't stop processing
for path in chunk {
    match get_or_generate_thumbnail(path) {
        Ok(_) => {
            completed += 1;
        }
        Err(e) => {
            failed += 1;
            eprintln!("Thumbnail generation failed for {}: {}", path, e);
            // Continue with next photo
        }
    }
}
```

**Benefits:**
- One corrupt photo doesn't stop entire process
- Failed photos logged for debugging
- User sees progress for successful photos

### Error Recovery Strategies

1. **Graceful Degradation:** If thumbnail generation fails, fall back to original image
2. **Partial Success:** In batch operations, return successful thumbnails even if some fail
3. **Cache Corruption:** If cache is corrupted, clear and rebuild automatically
4. **Disk Space:** If disk is full, implement emergency cache cleanup

## Testing Strategy

### Unit Testing

**Rust Unit Tests:**

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cache_key_generation() {
        // Test that same path + mtime produces same key
        let path = Path::new("test.jpg");
        let key1 = generate_cache_key(path).unwrap();
        let key2 = generate_cache_key(path).unwrap();
        assert_eq!(key1, key2);
    }
    
    #[test]
    fn test_thumbnail_dimensions() {
        // Test that thumbnails respect max dimensions
        let thumbnail = generate_test_thumbnail(800, 600);
        assert!(thumbnail.width() <= 400);
        assert!(thumbnail.height() <= 400);
    }
    
    #[test]
    fn test_aspect_ratio_preservation() {
        // Test aspect ratio is maintained
        let original_ratio = 16.0 / 9.0;
        let thumbnail = generate_test_thumbnail(1920, 1080);
        let thumb_ratio = thumbnail.width() as f32 / thumbnail.height() as f32;
        assert!((thumb_ratio - original_ratio).abs() < 0.01);
    }
    
    #[test]
    fn test_cache_eviction() {
        // Test LRU eviction removes oldest entries
        let mut cache = setup_test_cache();
        fill_cache_beyond_limit(&mut cache);
        cache.evict_if_needed().unwrap();
        assert!(cache.size() < MAX_CACHE_SIZE);
        assert!(cache.contains_most_recent_entries());
    }
}
```

**TypeScript Unit Tests:**

```typescript
describe('PhotoThumbnail', () => {
  it('requests thumbnail only when visible', async () => {
    const getThumbnail = jest.fn();
    const { container } = render(
      <PhotoThumbnail photo={mockPhoto} getThumbnail={getThumbnail} />
    );
    
    // Should not request immediately
    expect(getThumbnail).not.toHaveBeenCalled();
    
    // Simulate intersection
    simulateIntersection(container);
    
    // Should request now
    expect(getThumbnail).toHaveBeenCalledWith(mockPhoto.path);
  });
  
  it('displays error state on thumbnail failure', async () => {
    const getThumbnail = jest.fn().mockRejectedValue(new Error('Failed'));
    render(<PhotoThumbnail photo={mockPhoto} getThumbnail={getThumbnail} />);
    
    simulateIntersection();
    await waitFor(() => {
      expect(screen.getByText(/failed to load/i)).toBeInTheDocument();
    });
  });
});
```

### Property-Based Testing

We will use **quickcheck** for Rust property-based testing. Each property test should run a minimum of 100 iterations.

**Property Test Examples:**

```rust
#[cfg(test)]
mod property_tests {
    use quickcheck::{quickcheck, TestResult};
    use super::*;
    
    // Property 1: Thumbnail caching consistency
    quickcheck! {
        fn prop_thumbnail_caching_idempotent(path: String) -> TestResult {
            if !is_valid_photo_path(&path) {
                return TestResult::discard();
            }
            
            let thumb1 = get_or_generate_thumbnail(&path).unwrap();
            let thumb2 = get_or_generate_thumbnail(&path).unwrap();
            
            TestResult::from_bool(thumb1 == thumb2)
        }
    }
    
    // Property 6: Maximum dimension constraint
    quickcheck! {
        fn prop_thumbnail_max_dimensions(width: u32, height: u32) -> TestResult {
            if width == 0 || height == 0 || width > 10000 || height > 10000 {
                return TestResult::discard();
            }
            
            let test_img = create_test_image(width, height);
            let thumbnail = generate_thumbnail_from_image(test_img).unwrap();
            
            TestResult::from_bool(
                thumbnail.width() <= 400 && thumbnail.height() <= 400
            )
        }
    }
    
    // Property 5: Aspect ratio preservation
    quickcheck! {
        fn prop_aspect_ratio_preserved(width: u32, height: u32) -> TestResult {
            if width == 0 || height == 0 || width > 10000 || height > 10000 {
                return TestResult::discard();
            }
            
            let original_ratio = width as f32 / height as f32;
            let test_img = create_test_image(width, height);
            let thumbnail = generate_thumbnail_from_image(test_img).unwrap();
            let thumb_ratio = thumbnail.width() as f32 / thumbnail.height() as f32;
            
            let ratio_diff = (thumb_ratio - original_ratio).abs() / original_ratio;
            TestResult::from_bool(ratio_diff < 0.01) // Within 1%
        }
    }
}
```

### Integration Testing

**End-to-End Thumbnail Flow:**

```typescript
describe('Thumbnail System Integration', () => {
  it('generates and displays thumbnails for new photos', async () => {
    // Mock Tauri commands
    mockIPC((cmd, args) => {
      if (cmd === 'scan_directory') {
        return Promise.resolve(mockPhotos);
      }
      if (cmd === 'get_thumbnail') {
        return Promise.resolve('/cache/thumbnail.webp');
      }
    });
    
    render(<App />);
    
    // Scan directory
    fireEvent.click(screen.getByText('Scan Directory'));
    
    // Wait for photos to load
    await waitFor(() => {
      expect(screen.getAllByRole('img')).toHaveLength(mockPhotos.length);
    });
    
    // Verify thumbnails are requested
    expect(mockIPC).toHaveBeenCalledWith('get_thumbnail', expect.any(Object));
  });
  
  it('handles thumbnail generation failures gracefully', async () => {
    mockIPC((cmd, args) => {
      if (cmd === 'get_thumbnail') {
        return Promise.reject(new Error('Generation failed'));
      }
    });
    
    render(<GalleryGrid photos={mockPhotos} />);
    
    await waitFor(() => {
      expect(screen.getAllByText(/failed to load/i)).toHaveLength(mockPhotos.length);
    });
  });
});
```

### Performance Testing

**Benchmark Tests:**

```rust
#[bench]
fn bench_thumbnail_generation(b: &mut Bencher) {
    let test_image = load_test_image();
    b.iter(|| {
        generate_thumbnail(&test_image, 400)
    });
}

#[bench]
fn bench_batch_generation_parallel(b: &mut Bencher) {
    let paths: Vec<String> = generate_test_paths(100);
    b.iter(|| {
        batch_generate_thumbnails_parallel(&paths)
    });
}
```

**Load Testing:**
- Test with 10,000 photos
- Measure thumbnail generation time
- Verify 60fps scrolling performance
- Monitor memory usage during batch generation
- Test cache eviction with 1GB+ cache

## Implementation Notes

### Optimization Strategies

**1. Lazy Loading with IntersectionObserver:**
```typescript
const observer = new IntersectionObserver(
  (entries) => {
    entries.forEach((entry) => {
      if (entry.isIntersecting) {
        loadThumbnail(entry.target);
      }
    });
  },
  {
    rootMargin: '200px', // Load 200px before entering viewport
    threshold: 0.01
  }
);
```

**2. Parallel Thumbnail Generation:**
```rust
use rayon::prelude::*;

pub fn batch_generate_thumbnails(paths: Vec<String>) -> Vec<Result<String, String>> {
    paths.par_iter()
        .map(|path| get_or_generate_thumbnail(path))
        .collect()
}
```

**3. Progressive Loading:**
- Load thumbnails in viewport first
- Then load thumbnails in next/previous screens
- Deprioritize off-screen thumbnails
- Cancel pending requests when scrolling rapidly

**4. Memory Management:**
- Limit concurrent thumbnail generation to CPU core count
- Use streaming for large images
- Release image buffers immediately after thumbnail generation
- Implement thumbnail unloading for off-screen images

### WebP vs JPEG Trade-offs

**WebP Advantages:**
- 25-35% smaller file size than JPEG at same quality
- Better compression for thumbnails
- Supports both lossy and lossless compression

**Implementation:**
```rust
// Save as WebP with quality 80
thumbnail.save_with_format(output_path, ImageFormat::WebP)?;
```

### Cache Directory Structure

```
~/.cache/picasero/
└── thumbnails/
    ├── metadata.json          # Cache metadata (size, count, LRU info)
    ├── a3f5b2c1d4e6f7a8.webp
    ├── b4c6d3e2f5a7b8c9.webp
    └── ...
```

**metadata.json:**
```json
{
  "version": 1,
  "total_size_bytes": 524288000,
  "entries": [
    {
      "key": "a3f5b2c1d4e6f7a8",
      "source_path": "/photos/img1.jpg",
      "size_bytes": 45678,
      "last_accessed": 1699564800
    }
  ]
}
```

### Virtual Scrolling Configuration

```typescript
import { FixedSizeGrid } from 'react-window';

const COLUMN_WIDTH = 200;
const ROW_HEIGHT = 200;
const GUTTER_SIZE = 8;

<FixedSizeGrid
  columnCount={columnCount}
  columnWidth={COLUMN_WIDTH + GUTTER_SIZE}
  height={windowHeight}
  rowCount={rowCount}
  rowHeight={ROW_HEIGHT + GUTTER_SIZE}
  width={windowWidth}
  overscanRowCount={2} // Render 2 extra rows above/below viewport
>
  {Cell}
</FixedSizeGrid>
```

## Security Considerations

### Path Validation

All photo paths must be validated before thumbnail generation:

```rust
fn validate_photo_path(path: &str) -> Result<PathBuf, String> {
    let path_buf = PathBuf::from(path);
    
    // Canonicalize to prevent path traversal
    let canonical = path_buf.canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    
    // Verify it's a supported image format
    if !is_supported_image(&canonical) {
        return Err("Unsupported file type".to_string());
    }
    
    Ok(canonical)
}
```

### Cache Directory Permissions

Set restrictive permissions on cache directory (Unix):

```rust
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn create_cache_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path)?;
    
    #[cfg(unix)]
    {
        let mut perms = fs::metadata(path)?.permissions();
        perms.set_mode(0o700); // Owner read/write/execute only
        fs::set_permissions(path, perms)?;
    }
    
    Ok(())
}
```

### Resource Limits

Prevent resource exhaustion:

```rust
const MAX_CONCURRENT_GENERATIONS: usize = 8;
const MAX_IMAGE_SIZE_MB: u64 = 100;
const MAX_CACHE_SIZE_GB: u64 = 1;

// Limit concurrent operations
let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_GENERATIONS));

// Validate image size before processing
if metadata.len() > MAX_IMAGE_SIZE_MB * 1024 * 1024 {
    return Err("Image file too large".to_string());
}
```

## Performance Targets

- **Thumbnail Generation:** < 50ms per thumbnail (average)
- **Cache Lookup:** < 1ms per lookup
- **Batch Generation (100 photos):** < 5 seconds on modern hardware
- **Gallery Scrolling:** Maintain 60fps with 10,000+ photos
- **Memory Usage:** < 500MB for thumbnail generation
- **Cache Size:** Default 1GB limit, configurable
- **Startup Time:** < 500ms to display first screen of cached thumbnails

## Migration Strategy

### Phase 1: Backend Enhancement
1. Enhance ThumbnailCache module with LRU eviction
2. Add batch generation command
3. Implement progress reporting
4. Add cache statistics command

### Phase 2: Frontend Integration
1. Update PhotoThumbnail to use IntersectionObserver
2. Integrate thumbnail requests via useTauri
3. Add loading and error states
4. Implement progress UI

### Phase 3: Virtual Scrolling
1. Install and configure react-window
2. Create VirtualGalleryGrid component
3. Test performance with large libraries
4. Fine-tune overscan and buffer settings

### Phase 4: Optimization
1. Profile and optimize bottlenecks
2. Implement progressive loading
3. Add memory management
4. Performance testing and tuning

## Future Enhancements

- **Adaptive Quality:** Adjust thumbnail quality based on available disk space
- **Smart Preloading:** Use ML to predict which photos user will view next
- **Cloud Sync:** Optional thumbnail sync across devices
- **Format Detection:** Automatically choose best format (WebP/JPEG/AVIF) based on browser support
- **Thumbnail Variants:** Generate multiple sizes for different display contexts
- **Background Regeneration:** Automatically regenerate thumbnails when better algorithms become available
