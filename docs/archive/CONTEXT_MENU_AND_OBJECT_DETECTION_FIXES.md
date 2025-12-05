# Context Menu and Object Detection Fixes

## Issues Fixed

### 1. Browser Context Menu in Sidebar/Toolbar
**Problem**: Right-clicking in the sidebar or toolbar showed the default browser context menu.

**Solution**: Added `onContextMenu={(e) => e.preventDefault()}` to both the sidebar (`<aside>`) and header (`<header>`) elements to disable the default context menu in these areas.

**Files Modified**:
- `src/components/GalleryView.tsx` - Added context menu prevention to sidebar and header

### 2. No Notification for Object Detection Start
**Problem**: Clicking the object detection icon provided no feedback about what was happening.

**Solution**: Added a toast notification that appears for 5 seconds when object detection starts, informing users that "Object detection started" and "Results will appear in search shortly".

**Files Modified**:
- `src/components/AIToggleButtons.tsx` - Added toast state and notification UI

## Issue Identified (Not Fixed)

### 3. Object Detection Freezing/Crashing App
**Problem**: Object detection is causing the app to freeze or crash.

**Root Cause**: Object detection is running **sequentially** in a single thread, processing photos one by one. This blocks the UI thread for large photo libraries.

**Location**: `src-tauri/src/object_detection_worker.rs` line 76:
```rust
for (index, photo) in photos.iter().enumerate().skip(start_index) {
    // Sequential processing - blocks for each photo
    let detections = detector.detect_objects_in_file(&path)?;
    // ...
}
```

**Recommended Fix** (requires more extensive changes):
1. Use `rayon` for parallel processing:
   ```rust
   use rayon::prelude::*;
   
   photos.par_iter().enumerate().for_each(|(index, photo)| {
       // Process photos in parallel
   });
   ```

2. Implement batching (process N photos at a time)
3. Add rate limiting to prevent overwhelming the system
4. Consider using a thread pool with configurable size

**Why Not Fixed Now**:
- Requires careful handling of shared state (detector, database)
- Need to ensure thread-safety for database writes
- Should add configuration for number of parallel workers
- Needs thorough testing to prevent race conditions

**Workaround for Users**:
- Process smaller batches of photos at a time
- Close other applications to free up resources
- Be patient - detection will complete eventually (just slowly)

## Testing

**Context Menu**:
1. Right-click in the sidebar → Should not show browser context menu
2. Right-click in the toolbar → Should not show browser context menu
3. Right-click on a photo → Should show custom photo context menu

**Object Detection Toast**:
1. Click the object detection icon (scan icon)
2. Should see toast notification: "Object detection started"
3. Toast should auto-dismiss after 5 seconds

## Notes

- The object detection sequential processing issue is a significant performance problem
- For libraries with 100+ photos, this will cause noticeable freezing
- Parallel processing implementation should be prioritized for next update
- Face detection likely has the same issue and should be checked
