# Implementation Plan

- [x] 1. Add parallel processing to scanner


  - Update `src-tauri/Cargo.toml` to include `rayon` dependency
  - Modify `scan_directory_command` to use parallel metadata extraction
  - Replace sequential iteration with `par_iter()` for photo processing
  - Test that parallel processing produces same results as sequential
  - _Requirements: 1.1, 1.3, 1.5_

- [ ]* 1.1 Write property test for parallel scanner correctness
  - **Property 1: No colors during initial scan**
  - **Validates: Requirements 1.3**

- [ ]* 1.2 Write property test for immediate photo availability
  - **Property 2: Photos available immediately after scan**
  - **Validates: Requirements 1.5**

- [x] 2. Create ColorExtractionWorker service


  - Create new file `src-tauri/src/color_extraction_worker.rs`
  - Implement `ColorExtractionWorker` struct with state management (running, paused)
  - Implement `start()` method to begin extraction for photos without colors
  - Implement `pause()` and `resume()` methods for user control
  - Implement `stop()` method for graceful shutdown
  - Add 10ms throttle delay between photo processing
  - _Requirements: 2.1, 2.2, 2.3, 6.1_

- [x] 3. Implement progress tracking and event emission

  - Add progress counter tracking (completed/total)
  - Emit `color-extraction-progress` event every 5 photos
  - Emit `color-extraction-complete` event when finished
  - Include current photo path in progress events
  - _Requirements: 3.1, 3.4_

- [ ]* 3.1 Write property test for progress event accuracy
  - **Property 7: Progress events accuracy**
  - **Validates: Requirements 3.1**

- [ ]* 3.2 Write property test for completion event emission
  - **Property 8: Completion event emission**
  - **Validates: Requirements 3.4**

- [x] 4. Add database query functions for color extraction


  - Add `get_photos_without_colors()` function to `repository.rs`
  - Add `has_color_data()` function to check if photo has colors
  - Add `save_photo_colors()` function for single photo color storage
  - Optimize queries with proper SQL indexes
  - _Requirements: 2.3, 5.1, 5.2, 5.5_

- [ ]* 4.1 Write property test for selective color extraction
  - **Property 4: Only process photos without colors**
  - **Validates: Requirements 2.3**

- [ ]* 4.2 Write property test for immediate color storage
  - **Property 5: Colors saved immediately after extraction**
  - **Validates: Requirements 2.4**

- [x] 5. Integrate ColorExtractionWorker with scan command
  - Modify `scan_directory_command` to auto-start worker after scan
  - Spawn worker in background tokio task
  - Pass app handle to worker for event emission
  - Ensure worker starts only after photos are returned to frontend
  - _Requirements: 2.1, 2.5_

- [ ]* 5.1 Write property test for auto-start behavior
  - **Property 3: Auto-start color extraction after scan**
  - **Validates: Requirements 2.1**

- [ ]* 5.2 Write property test for resume after restart
  - **Property 6: Resume extraction after restart**
  - **Validates: Requirements 2.5**

- [x] 6. Implement error handling and recovery

  - Add try-catch blocks around color extraction calls
  - Log errors but continue processing remaining photos
  - Implement retry logic for database writes (3 attempts)
  - Track error count and emit error events after 3+ consecutive failures
  - Handle corrupted/unreadable image files gracefully
  - _Requirements: 7.1, 7.2, 7.3, 7.4_

- [ ]* 6.1 Write property test for error recovery
  - **Property 15: Continue after extraction errors**
  - **Validates: Requirements 7.1**

- [ ]* 6.2 Write property test for database retry logic
  - **Property 16: Database write retry**
  - **Validates: Requirements 7.3**

- [ ]* 6.3 Write property test for error event emission
  - **Property 17: Error event emission**
  - **Validates: Requirements 7.4**

- [x] 7. Add Tauri commands for worker control


  - Create `get_color_extraction_status` command in `color_commands.rs`
  - Create `pause_color_extraction` command
  - Create `resume_color_extraction` command
  - Create `get_photos_without_colors_count` command for status display
  - Return `ColorExtractionStatus` struct with all status fields
  - _Requirements: 8.1, 8.2, 8.3_

- [ ]* 7.1 Write property test for pause functionality
  - **Property 18: Pause preserves state**
  - **Validates: Requirements 8.2**

- [ ]* 7.2 Write property test for resume functionality
  - **Property 19: Resume continues from saved state**
  - **Validates: Requirements 8.3**

- [x] 8. Update frontend state management


  - Add `colorExtractionStatus` to `appStore.ts`
  - Add `setColorExtractionStatus` action
  - Create event listeners for progress and completion events
  - Update status state when events are received
  - _Requirements: 3.2, 3.3, 3.5_

- [x] 9. Create progress indicator UI in FilterBar


  - Add progress display showing "Extracting colors: X/Y"
  - Add animated pulse indicator when extraction is running
  - Show paused status when extraction is paused
  - Remove progress indicator when extraction completes
  - _Requirements: 3.2, 3.3, 3.5_

- [x] 10. Update ColorFilter component for availability





  - Disable color filter button when extraction is running
  - Add tooltip explaining extraction status
  - Auto-enable filter when extraction completes
  - Show message if user tries to filter before extraction completes
  - _Requirements: 4.1, 4.2, 4.3_

- [x] 11. Add color extraction controls to Settings


  - Create new section in IndexingTab for color extraction
  - Add progress bar showing extraction status
  - Add pause/resume button
  - Add "Re-extract All Colors" button
  - Display count of photos without colors
  - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [x] 12. Implement color data preservation on re-scan


  - Modify metadata extraction to check for existing color data
  - Compare file modification time with stored data
  - Skip color extraction if file unchanged and colors exist
  - Update color data only if file modified
  - _Requirements: 5.3, 5.5_

- [ ]* 12.1 Write property test for color preservation
  - **Property 12: Preserve colors on re-scan**
  - **Validates: Requirements 5.3**

- [ ]* 12.2 Write property test for skipping existing colors
  - **Property 13: Skip photos with existing colors**
  - **Validates: Requirements 5.5**

- [x] 13. Add graceful shutdown handling


  - Implement shutdown signal handling in worker
  - Save current progress when application closes
  - Stop extraction cleanly without data loss
  - Ensure database transactions are committed
  - _Requirements: 6.4_

- [ ]* 13.1 Write property test for graceful shutdown
  - **Property 14: Graceful stop and save progress**
  - **Validates: Requirements 6.4**

- [x] 14. Implement color filter database queries


  - Ensure color filter uses cached database data
  - Optimize query performance with proper indexes
  - Add query function that retrieves colors from photo_colors table
  - Test query performance with 10,000+ photos
  - _Requirements: 4.4_

- [ ]* 14.1 Write property test for cached color queries
  - **Property 9: Color filter uses cached data**
  - **Validates: Requirements 4.4**

- [x] 15. Add validation for stored color data



  - Verify exactly 5 colors stored per photo (or fewer)
  - Validate RGB values are in range 0-255
  - Validate position index is in range 0-4
  - Add database constraints for data integrity
  - _Requirements: 5.1, 5.2_

- [ ]* 15.1 Write property test for five colors storage
  - **Property 10: Five colors stored per photo**
  - **Validates: Requirements 5.1**

- [ ]* 15.2 Write property test for complete color data
  - **Property 11: Complete color data storage**
  - **Validates: Requirements 5.2**

- [x] 16. Implement re-extract all colors functionality


  - Add command to clear all color data from database
  - Trigger full color extraction for all photos
  - Show progress during re-extraction
  - Update UI when re-extraction completes
  - _Requirements: 8.4, 8.5_

- [ ]* 16.1 Write property test for re-scan behavior
  - **Property 20: Re-scan triggers full extraction**
  - **Validates: Requirements 8.4**

- [ ]* 16.2 Write property test for database clear
  - **Property 21: Clear database removes all colors**
  - **Validates: Requirements 8.5**

- [x] 17. Add event listeners to frontend


  - Listen for `color-extraction-progress` events
  - Listen for `color-extraction-complete` events
  - Listen for `color-extraction-error` events
  - Update store state when events are received
  - Clean up event listeners on component unmount
  - _Requirements: 3.1, 3.4, 7.4_

- [x] 18. Create error display UI


  - Show error notification when extraction errors occur
  - Display which photos failed and why
  - Provide option to retry failed photos
  - Show error count in Settings
  - _Requirements: 7.5_

- [x] 19. Checkpoint - Ensure all tests pass


  - Run all property-based tests
  - Run integration tests
  - Verify color extraction works end-to-end
  - Test pause/resume functionality
  - Test error handling with corrupted files
  - Verify performance targets are met

- [ ]* 19.1 Write integration test for end-to-end flow
  - Test scan → auto-extract → filter workflow
  - Verify photos appear immediately
  - Verify color filter becomes available
  - Test with 100+ photos

- [ ]* 19.2 Write integration test for pause/resume flow
  - Start extraction, pause at 50%
  - Restart application
  - Verify extraction resumes from 50%

- [ ]* 19.3 Write performance test for parallel scanning
  - Measure scan time with 1000 photos
  - Verify < 5 second target
  - Compare with sequential baseline

- [ ]* 19.4 Write performance test for color extraction
  - Measure extraction time per photo
  - Verify 50-200ms range
  - Test UI responsiveness during extraction

- [x] 20. Documentation and polish



  - Update README with color extraction information
  - Document new Tauri commands
  - Add code comments for worker implementation
  - Create user guide for color extraction features
  - _Requirements: All_
