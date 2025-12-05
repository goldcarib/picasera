# Design Document: Image Editing and Enhanced Zoom

## Overview

This design implements non-destructive image editing capabilities and Picasa-inspired zoom interactions for Picasero. The system follows a clear separation between Rust backend (file operations, image processing) and React frontend (UI, animations, user interactions). All edit operations preserve original files by creating new versions with modified filenames.

The zoom system is designed to feel natural and responsive, with smooth animations, intelligent zoom centering, and intuitive controls that match the Picasa user experience.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  React Frontend                          │
│  ┌──────────────────────────────────────────────────┐  │
│  │  FullscreenViewer Component                       │  │
│  │  - Zoom state management                          │  │
│  │  - Animation orchestration                        │  │
│  │  - Mouse/keyboard event handling                  │  │
│  │  - Pan/drag interactions                          │  │
│  └──────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Edit Components                                  │  │
│  │  - EditToolbar (rotation, crop, filters)         │  │
│  │  - CropOverlay (selection rectangle)             │  │
│  │  - FilterPanel (sliders, preview)                │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                   Rust Backend                           │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Edit Commands                                    │  │
│  │  - rotate_image(path, degrees)                   │  │
│  │  - crop_image(path, x, y, width, height)        │  │
│  │  - apply_filters(path, adjustments)              │  │
│  └──────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Image Processing Module                          │  │
│  │  - Load/decode images                            │  │
│  │  - Apply transformations                         │  │
│  │  - Encode/save with quality settings            │  │
│  │  - Preserve EXIF metadata                        │  │
│  └──────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Filename Generator                               │  │
│  │  - Generate unique edited filenames              │  │
│  │  - Handle conflicts with numeric suffixes        │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Filesystem
                          │
                  ┌───────────────┐
                  │  Original     │
                  │  + Edited     │
                  │  Photos       │
                  └───────────────┘
```

### Component Responsibilities

**Frontend:**
- Manage zoom state (level, center point, animation progress)
- Handle user interactions (mouse wheel, double-click, drag, keyboard)
- Orchestrate smooth zoom animations with easing functions
- Render edit UI overlays (crop rectangle, filter previews)
- Validate user inputs before sending to backend
- Display operation progress and results

**Backend:**
- Perform all image transformations (rotate, crop, filter)
- Generate unique filenames for edited images
- Save edited images with appropriate quality settings
- Preserve EXIF metadata from originals
- Validate file paths and operation parameters
- Handle disk I/O and error conditions

## Components and Interfaces

### Rust Backend Components

#### 1. Edit Commands Module (`commands/edit_commands.rs`)

```rust
#[tauri::command]
fn rotate_image(path: String, degrees: i32) -> Result<String, String>

#[tauri::command]
fn crop_image(
    path: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32
) -> Result<String, String>

#[tauri::command]
fn apply_filters(
    path: String,
    brightness: f32,
    contrast: f32,
    saturation: f32
) -> Result<String, String>
```

**Responsibilities:**
- Validate input parameters
- Call image processing functions
- Generate output filenames
- Return new file paths to frontend
- Handle errors with user-friendly messages

#### 2. Image Processing Module (`image_processor.rs`)

```rust
pub struct ImageProcessor {
    quality: u8,
    preserve_exif: bool,
}

impl ImageProcessor {
    pub fn rotate(&self, img: DynamicImage, degrees: i32) -> DynamicImage
    pub fn crop(&self, img: DynamicImage, x: u32, y: u32, w: u32, h: u32) -> DynamicImage
    pub fn adjust_brightness(&self, img: DynamicImage, value: f32) -> DynamicImage
    pub fn adjust_contrast(&self, img: DynamicImage, value: f32) -> DynamicImage
    pub fn adjust_saturation(&self, img: DynamicImage, value: f32) -> DynamicImage
    pub fn save_with_metadata(&self, img: DynamicImage, path: &Path, original_path: &Path) -> Result<(), String>
}
```

**Responsibilities:**
- Load and decode images using `image` crate
- Apply transformations efficiently
- Preserve image quality during encoding
- Copy EXIF metadata from original to edited file
- Handle various image formats

#### 3. Filename Generator (`filename_generator.rs`)

```rust
pub struct FilenameGenerator;

impl FilenameGenerator {
    pub fn generate_edited_name(original_path: &Path, suffix: &str) -> PathBuf
    pub fn ensure_unique(path: &Path) -> PathBuf
}
```

**Responsibilities:**
- Generate descriptive filenames (e.g., `photo_rotated.jpg`, `photo_cropped.jpg`)
- Handle conflicts by appending numeric suffixes
- Preserve file extensions
- Validate output paths

### Frontend Components

#### 1. Enhanced FullscreenViewer Component

```typescript
interface ZoomState {
  level: number;           // Current zoom level (0.25 to 5.0)
  centerX: number;         // Zoom center X in image coordinates
  centerY: number;         // Zoom center Y in image coordinates
  fitToScreen: boolean;    // Whether in fit-to-screen mode
  animating: boolean;      // Whether zoom animation is in progress
}

interface PanState {
  offsetX: number;         // Pan offset X in pixels
  offsetY: number;         // Pan offset Y in pixels
  dragging: boolean;       // Whether user is currently dragging
  dragStartX: number;      // Drag start position X
  dragStartY: number;      // Drag start position Y
}
```

**Key Methods:**
- `handleZoomIn()` - Increase zoom by 25%
- `handleZoomOut()` - Decrease zoom by 25%
- `handleWheelZoom(event)` - Zoom centered on cursor
- `handleDoubleClick(event)` - Toggle fit/actual size
- `handleMouseDown(event)` - Start pan drag
- `handleMouseMove(event)` - Update pan during drag
- `handleMouseUp()` - End pan drag
- `animateZoom(fromLevel, toLevel, centerX, centerY)` - Smooth zoom transition

#### 2. EditToolbar Component

```typescript
interface EditToolbarProps {
  onRotate: () => void;
  onCrop: () => void;
  onFilter: () => void;
  onSave: () => void;
  onCancel: () => void;
  editMode: 'none' | 'crop' | 'filter';
  processing: boolean;
}
```

**Responsibilities:**
- Display edit operation buttons
- Show save/cancel actions when in edit mode
- Disable controls during processing
- Provide visual feedback for active mode

#### 3. CropOverlay Component

```typescript
interface CropOverlayProps {
  imageWidth: number;
  imageHeight: number;
  onCropConfirm: (x: number, y: number, width: number, height: number) => void;
  onCropCancel: () => void;
}

interface CropSelection {
  x: number;
  y: number;
  width: number;
  height: number;
}
```

**Responsibilities:**
- Render draggable selection rectangle
- Handle resize handles (corners and edges)
- Display selection dimensions
- Constrain selection to image bounds
- Emit crop coordinates on confirm

#### 4. FilterPanel Component

```typescript
interface FilterPanelProps {
  onApply: (filters: FilterSettings) => void;
  onCancel: () => void;
  onPreview: (filters: FilterSettings) => void;
}

interface FilterSettings {
  brightness: number;   // -100 to 100
  contrast: number;     // -100 to 100
  saturation: number;   // -100 to 100
}
```

**Responsibilities:**
- Render filter adjustment sliders
- Trigger real-time preview updates
- Normalize slider values for backend
- Show before/after comparison

## Data Models

### TypeScript Types

```typescript
interface Photo {
  path: string;
  width: number;
  height: number;
  date_created: number;
  exif?: ExifData;
}

interface EditOperation {
  type: 'rotate' | 'crop' | 'filter';
  originalPath: string;
  newPath?: string;
  status: 'pending' | 'processing' | 'complete' | 'error';
  error?: string;
}

interface ZoomConfig {
  minZoom: number;        // 0.25 (25%)
  maxZoom: number;        // 5.0 (500%)
  zoomStep: number;       // 0.25 (25%)
  animationDuration: number;  // 250ms
  wheelSensitivity: number;   // 0.001
}
```

### Rust Structs

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditRequest {
    pub operation: EditOperation,
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EditOperation {
    Rotate { degrees: i32 },
    Crop { x: u32, y: u32, width: u32, height: u32 },
    Filter { brightness: f32, contrast: f32, saturation: f32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditResult {
    pub success: bool,
    pub new_path: Option<String>,
    pub error: Option<String>,
}
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Original file preservation

*For any* image file and any edit operation (rotate, crop, filter), after the operation completes, the original file should be byte-for-byte identical to its state before the operation.

**Validates: Requirements 1.3, 2.4, 3.4**

### Property 2: Edited filename uniqueness

*For any* image file path, when an edit operation generates an output filename, that filename should be different from the original filename.

**Validates: Requirements 1.2, 1.4**

### Property 3: Filename conflict resolution

*For any* edited image filename that already exists on disk, the system should automatically generate a unique variant by appending a numeric suffix.

**Validates: Requirements 7.2, 9.4**

### Property 4: Crop bounds validation

*For any* crop coordinates (x, y, width, height) and image dimensions, the system should constrain the crop rectangle such that all coordinates fall within valid image bounds (0 ≤ x < imageWidth, 0 ≤ y < imageHeight, x + width ≤ imageWidth, y + height ≤ imageHeight).

**Validates: Requirements 2.5**

### Property 5: Multiple filter combination

*For any* set of filter adjustments (brightness, contrast, saturation), applying all filters should produce exactly one output file, not multiple intermediate files.

**Validates: Requirements 3.5**

### Property 6: Zoom bounds enforcement

*For any* zoom level at the minimum bound (0.25), zoom-out operations should be prevented, and for any zoom level at the maximum bound (5.0), zoom-in operations should be prevented.

**Validates: Requirements 4.6**

### Property 7: Keyboard zoom step consistency

*For any* current zoom level, using keyboard shortcuts to zoom in or out should change the zoom level by exactly 0.25 (25%).

**Validates: Requirements 5.6**

### Property 8: Zoom animation cancellation

*For any* zoom animation in progress, initiating a new zoom operation should immediately cancel the current animation and start the new one.

**Validates: Requirements 4.5**

### Property 9: Pan disable when image fits

*For any* image and zoom level, when the image dimensions at current zoom are smaller than or equal to the viewport dimensions, panning should be disabled and the image should be centered.

**Validates: Requirements 5.4**

### Property 10: EXIF metadata preservation

*For any* image file with EXIF metadata, after any edit operation, the output file should contain the same EXIF metadata as the original (excluding orientation tags that may be affected by rotation).

**Validates: Requirements 7.1**

### Property 11: Index synchronization after edit

*For any* successful edit operation, the photo index should be updated to include the new file immediately after the operation completes.

**Validates: Requirements 1.5, 7.3**

### Property 12: Distinct filenames for multiple edits

*For any* source image, performing multiple edit operations should generate distinct filenames for each output, ensuring no edits overwrite each other.

**Validates: Requirements 7.5**

### Property 13: Zoom center calculation for keyboard

*For any* keyboard-initiated zoom operation, the zoom center point should be calculated as the center of the current viewport.

**Validates: Requirements 4.2**

### Property 14: Zoom center calculation for mouse wheel

*For any* mouse wheel zoom operation, the zoom center point should be calculated as the mouse cursor position at the time of the event.

**Validates: Requirements 4.3**

### Property 15: Zoom animation duration

*For any* zoom transition, the animation should complete within 200-300 milliseconds.

**Validates: Requirements 4.1**

### Property 16: Zoom animation easing

*For any* zoom animation, the interpolation should use an easing function (not linear) to provide natural acceleration and deceleration.

**Validates: Requirements 4.4**

### Property 17: UI zoom percentage display

*For any* zoom level change, the displayed zoom percentage in the UI should match the actual zoom level (e.g., zoom level 1.5 displays as "150%").

**Validates: Requirements 5.5**

### Property 18: Crop dimension display updates

*For any* change to the crop selection rectangle, the displayed dimensions should update to reflect the current selection size in pixels.

**Validates: Requirements 2.2**

### Property 19: Filter preview updates

*For any* filter slider adjustment, the preview should update to reflect the new filter values.

**Validates: Requirements 3.2**

### Property 20: Navigation disabled during edit

*For any* active edit operation, navigation controls to move to previous/next photos should be disabled.

**Validates: Requirements 6.2**

### Property 21: Loading indicator during processing

*For any* edit operation that is processing, a loading indicator should be visible in the UI.

**Validates: Requirements 6.4**

### Property 22: Success confirmation with filename

*For any* successfully completed edit operation, a confirmation message should be displayed that includes the new filename.

**Validates: Requirements 6.5**

### Property 23: Pan offset updates during drag

*For any* mouse drag event while viewing a zoomed image, the pan offset should update based on the drag distance.

**Validates: Requirements 5.3**

### Property 24: Error preservation on failure

*For any* edit operation that fails, the original file should remain unchanged and an error message should be returned.

**Validates: Requirements 1.6, 9.5**

### Property 25: Long operation progress indication

*For any* edit operation that takes longer than 1 second, a progress indicator should be displayed.

**Validates: Requirements 8.4**

### Property 26: Sequential operation processing

*For any* queue of multiple edit operations, they should be processed sequentially (one completes before the next starts) without blocking the UI thread.

**Validates: Requirements 8.5**

## Error Handling

### Error Categories

1. **File System Errors**
   - Insufficient disk space
   - Permission denied (read/write)
   - File not found
   - Path too long

2. **Image Processing Errors**
   - Corrupted image data
   - Unsupported format
   - Invalid dimensions
   - Memory allocation failure

3. **Validation Errors**
   - Invalid crop coordinates
   - Invalid rotation angle
   - Invalid filter values
   - Invalid file path

4. **Operation Errors**
   - Filename conflict (handled automatically)
   - EXIF preservation failure (non-fatal)
   - Thumbnail generation failure (non-fatal)

### Error Handling Strategy

**Backend:**
```rust
// All commands return Result<T, String>
#[tauri::command]
fn rotate_image(path: String, degrees: i32) -> Result<String, String> {
    // Validate inputs
    let validated_path = validate_path(&path)?;
    if degrees % 90 != 0 {
        return Err("Rotation angle must be a multiple of 90 degrees".to_string());
    }
    
    // Perform operation with detailed error context
    let img = image::open(&validated_path)
        .map_err(|e| format!("Failed to open image: {}", e))?;
    
    let rotated = rotate_image_internal(img, degrees);
    
    let output_path = generate_output_path(&validated_path, "rotated")?;
    
    save_with_metadata(&rotated, &output_path, &validated_path)
        .map_err(|e| format!("Failed to save rotated image: {}", e))?;
    
    Ok(output_path.to_string_lossy().to_string())
}
```

**Frontend:**
```typescript
const handleRotate = async () => {
  try {
    setProcessing(true);
    const newPath = await rotateImage(photo.path, 90);
    
    // Success feedback
    showNotification(`Image rotated successfully: ${getFilename(newPath)}`);
    
    // Update index
    await refreshPhotoIndex();
  } catch (error) {
    // User-friendly error display
    showError(`Failed to rotate image: ${error}`);
    console.error('Rotation error:', error);
  } finally {
    setProcessing(false);
  }
};
```

### Error Recovery

- **Automatic retry**: Not implemented (user can retry manually)
- **Rollback**: Not needed (operations are non-destructive)
- **Graceful degradation**: 
  - If EXIF preservation fails, save without EXIF
  - If thumbnail generation fails, use original as thumbnail
  - If filename generation conflicts, append numeric suffix

## Testing Strategy

### Unit Testing

**Rust Backend Tests:**

1. **Filename Generation**
   - Test suffix appending for various filenames
   - Test conflict resolution with numeric suffixes
   - Test extension preservation
   - Test path validation

2. **Image Processing**
   - Test rotation at 90, 180, 270 degrees
   - Test crop with various coordinates
   - Test filter application with edge values
   - Test EXIF preservation

3. **Validation**
   - Test crop bounds validation
   - Test path validation
   - Test parameter validation

**Frontend Unit Tests:**

1. **Zoom State Management**
   - Test zoom level calculations
   - Test zoom bounds enforcement
   - Test zoom center calculations
   - Test fit-to-screen logic

2. **Pan State Management**
   - Test pan offset calculations
   - Test pan bounds enforcement
   - Test drag event handling

3. **Edit State Management**
   - Test mode transitions
   - Test operation queueing
   - Test cancel behavior

### Property-Based Testing

We will use `quickcheck` for Rust and `fast-check` for TypeScript to implement property-based tests.

**Rust Property Tests:**

1. **Property 1: Original file preservation**
   - Generate random images and edit operations
   - Verify original file hash unchanged after operation

2. **Property 3: Filename conflict resolution**
   - Generate random filenames and create conflicts
   - Verify system always produces unique names

3. **Property 4: Crop bounds validation**
   - Generate random crop coordinates (including invalid ones)
   - Verify all output coordinates are within bounds

4. **Property 10: EXIF metadata preservation**
   - Generate random images with EXIF data
   - Verify EXIF preserved after edits

**Frontend Property Tests:**

1. **Property 6: Zoom bounds enforcement**
   - Generate random zoom operations
   - Verify zoom level never exceeds bounds

2. **Property 7: Keyboard zoom step consistency**
   - Generate random starting zoom levels
   - Verify keyboard zoom always changes by 0.25

3. **Property 9: Pan disable when image fits**
   - Generate random image/viewport size combinations
   - Verify panning disabled when image fits

### Integration Testing

1. **End-to-End Edit Flow**
   - User selects photo → enters edit mode → applies rotation → saves → verifies new file exists

2. **Zoom Interaction Flow**
   - User opens photo → zooms with mouse wheel → pans → double-clicks to reset

3. **Multi-Edit Flow**
   - User rotates image → crops result → applies filters → verifies all versions exist

### Manual Testing Checklist

- [ ] Smooth zoom animations feel natural (like Picasa)
- [ ] Mouse wheel zoom centers on cursor correctly
- [ ] Double-click toggle between fit/actual size works
- [ ] Pan drag feels responsive
- [ ] Crop rectangle handles work smoothly
- [ ] Filter sliders update preview in real-time
- [ ] Rotation preserves image quality
- [ ] EXIF data preserved in edited files
- [ ] Error messages are clear and helpful
- [ ] Keyboard shortcuts work as expected

## Performance Considerations

### Optimization Strategies

1. **Image Loading**
   - Use progressive loading for large images
   - Cache decoded images in memory
   - Preload adjacent images in viewer

2. **Zoom Rendering**
   - Use CSS transforms for smooth animations
   - Leverage GPU acceleration
   - Debounce zoom events during rapid changes

3. **Filter Preview**
   - Apply filters to downscaled preview image
   - Debounce slider updates (50ms)
   - Use Web Workers for heavy processing

4. **Backend Processing**
   - Use efficient image processing algorithms
   - Avoid unnecessary decoding/encoding
   - Process operations in parallel when possible

### Performance Targets

- Zoom animation: 60fps (16.67ms per frame)
- Filter preview update: <100ms
- Rotation operation: <2s for typical photos (<10MP)
- Crop operation: <1s for typical photos
- Filter application: <3s for typical photos

## Security Considerations

### Path Validation

All file paths must be validated and canonicalized before use:

```rust
fn validate_path(path: &str) -> Result<PathBuf, String> {
    let path_buf = PathBuf::from(path);
    let canonical = path_buf.canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    
    // Ensure path doesn't escape allowed directories
    if !is_within_allowed_directory(&canonical) {
        return Err("Path outside allowed directories".to_string());
    }
    
    Ok(canonical)
}
```

### Input Sanitization

- Validate all numeric inputs (zoom levels, crop coordinates, filter values)
- Sanitize filenames to prevent path traversal
- Limit maximum image dimensions to prevent memory exhaustion
- Validate file extensions before processing

### Resource Limits

- Maximum zoom level: 5.0 (500%)
- Maximum image size: 100MP
- Maximum filter values: -100 to +100
- Maximum filename length: 255 characters

## Implementation Notes

### Zoom Animation Implementation

The zoom animation should use requestAnimationFrame for smooth 60fps rendering:

```typescript
const animateZoom = (
  fromLevel: number,
  toLevel: number,
  centerX: number,
  centerY: number,
  duration: number = 250
) => {
  const startTime = performance.now();
  
  const animate = (currentTime: number) => {
    const elapsed = currentTime - startTime;
    const progress = Math.min(elapsed / duration, 1);
    
    // Ease-out cubic easing
    const eased = 1 - Math.pow(1 - progress, 3);
    
    const currentLevel = fromLevel + (toLevel - fromLevel) * eased;
    
    setZoom({
      level: currentLevel,
      centerX,
      centerY,
      animating: progress < 1
    });
    
    if (progress < 1) {
      requestAnimationFrame(animate);
    }
  };
  
  requestAnimationFrame(animate);
};
```

### EXIF Preservation

Use the `kamadak-exif` crate to read and write EXIF data:

```rust
fn copy_exif(source: &Path, dest: &Path) -> Result<(), String> {
    let source_file = std::fs::File::open(source)
        .map_err(|e| format!("Failed to open source: {}", e))?;
    
    let mut bufreader = std::io::BufReader::new(&source_file);
    let exifreader = exif::Reader::new();
    let exif = exifreader.read_from_container(&mut bufreader)
        .map_err(|e| format!("Failed to read EXIF: {}", e))?;
    
    // Write EXIF to destination
    // Implementation depends on image format
    
    Ok(())
}
```

### Filename Generation Pattern

```rust
fn generate_edited_filename(original: &Path, operation: &str) -> PathBuf {
    let stem = original.file_stem().unwrap().to_string_lossy();
    let ext = original.extension().unwrap().to_string_lossy();
    let parent = original.parent().unwrap();
    
    let mut counter = 0;
    loop {
        let suffix = if counter == 0 {
            format!("_{}", operation)
        } else {
            format!("_{}_{}", operation, counter)
        };
        
        let new_name = format!("{}{}.{}", stem, suffix, ext);
        let new_path = parent.join(new_name);
        
        if !new_path.exists() {
            return new_path;
        }
        
        counter += 1;
    }
}
```

## Dependencies

### Rust Crates

- `image` (0.24+) - Image loading, processing, and saving
- `kamadak-exif` (0.5+) - EXIF metadata reading and writing
- `serde` / `serde_json` - Serialization
- `tauri` - Desktop app framework

### Frontend Libraries

- `react` - UI framework
- `lucide-react` - Icons
- `@tauri-apps/api` - Tauri bindings
- `fast-check` (dev) - Property-based testing

## Future Enhancements

- Undo/redo functionality
- Batch editing operations
- Custom filter presets
- Advanced crop (aspect ratio lock, rule of thirds grid)
- Image comparison slider (before/after)
- Edit history tracking
- Export with custom quality settings
- Additional transformations (flip, perspective correction)
