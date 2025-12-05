# Implementation Plan: Image Editing and Enhanced Zoom

## Task List

- [x] 1. Set up backend image processing infrastructure


  - Create `src-tauri/src/image_processor.rs` module for image transformations
  - Add `image` crate dependency (version 0.24+) to Cargo.toml
  - Add `kamadak-exif` crate dependency (version 0.5+) for EXIF handling
  - Implement `ImageProcessor` struct with quality and metadata preservation settings
  - _Requirements: 1.1, 1.2, 1.3, 7.1_




- [ ] 2. Implement filename generation utilities
  - Create `src-tauri/src/filename_generator.rs` module
  - Implement `generate_edited_name()` function that appends operation suffix
  - Implement `ensure_unique()` function that handles conflicts with numeric suffixes
  - Add unit tests for filename generation with various edge cases


  - _Requirements: 1.4, 7.2, 9.4_


- [x] 2.1 Write property test for filename uniqueness



  - **Property 2: Edited filename uniqueness**
  - **Property 3: Filename conflict resolution**
  - **Property 12: Distinct filenames for multiple edits**
  - **Validates: Requirements 1.2, 1.4, 7.2, 7.5, 9.4**

- [ ] 3. Implement image rotation command
  - Create `rotate_image` Tauri command in `commands/edit_commands.rs`
  - Validate input path and rotation angle (must be multiple of 90)



  - Load image, apply rotation using `image` crate
  - Generate output filename with "_rotated" suffix
  - Save rotated image with EXIF metadata preservation
  - Return new file path to frontend
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.6_

- [ ] 3.1 Write property test for rotation
  - **Property 1: Original file preservation**
  - **Property 10: EXIF metadata preservation**
  - **Property 24: Error preservation on failure**

  - **Validates: Requirements 1.3, 1.6, 7.1**

- [ ] 4. Implement image cropping command
  - Create `crop_image` Tauri command in `commands/edit_commands.rs`

  - Validate input path and crop coordinates
  - Implement crop bounds validation to constrain to image dimensions
  - Load image and apply crop operation
  - Generate output filename with "_cropped" suffix
  - Save cropped image with EXIF metadata preservation
  - Return new file path to frontend
  - _Requirements: 2.3, 2.4, 2.5_

- [ ] 4.1 Write property test for cropping
  - **Property 1: Original file preservation**

  - **Property 4: Crop bounds validation**
  - **Property 10: EXIF metadata preservation**
  - **Validates: Requirements 2.4, 2.5, 7.1**


- [ ] 5. Implement filter application command
  - Create `apply_filters` Tauri command in `commands/edit_commands.rs`
  - Accept brightness, contrast, and saturation parameters
  - Validate filter values are within acceptable ranges (-100 to +100)
  - Load image and apply all filters in a single pass
  - Generate output filename with "_filtered" suffix
  - Save filtered image with EXIF metadata preservation
  - Return new file path to frontend
  - _Requirements: 3.3, 3.4, 3.5_

- [ ] 5.1 Write property test for filters
  - **Property 1: Original file preservation**
  - **Property 5: Multiple filter combination**
  - **Property 10: EXIF metadata preservation**
  - **Validates: Requirements 3.4, 3.5, 7.1**

- [x] 6. Implement EXIF metadata preservation

  - Create EXIF reading function using `kamadak-exif` crate
  - Create EXIF writing function to copy metadata to edited files
  - Handle cases where EXIF is missing or corrupted gracefully
  - Add unit tests for EXIF preservation with various image formats
  - _Requirements: 7.1_

- [x] 7. Integrate edit commands with photo index


  - Update `repository.rs` to add new photos to index after edits
  - Implement `add_photo_to_index()` function
  - Call index update after successful edit operations

  - Ensure index is persisted to disk after updates
  - _Requirements: 1.5, 7.3_

- [x] 7.1 Write property test for index synchronization

  - **Property 11: Index synchronization after edit**
  - **Validates: Requirements 1.5, 7.3**




- [ ] 8. Enhance zoom state management in FullscreenViewer
  - Add `ZoomState` interface with level, centerX, centerY, fitToScreen, animating


  - Add `PanState` interface with offsetX, offsetY, dragging, dragStart
  - Implement zoom bounds enforcement (0.25 to 5.0)
  - Add zoom level display in UI showing percentage
  - Reset zoom state when photo changes
  - _Requirements: 4.6, 5.5_


- [ ] 8.1 Write property test for zoom bounds
  - **Property 6: Zoom bounds enforcement**


  - **Property 17: UI zoom percentage display**
  - **Validates: Requirements 4.6, 5.5**

- [ ] 9. Implement smooth zoom animations with easing
  - Create `animateZoom()` function using requestAnimationFrame
  - Implement cubic ease-out easing function for natural feel
  - Set animation duration to 250ms

  - Handle animation cancellation when new zoom is triggered
  - Update zoom state during animation frames
  - _Requirements: 4.1, 4.4, 4.5_



- [ ] 9.1 Write property test for zoom animations
  - **Property 8: Zoom animation cancellation**
  - **Property 15: Zoom animation duration**
  - **Property 16: Zoom animation easing**
  - **Validates: Requirements 4.1, 4.4, 4.5**


- [ ] 10. Implement keyboard zoom controls
  - Add keyboard event handlers for '+', '-', '0', '1' keys


  - Implement zoom in/out by 0.25 (25%) steps
  - Calculate zoom center as viewport center for keyboard zoom
  - Implement fit-to-screen reset on '0' key
  - Implement actual size (100%) zoom on '1' key
  - _Requirements: 4.2, 5.6, 10.3, 10.4, 10.5, 10.6_



- [ ] 10.1 Write property test for keyboard zoom
  - **Property 7: Keyboard zoom step consistency**
  - **Property 13: Zoom center calculation for keyboard**
  - **Validates: Requirements 4.2, 5.6**

- [ ] 11. Implement mouse wheel zoom
  - Add wheel event handler to image element
  - Calculate zoom center based on mouse cursor position

  - Convert mouse coordinates to image coordinates
  - Apply zoom centered on cursor position
  - Prevent default scroll behavior
  - _Requirements: 4.3_

- [ ] 11.1 Write property test for mouse wheel zoom
  - **Property 14: Zoom center calculation for mouse wheel**
  - **Validates: Requirements 4.3**

- [ ] 12. Implement double-click zoom toggle
  - Add double-click event handler to image element
  - When at fit-to-screen, zoom to 100% centered on click position
  - When zoomed, return to fit-to-screen mode
  - Animate the transition smoothly
  - _Requirements: 5.1, 5.2_

- [ ] 13. Implement pan/drag functionality
  - Add mouse down/move/up event handlers for dragging
  - Calculate pan offset based on drag distance
  - Update image position using CSS transforms
  - Implement pan bounds to prevent dragging beyond image edges
  - Disable panning when image fits within viewport
  - Show grab cursor when panning is available
  - _Requirements: 5.3, 5.4_

- [ ] 13.1 Write property test for panning
  - **Property 9: Pan disable when image fits**
  - **Property 23: Pan offset updates during drag**
  - **Validates: Requirements 5.3, 5.4**

- [ ] 14. Create EditToolbar component
  - Create `src/components/viewer/EditToolbar.tsx`
  - Add buttons for rotate, crop, and filter operations
  - Show save/cancel buttons when in edit mode
  - Disable navigation controls during edit operations
  - Add loading spinner for processing state
  - Style with Tailwind CSS
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

- [ ] 14.1 Write property test for edit toolbar state
  - **Property 20: Navigation disabled during edit**
  - **Property 21: Loading indicator during processing**
  - **Validates: Requirements 6.2, 6.4**

- [ ] 15. Integrate rotation in FullscreenViewer
  - Update existing rotate button to use new backend command
  - Add error handling with user-friendly messages
  - Show success notification with new filename
  - Refresh photo index after successful rotation
  - Update UI to show the rotated image
  - _Requirements: 1.1, 1.6, 6.5_

- [ ] 15.1 Write property test for rotation integration
  - **Property 22: Success confirmation with filename**
  - **Validates: Requirements 6.5**

- [ ] 16. Create CropOverlay component
  - Create `src/components/viewer/CropOverlay.tsx`
  - Render draggable selection rectangle over image
  - Add resize handles at corners and edges
  - Display selection dimensions in pixels
  - Constrain selection to image bounds
  - Add save/cancel buttons
  - Style with semi-transparent overlay
  - _Requirements: 2.1, 2.2, 2.6_

- [ ] 16.1 Write property test for crop overlay
  - **Property 18: Crop dimension display updates**
  - **Validates: Requirements 2.2**

- [ ] 17. Integrate cropping in FullscreenViewer
  - Add crop mode state to viewer
  - Show CropOverlay when crop mode is active
  - Add 'C' keyboard shortcut to enter crop mode
  - Call backend crop command with selection coordinates
  - Handle crop confirmation and cancellation
  - Refresh photo index after successful crop
  - _Requirements: 2.3, 2.6, 10.2_

- [ ] 18. Create FilterPanel component
  - Create `src/components/viewer/FilterPanel.tsx`
  - Add sliders for brightness, contrast, and saturation
  - Implement real-time preview using CSS filters
  - Add reset button to clear all adjustments
  - Add apply/cancel buttons
  - Style as overlay panel with Tailwind CSS
  - _Requirements: 3.1, 3.2, 3.6_

- [ ] 18.1 Write property test for filter panel
  - **Property 19: Filter preview updates**
  - **Validates: Requirements 3.2**

- [ ] 19. Integrate filters in FullscreenViewer
  - Add filter mode state to viewer
  - Show FilterPanel when filter mode is active
  - Apply CSS filters for real-time preview
  - Call backend filter command with final values
  - Handle filter confirmation and cancellation
  - Refresh photo index after successful filter application
  - _Requirements: 3.3, 3.6_

- [ ] 20. Add keyboard shortcuts for edit operations
  - Add 'R' key handler for rotation
  - Add 'C' key handler for crop mode
  - Add 'Enter' key handler to save current edit
  - Add 'Escape' key handler to cancel current edit
  - Update keyboard hints in footer
  - Ensure shortcuts only work in appropriate modes
  - _Requirements: 10.1, 10.2, 10.7, 10.8_

- [ ] 21. Implement error handling and user feedback
  - Add toast notification system for success/error messages
  - Display user-friendly error messages for common failures
  - Handle disk space errors with space requirement info
  - Handle permission errors with helpful suggestions
  - Handle corrupted image errors gracefully
  - Log detailed errors to console for debugging
  - _Requirements: 1.6, 9.1, 9.2, 9.3, 9.5_

- [ ] 21.1 Write property test for error handling
  - **Property 24: Error preservation on failure**
  - **Validates: Requirements 1.6, 9.5**

- [ ] 22. Add progress indicators for long operations
  - Detect operations taking longer than 1 second
  - Show progress spinner or bar during processing
  - Disable UI controls during long operations
  - Allow cancellation of long-running operations (optional)
  - _Requirements: 8.4_

- [ ] 22.1 Write property test for progress indication
  - **Property 25: Long operation progress indication**
  - **Validates: Requirements 8.4**

- [ ] 23. Implement operation queueing
  - Create operation queue to handle multiple edits
  - Process operations sequentially without blocking UI
  - Use async/await for non-blocking execution
  - Show queue status in UI (optional)
  - _Requirements: 8.5_

- [ ] 23.1 Write property test for operation queueing
  - **Property 26: Sequential operation processing**
  - **Validates: Requirements 8.5**

- [ ] 24. Add useTauri hooks for edit commands
  - Add `rotateImage()` function to useTauri hook
  - Add `cropImage()` function to useTauri hook
  - Add `applyFilters()` function to useTauri hook
  - Implement consistent error handling for all commands
  - Add TypeScript types for command parameters and results
  - _Requirements: 1.1, 2.3, 3.3_

- [ ] 25. Update TypeScript types for edit operations
  - Add `EditOperation` type for operation tracking
  - Add `EditResult` type for command responses
  - Add `ZoomConfig` type for zoom settings
  - Add `FilterSettings` type for filter values
  - Ensure types match Rust structs exactly
  - _Requirements: All_

- [ ] 26. Checkpoint - Ensure all tests pass
  - Run all Rust unit tests and property tests
  - Run all TypeScript unit tests and property tests
  - Verify edit operations work end-to-end
  - Verify zoom animations are smooth and natural
  - Test with various image formats and sizes
  - Ensure all tests pass, ask the user if questions arise

- [ ] 27. Polish zoom experience to match Picasa feel
  - Fine-tune animation easing curves for natural feel
  - Adjust animation duration if needed (200-300ms range)
  - Test zoom responsiveness with rapid interactions
  - Verify zoom-to-cursor feels accurate
  - Ensure double-click toggle is intuitive
  - Test pan smoothness and bounds
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

- [ ] 28. Add visual polish and refinements
  - Add smooth transitions for edit mode entry/exit
  - Improve crop overlay visual design
  - Add hover effects to edit buttons
  - Improve loading indicators
  - Add subtle animations for notifications
  - Ensure consistent styling across all edit components
  - _Requirements: 6.1, 6.3, 6.4_

- [ ] 29. Final testing and bug fixes
  - Test all edit operations with various image formats
  - Test zoom and pan with different image sizes and aspect ratios
  - Test keyboard shortcuts in all modes
  - Test error scenarios (disk full, permissions, corrupt files)
  - Verify EXIF preservation across all operations
  - Test on different screen sizes and resolutions
  - Fix any discovered bugs
  - _Requirements: All_

## Notes

- All edit operations must preserve original files (non-destructive)
- Zoom animations should feel smooth and natural like Picasa
- Use requestAnimationFrame for 60fps animations
- EXIF metadata must be preserved in all edited images
- Error messages should be user-friendly and actionable
- All file paths must be validated and canonicalized
- Property-based tests are required and should run at least 100 iterations
- All tests must pass before moving to the next phase
