# Object Detection Testing Guide

## Overview

This document provides comprehensive testing guidance for the object detection feature in Picasero.

## Test Status

### Unit Tests ✅
- **Location:** `src-tauri/tests/object_detection_test.rs`
- **Status:** Implemented
- **Coverage:** Basic object detection functionality

### Integration Tests ⚠️
- **Status:** Manual testing required
- **Reason:** Full integration requires YOLO model and photo library

### Property Tests ⏸️
- **Status:** Marked as optional in tasks
- **Future:** Can be implemented for additional validation

## Manual Testing Checklist

### 1. Basic Object Detection

#### Test: Single Photo Detection
- [ ] Open photo in fullscreen viewer
- [ ] Press 'O' or click object detection button
- [ ] Verify bounding boxes appear
- [ ] Hover over boxes to see details
- [ ] Verify confidence scores displayed
- [ ] Check object class names are correct

**Expected Result:** Objects detected with bounding boxes, confidence scores, and class names

#### Test: No Objects Detected
- [ ] Use blank or abstract image
- [ ] Run object detection
- [ ] Verify "No objects detected" message
- [ ] Verify no errors thrown

**Expected Result:** Graceful handling with appropriate message

### 2. Batch Detection

#### Test: Start Batch Detection
- [ ] Open Settings
- [ ] Navigate to Object Detection section
- [ ] Click "Start Object Detection"
- [ ] Confirm dialog
- [ ] Verify progress bar appears
- [ ] Verify current photo name shown
- [ ] Verify percentage updates

**Expected Result:** Batch processing starts, progress tracked

#### Test: Pause and Resume
- [ ] Start batch detection
- [ ] Click "Pause" button
- [ ] Verify status shows "Paused"
- [ ] Click "Resume" button
- [ ] Verify processing continues
- [ ] Verify progress preserved

**Expected Result:** Pause/resume works correctly, no data loss

#### Test: Stop Detection
- [ ] Start batch detection
- [ ] Click "Stop" button
- [ ] Confirm dialog
- [ ] Verify processing stops
- [ ] Verify progress saved
- [ ] Restart detection
- [ ] Verify resumes from last photo

**Expected Result:** Stop works, progress preserved for resume

### 3. Manual Tagging

#### Test: Add Manual Tag
- [ ] Open photo in fullscreen viewer
- [ ] Enable manual tagging mode
- [ ] Draw bounding box around object
- [ ] Enter object class name
- [ ] Use autocomplete suggestions
- [ ] Submit tag
- [ ] Verify tag appears with manual indicator

**Expected Result:** Manual tag added successfully

#### Test: Remove Tag
- [ ] View photo with detections
- [ ] Click remove button on detection
- [ ] Verify detection removed
- [ ] Verify database updated

**Expected Result:** Tag removed successfully

### 4. Activity Suggestions

#### Test: View Suggestions
- [ ] Open photo with detected objects
- [ ] Press 'A' or click activity button
- [ ] Verify suggestions appear
- [ ] Verify confidence scores shown
- [ ] Verify matching objects listed

**Expected Result:** Activity suggestions displayed based on objects

#### Test: Accept Suggestion
- [ ] View activity suggestions
- [ ] Click accept on a suggestion
- [ ] Verify suggestion moves to "Current Activities"
- [ ] Verify removed from suggestions
- [ ] Verify saved to database

**Expected Result:** Activity tag added successfully

#### Test: Reject Suggestion
- [ ] View activity suggestions
- [ ] Click reject on a suggestion
- [ ] Verify suggestion removed
- [ ] Close and reopen panel
- [ ] Verify suggestion doesn't reappear

**Expected Result:** Rejection persists across sessions

#### Test: Add Custom Activity
- [ ] Open activity panel
- [ ] Click "Add Custom"
- [ ] Enter custom activity name
- [ ] Submit
- [ ] Verify appears in "Current Activities"
- [ ] Verify marked as "Manual"

**Expected Result:** Custom activity added successfully

### 5. Object Filtering

#### Test: Filter by Single Object
- [ ] Open object filter
- [ ] Select one object class
- [ ] Apply filter
- [ ] Verify only photos with that object shown
- [ ] Verify photo count accurate

**Expected Result:** Filtering works correctly

#### Test: Filter by Multiple Objects
- [ ] Open object filter
- [ ] Select multiple object classes
- [ ] Apply filter
- [ ] Verify photos with ANY selected object shown (union logic)
- [ ] Clear filter
- [ ] Verify all photos shown again

**Expected Result:** Multi-select filtering works with union logic

#### Test: Semantic Search
- [ ] Open object filter
- [ ] Type "animal" in search
- [ ] Verify animal-related objects suggested
- [ ] Select from suggestions
- [ ] Verify filter applied

**Expected Result:** Semantic search finds related objects

### 6. Activity Filtering

#### Test: Filter by Activity
- [ ] Open activity filter
- [ ] Select one or more activities
- [ ] Apply filter
- [ ] Verify only photos with those activities shown
- [ ] Verify photo count accurate

**Expected Result:** Activity filtering works correctly

### 7. Edge Cases

#### Test: Corrupted Image
- [ ] Add corrupted image file to library
- [ ] Run batch detection
- [ ] Verify error logged but processing continues
- [ ] Verify other photos processed successfully

**Expected Result:** Graceful error handling, no crash

#### Test: Very Large Image
- [ ] Use image >10000x10000 pixels
- [ ] Run detection
- [ ] Verify detection completes
- [ ] Verify bounding boxes scaled correctly

**Expected Result:** Large images handled correctly

#### Test: Empty Library
- [ ] Start detection with no photos
- [ ] Verify completes immediately
- [ ] Verify no errors

**Expected Result:** Empty library handled gracefully

#### Test: Model Not Available
- [ ] Rename or remove YOLO model file
- [ ] Open Settings
- [ ] Verify warning message shown
- [ ] Verify instructions provided
- [ ] Verify no crash

**Expected Result:** Clear error message, no crash

### 8. Performance Testing

#### Test: Detection Speed
- [ ] Run detection on 100 photos
- [ ] Measure total time
- [ ] Calculate photos per second
- [ ] Verify acceptable performance (>5 photos/sec)

**Expected Result:** Reasonable detection speed

#### Test: Memory Usage
- [ ] Start detection
- [ ] Monitor memory usage in Task Manager
- [ ] Verify stays under 500MB
- [ ] Verify no memory leaks

**Expected Result:** Acceptable memory usage

#### Test: UI Responsiveness
- [ ] Start batch detection
- [ ] Try navigating gallery
- [ ] Try opening photos
- [ ] Try using other features
- [ ] Verify UI remains responsive

**Expected Result:** Background processing doesn't block UI

### 9. Data Persistence

#### Test: Detection Persistence
- [ ] Run detection on photos
- [ ] Close application
- [ ] Reopen application
- [ ] View photos
- [ ] Verify detections still present

**Expected Result:** Detections persist across sessions

#### Test: Activity Tag Persistence
- [ ] Add activity tags
- [ ] Close application
- [ ] Reopen application
- [ ] View photos
- [ ] Verify activity tags still present

**Expected Result:** Activity tags persist across sessions

#### Test: Rejection Persistence
- [ ] Reject activity suggestions
- [ ] Close application
- [ ] Reopen application
- [ ] View same photo
- [ ] Verify rejected suggestions don't reappear

**Expected Result:** Rejections persist across sessions

### 10. Integration Testing

#### Test: Full Workflow
- [ ] Scan photo library
- [ ] Run batch object detection
- [ ] View detections in fullscreen viewer
- [ ] Add manual tags
- [ ] View activity suggestions
- [ ] Accept/reject activities
- [ ] Filter by objects
- [ ] Filter by activities
- [ ] Verify all features work together

**Expected Result:** Complete workflow functions correctly

## Automated Testing

### Running Unit Tests

```bash
# Run all tests
cargo test --manifest-path src-tauri/Cargo.toml

# Run object detection tests only
cargo test --manifest-path src-tauri/Cargo.toml object_detection

# Run with output
cargo test --manifest-path src-tauri/Cargo.toml object_detection -- --nocapture
```

### Test Coverage

Current test coverage:
- ✅ Object detector initialization
- ✅ COCO class loading
- ✅ Model availability check
- ⏸️ Detection accuracy (requires test images)
- ⏸️ Bounding box validation (requires test images)
- ⏸️ Activity suggestion logic (unit tests possible)

## Performance Benchmarks

### Target Performance
- **Single Photo Detection:** <500ms
- **Batch Processing:** >5 photos/second
- **Memory Usage:** <500MB total
- **UI Frame Rate:** 60 FPS maintained

### Actual Performance (Expected)
- **Single Photo Detection:** 100-300ms
- **Batch Processing:** 7-10 photos/second
- **Memory Usage:** 150-200MB typical
- **UI Frame Rate:** 60 FPS maintained

## Known Issues

### Windows PDB Error
- **Issue:** Test compilation may fail with PDB error on Windows
- **Cause:** Windows linker limitation with debug symbols
- **Workaround:** Clean build directory and retry
- **Impact:** Does not affect runtime functionality

### Model Download
- **Issue:** YOLO model not included in repository
- **Cause:** Large file size (30MB)
- **Solution:** Run `download_yolo_model.ps1` script
- **Impact:** Object detection unavailable until model downloaded

## Test Results Template

```
Test Date: ___________
Tester: ___________
Build Version: ___________

Basic Object Detection: [ ] Pass [ ] Fail
Batch Detection: [ ] Pass [ ] Fail
Manual Tagging: [ ] Pass [ ] Fail
Activity Suggestions: [ ] Pass [ ] Fail
Object Filtering: [ ] Pass [ ] Fail
Activity Filtering: [ ] Pass [ ] Fail
Edge Cases: [ ] Pass [ ] Fail
Performance: [ ] Pass [ ] Fail
Data Persistence: [ ] Pass [ ] Fail
Integration: [ ] Pass [ ] Fail

Notes:
_________________________________
_________________________________
_________________________________
```

## Debugging Tips

### Enable Debug Logging
```rust
// In object_detector.rs
eprintln!("Detection result: {:?}", detections);

// In object_detection_worker.rs
eprintln!("Processing photo: {}", photo.path);
```

### Check Database Contents
```rust
// In object_commands.rs
let db = get_database()?;
eprintln!("Total detections: {}", db.detections.len());
eprintln!("Total activity tags: {}", db.activity_tags.len());
```

### Monitor Progress Events
```typescript
// In React component
listen('object-detection-progress', (event) => {
  console.log('Progress:', event.payload);
});
```

## Conclusion

Comprehensive testing ensures the object detection feature is:
- ✅ Functional and reliable
- ✅ Performant and responsive
- ✅ User-friendly and intuitive
- ✅ Robust and error-resistant

All critical paths should be tested before release. Manual testing is essential for UI/UX validation.
