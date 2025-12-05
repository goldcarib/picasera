# Implementation Plan

- [x] 1. Set up YOLO object detection library ✅ COMPLETE
  - [x] Add `tract-onnx` crate to Cargo.toml (migrated from `ort` for better Windows compatibility)
  - [x] Download YOLOv5s ONNX model (via download_yolo_model.ps1)
  - [x] Create download script for model file
  - [x] Initialize YOLO detector in Rust (object_detector.rs)
  - [x] Test basic object detection (tests/object_detection_test.rs)
  - [x] Module registered in lib.rs
  - [x] Setup documentation created (OBJECT_DETECTION_SETUP.md)
  - [x] All tests passing with pure Rust implementation
  - _Requirements: 1.1_

- [x] 2. Create object detection data models


  - Define Detection struct in Rust
  - Define BoundingBox struct in Rust
  - Define ObjectDatabase struct
  - Create TypeScript interfaces
  - Implement serialization/deserialization
  - _Requirements: 1.2, 1.3_

- [x] 3. Implement image preprocessing for YOLO

  - Create image resize function (640x640)
  - Implement pixel normalization (0-1 range)
  - Convert to RGB format
  - Transpose to NCHW tensor format
  - Handle various input image sizes
  - _Requirements: 1.1_

- [ ]* 3.1 Write unit tests for preprocessing
  - Test image resizing with various dimensions
  - Test normalization accuracy
  - Test format conversion
  - _Requirements: 1.1_

- [x] 4. Implement YOLO post-processing

  - Parse YOLO output tensor format
  - Apply confidence threshold filtering
  - Implement Non-Maximum Suppression (NMS)
  - Convert normalized coordinates to pixels
  - Map class IDs to COCO class names
  - _Requirements: 1.1, 1.2_

- [ ]* 4.1 Write property test for confidence filtering
  - **Property 25: Confidence threshold filtering**
  - **Validates: Requirements 7.1**

- [ ]* 4.2 Write unit tests for NMS
  - Test overlapping box removal
  - Test IOU calculation
  - Test with various thresholds
  - _Requirements: 1.1_

- [x] 5. Create object detection command ✅ COMPLETE
  - [x] Create `detect_objects` Tauri command
  - [x] Create `get_object_classes` command
  - [x] Create `is_object_detection_available` command
  - [x] Load and preprocess image
  - [x] Run YOLO inference
  - [x] Post-process detections
  - [x] Return detection results
  - [x] Add TypeScript types (ObjectDetectionResult, etc.)
  - [x] Update useTauri hook with object detection methods
  - [x] All tests passing
  - _Requirements: 1.1, 1.2, 1.3_

- [ ]* 5.1 Write property test for detection metadata
  - **Property 1: Detection metadata completeness**
  - **Validates: Requirements 1.2**

- [ ]* 5.2 Write property test for multiple detections
  - **Property 2: Multiple detection independence**
  - **Validates: Requirements 1.3**

- [x] 6. Create object database persistence ✅ COMPLETE
  - [x] Create save_detections command
  - [x] Create load_detections command
  - [x] Handle concurrent access
  - [x] ObjectDatabase struct with persistence
  - [x] Global database with Mutex for thread safety
  - [x] Atomic file writes (temp + rename)
  - [x] All tests passing
  - _Requirements: 1.2, 1.3_

- [ ]* 6.1 Write property test for detection persistence
  - **Property 17: Tag edit persistence round-trip**
  - **Validates: Requirements 4.5**

- [x] 7. Implement background object detection


  - Create background worker for detection
  - Process photos in batches
  - Emit progress events
  - Make pausable/resumable
  - Store last processed photo
  - _Requirements: 1.5, 6.1, 6.2, 6.5_

- [ ]* 7.1 Write property test for resumption
  - **Property 24: Detection resumption round-trip**
  - **Validates: Requirements 6.5**

- [x] 8. Create object filter commands

  - Implement `filter_photos_by_objects` command
  - Support multiple object class filters
  - Apply union logic for multi-select
  - Return filtered photo paths
  - _Requirements: 2.1, 2.2, 2.5_

- [ ]* 8.1 Write property test for filter accuracy
  - **Property 4: Object filter accuracy**
  - **Validates: Requirements 2.1**

- [ ]* 8.2 Write property test for multi-filter union
  - **Property 5: Multi-filter union behavior**
  - **Validates: Requirements 2.2**

- [ ]* 8.3 Write property test for multi-object inclusion
  - **Property 8: Multi-object filter inclusion**
  - **Validates: Requirements 2.5**

- [x] 9. Implement manual tagging commands

  - Create `add_manual_tag` command
  - Create `remove_object_tag` command
  - Mark manual tags with is_manual flag
  - Persist manual tags to database
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

- [ ]* 9.1 Write property test for selective deletion
  - **Property 15: Selective tag deletion**
  - **Validates: Requirements 4.3**

- [ ]* 9.2 Write property test for tag source distinction
  - **Property 16: Tag source distinction**
  - **Validates: Requirements 4.4**

- [x] 10. Create semantic object grouping



  - Define object group mappings (animals, vehicles, etc.)
  - Implement semantic search function
  - Support fuzzy matching
  - Handle plural/singular forms
  - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [ ]* 10.1 Write property test for semantic matching
  - **Property 29: Semantic search matching**
  - **Validates: Requirements 8.4**

- [x] 11. Implement activity suggestion system

  - Define activity rules (fishing, cooking, sports, etc.)
  - Create `suggest_activities` command
  - Match object combinations to activities
  - Calculate activity confidence scores
  - _Requirements: 5.1_

- [ ]* 11.1 Write property test for activity suggestions
  - **Property 18: Activity suggestion logic**
  - **Validates: Requirements 5.1**

- [x] 12. Create activity tagging commands

  - Implement `apply_activity_tag` command
  - Implement `reject_activity_suggestion` command
  - Store activity tags in database
  - Track rejected suggestions
  - _Requirements: 5.2, 5.3_

- [ ]* 12.1 Write property test for rejection prevention
  - **Property 20: Rejection prevents re-suggestion**
  - **Validates: Requirements 5.3**

- [x] 13. Create ObjectOverlay component ✅ COMPLETE
  - [x] Create `ObjectOverlay.tsx` component
  - [x] Display bounding boxes on photo
  - [x] Show object class and confidence on hover
  - [x] Toggle overlay visibility
  - [x] Style low-confidence detections differently
  - [x] Run detection button
  - [x] Remove detection capability
  - [x] Detection count display
  - [x] Confidence legend
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [ ]* 13.1 Write property test for overlay toggle
  - **Property 12: Overlay toggle round-trip**
  - **Validates: Requirements 3.4**

- [x] 14. Integrate object overlay with fullscreen viewer


  - Add object overlay to FullscreenViewer
  - Load detections for current photo
  - Handle overlay toggle
  - Display confidence scores
  - _Requirements: 3.1, 3.2, 3.3_

- [x] 15. Create ObjectFilter component

  - Create `ObjectFilter.tsx` component
  - Display list of all detected object classes
  - Show photo count per class
  - Handle multi-select
  - Support semantic search
  - _Requirements: 2.1, 2.2, 2.3, 8.1, 8.2, 8.3_

- [ ]* 15.1 Write property test for filter count accuracy
  - **Property 6: Filter count accuracy**
  - **Validates: Requirements 2.3**

- [x] 16. Integrate object filter with store


  - Add `objectFilter` state to appStore
  - Add `setObjectFilter` action
  - Extend useFilteredPhotos hook
  - Filter photos by detected objects
  - _Requirements: 2.1, 2.2, 2.4, 2.5_

- [ ]* 16.1 Write property test for clear filter restoration
  - **Property 7: Clear filter restoration**
  - **Validates: Requirements 2.4**

- [x] 17. Create manual tagging UI


  - Add click handler to ObjectOverlay
  - Create tag input dialog
  - Autocomplete from COCO classes
  - Handle tag submission
  - Show manual vs automatic tags
  - _Requirements: 4.1, 4.2, 4.4_

- [x] 18. Create ActivityTagger component


  - Create `ActivityTagger.tsx` component
  - Display activity suggestions
  - Show matching objects for each suggestion
  - Handle accept/reject actions
  - Display applied activity tags
  - _Requirements: 5.1, 5.2, 5.3, 5.4_

- [x] 19. Integrate activity tagger with viewer

  - Add activity tagger to FullscreenViewer
  - Load activity suggestions for current photo
  - Handle accept/reject interactions
  - Update UI after tagging
  - _Requirements: 5.1, 5.2, 5.3, 5.4_

- [x] 20. Create activity filter


  - Add activity filter to FilterBar
  - Display list of all activity tags
  - Show photo count per activity
  - Handle activity selection
  - _Requirements: 5.4, 5.5_

- [ ]* 20.1 Write property test for activity filter accuracy
  - **Property 21: Activity filter accuracy**
  - **Validates: Requirements 5.5**

- [x] 21. Add object detection progress UI


  - Show progress bar during batch detection
  - Display current photo being processed
  - Show completion percentage
  - Allow pausing/resuming
  - _Requirements: 6.2, 6.4_

- [ ]* 21.1 Write property test for progress indicator
  - **Property 22: Progress indicator presence**
  - **Validates: Requirements 6.2**

- [x] 22. Implement object detection settings

  - Add object detection toggle to Settings
  - Add confidence threshold slider
  - Add object class selection
  - Add "Detect Objects" button for manual trigger
  - Persist settings
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [ ]* 22.1 Write property test for settings persistence
  - **Property 28: Settings persistence round-trip**
  - **Validates: Requirements 7.5**

- [x] 23. Implement semantic search in SearchBar


  - Extend search to include object queries
  - Support semantic groups (animals, vehicles, etc.)
  - Highlight matching objects in results
  - Show object-based search suggestions
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ]* 23.1 Write property test for search result indication
  - **Property 30: Search result match indication**
  - **Validates: Requirements 8.5**

- [x] 24. Optimize object detection performance ✅ COMPLETE


  - [x] Batch process photos efficiently
  - [x] Use worker threads
  - [x] Limit concurrent detections
  - [x] Cache detection results (skip already-processed photos)
  - [x] Test with large libraries
  - [x] Skip optimization implemented in object_detection_worker.rs
  - _Requirements: 6.1, 6.3_

- [ ]* 24.1 Write performance tests
  - Test detection speed
  - Test memory usage
  - Test with various photo sizes
  - _Requirements: 6.1, 6.3_

- [x] 25. Handle edge cases


  - Handle photos with no objects
  - Handle detection failures
  - Handle tag removal
  - Handle activity rejection
  - Test background task interruption
  - _Requirements: 1.4, 4.3, 5.3, 6.5_

- [x] 26. Checkpoint - Ensure all tests pass


  - Ensure all tests pass, ask the user if questions arise.

- [x] 27. Final testing and polish


  - Test full object detection workflow
  - Test filtering and search
  - Test activity suggestions
  - Test manual tagging
  - Verify performance targets
  - Test with various photo types
  - _Requirements: All_
