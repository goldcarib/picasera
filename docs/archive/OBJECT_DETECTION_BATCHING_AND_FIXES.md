# Object Detection Batching and Performance Fixes

## Issues Fixed

### 1. Indexing Tab Freezing Settings
**Problem**: Opening the Indexing tab in settings would freeze because it was loading statistics synchronously.

**Solution**: Made all stats loading non-blocking by loading them in the background.

**Changes**:
- `ColorIndexingSection`: Load extraction status first (fast), then load photo counts in background
- `LocationIndexingSection`: Load country statistics asynchronously in background
- UI renders immediately, stats populate when ready

**Files Modified**:
- `src/components/settings/ColorIndexingSection.tsx` - Made stats loading async
- `src/components/settings/LocationIndexingSection.tsx` - Made stats loading async

### 2. App Freezing During Object Detection
**Problem**: Object detection was processing all photos sequentially without breaks, causing the app to freeze.

**Solution**: Implemented batching with delays between batches to keep UI responsive.

**Changes**:
- Added `BATCH_SIZE = 10` constant - processes 10 photos at a time
- Added `BATCH_DELAY_MS = 100` constant - 100ms delay between batches
- After processing each batch of 10 photos, the worker sleeps for 100ms to allow UI updates

**Files Modified**:
- `src-tauri/src/object_detection_worker.rs` - Added batching logic with delays

**How it works**:
```rust
// After processing each photo
if (index + 1) % BATCH_SIZE == 0 {
    thread::sleep(Duration::from_millis(BATCH_DELAY_MS));
}
```

This means:
- Process 10 photos → pause 100ms → process next 10 → pause 100ms → repeat
- UI remains responsive during the pauses
- Total time increases slightly but app doesn't freeze

### 3. Settings Freezing When Opening AI Tab
**Problem**: Opening the AI tab in settings would freeze because it was loading object class counts synchronously (can be slow with many detections).

**Solution**: Made the stats loading non-blocking by loading counts in the background.

**Changes**:
- Load model availability and status first (fast operations)
- Load object class counts asynchronously in background
- UI renders immediately, counts populate when ready

**Files Modified**:
- `src/components/settings/ObjectDetectionSection.tsx` - Made stats loading async

### 4. Wrong Parameter Type for Object Detection
**Problem**: `ObjectDetectionSection` was passing `string[]` (photo paths) instead of `Photo[]` objects to `startObjectDetectionBatch`.

**Solution**: Pass the full `Photo[]` array as expected by the backend.

**Files Modified**:
- `src/components/settings/ObjectDetectionSection.tsx` - Fixed parameter type

## Model Download Verification

The YOLO model download system is correctly implemented:

**Backend Command**: `check_model_status` in `src-tauri/src/commands/model_commands.rs`
- Checks if `yolov5s.onnx` exists in the models directory
- Returns availability status and path

**Frontend Integration**: `AIToggleButtons.tsx`
- Checks model status on mount
- Downloads model if not available
- Shows download progress with toast notification

**If "YOLO model not available" appears**:
1. The model hasn't been downloaded yet
2. Click the object detection icon (scan icon) in the toolbar
3. Model will download automatically (shows progress toast)
4. After download completes, detection will start automatically

## Performance Characteristics

**Before**:
- Processed all photos sequentially without breaks
- UI froze for duration of entire detection process
- For 100 photos: ~2-5 minutes of frozen UI

**After**:
- Processes 10 photos, pauses 100ms, repeat
- UI remains responsive throughout
- For 100 photos: ~2-5 minutes total, but UI never freezes
- Can pause/stop detection at any time

## Configuration

To adjust performance vs speed trade-off, modify constants in `object_detection_worker.rs`:

```rust
// Smaller batch = more responsive but slower overall
const BATCH_SIZE: usize = 5;  // Process 5 at a time

// Longer delay = more responsive but slower overall  
const BATCH_DELAY_MS: u64 = 200;  // 200ms between batches
```

Recommended values:
- **Fast machines**: `BATCH_SIZE = 20`, `BATCH_DELAY_MS = 50`
- **Slow machines**: `BATCH_SIZE = 5`, `BATCH_DELAY_MS = 200`
- **Default (balanced)**: `BATCH_SIZE = 10`, `BATCH_DELAY_MS = 100`

## Testing

1. **Indexing Tab**: Open Settings → Indexing tab
   - Should open immediately without freezing
   - Stats may take a moment to load (that's OK)
   - Both Color and Location sections should render immediately

2. **Batching**: Start object detection with 50+ photos
   - UI should remain responsive
   - Can still navigate, scroll, etc.
   - Progress updates every 10 photos

2. **Settings**: Open Settings → AI tab
   - Should open immediately without freezing
   - Stats may take a moment to load (that's OK)

3. **Model Download**: If model not available
   - Click object detection icon
   - Should see download progress toast
   - After download, detection starts automatically

## Future Improvements

For even better performance, consider:
1. **Parallel processing** with `rayon` (requires thread-safe database)
2. **Adaptive batching** based on system load
3. **Background service** that runs at low priority
4. **Smart scheduling** to detect during idle time
