# Implementation Plan

- [x] 1. Enhance ThumbnailCache module with LRU eviction and metadata tracking





  - Implement cache metadata structure to track entry sizes and access times
  - Add LRU eviction logic that triggers when cache exceeds 1GB
  - Implement metadata persistence to disk (metadata.json)
  - Add cache statistics calculation (total size, entry count)
  - _Requirements: 3.2, 3.1_

- [ ] 1.1 Write property test for LRU eviction
  - **Property 10: LRU eviction correctness**
  - **Validates: Requirements 3.2**

- [x] 2. Implement batch thumbnail generation with parallel processing





  - Add batch_generate_thumbnails command using rayon for parallelization
  - Implement progress event emission during batch processing
  - Add error collection for failed generations (continue on error)
  - Limit concurrent generations to CPU core count
  - _Requirements: 5.2, 5.5, 7.3_

- [ ] 2.1 Write property test for batch error resilience
  - **Property 9: Error resilience in batch processing**
  - **Validates: Requirements 5.5, 7.3**

- [ ] 2.2 Write property test for progress event monotonicity
  - **Property 8: Progress event monotonicity**
  - **Validates: Requirements 5.3**

- [x] 3. Add cache management commands


  - Implement get_cache_stats command returning CacheStats struct
  - Implement clear_thumbnail_cache command
  - Add cache size checking on startup
  - Implement automatic eviction when cache exceeds limit
  - _Requirements: 3.5, 3.2_

- [x] 4. Enhance thumbnail generation with format and quality improvements


  - Change output format from JPEG to WebP
  - Update cache key generation to use .webp extension
  - Verify aspect ratio preservation in generation logic
  - Ensure maximum dimensions constraint (400x400)
  - _Requirements: 4.5, 4.1, 4.3_

- [ ] 4.1 Write property test for aspect ratio preservation
  - **Property 5: Aspect ratio preservation**
  - **Validates: Requirements 4.1**

- [ ] 4.2 Write property test for maximum dimension constraint
  - **Property 6: Maximum dimension constraint**
  - **Validates: Requirements 4.3**

- [ ] 4.3 Write property test for WebP format output
  - **Property 7: WebP format output**
  - **Validates: Requirements 4.5**

- [x] 5. Implement cache invalidation on file modification



  - Update cache key generation to include modification time in hash
  - Add logic to detect stale thumbnails based on mtime mismatch
  - Implement automatic regeneration when source file is newer
  - _Requirements: 3.3_

- [ ] 5.1 Write property test for cache invalidation
  - **Property 3: Cache invalidation on modification**
  - **Validates: Requirements 3.3**

- [-] 6. Add thumbnail cleanup for deleted photos



  - Implement remove_thumbnail command that deletes cached thumbnail
  - Add batch cleanup command for multiple photos
  - Integrate cleanup into photo deletion workflow
  - _Requirements: 3.4_

- [-] 6.1 Write property test for thumbnail cleanup

  - **Property 4: Thumbnail cleanup on deletion**
  - **Validates: Requirements 3.4**

- [x] 7. Update TypeScript types and useTauri hook


  - Add CacheStats and ThumbnailProgress interfaces to types/index.ts
  - Add getThumbnail method to useTauri hook
  - Add batchGenerateThumbnails method with progress callback
  - Add getCacheStats and clearCache methods
  - _Requirements: 6.1, 6.2, 6.5_

- [x] 8. Enhance PhotoThumbnail component with lazy loading


  - Implement IntersectionObserver for viewport detection
  - Add isVisible state to track when thumbnail enters viewport
  - Request thumbnail only when isVisible becomes true
  - Add rootMargin of 200px for preloading near-visible thumbnails
  - Update to use getThumbnail from useTauri hook
  - _Requirements: 1.4, 1.5, 2.1_

- [ ] 8.1 Write property test for thumbnail caching consistency
  - **Property 1: Thumbnail caching consistency**
  - **Validates: Requirements 1.2, 2.1**

- [ ] 8.2 Write property test for thumbnail file persistence





  - **Property 2: Thumbnail file persistence**
  - **Validates: Requirements 3.1**
- [x] 9. Add loading and error states to PhotoThumbnail




- [ ] 9. Add loading and error states to PhotoThumbnail


  - Implement loading spinner while thumbnail generates
  - Add error placeholder with icon for failed thumbnails
  - Add retry logic with exponential backoff (3 attempts)
  - Fall back to original image if all retries fail
  - _Requirements: 2.4, 2.5, 7.1, 7.2_

- [x] 10. Implement hybrid thumbnail generation during directory scan



  - Generate first 30 thumbnails during scan (before app opens)
  - Emit progress events for first 30 thumbnails
  - Start background service for remaining photos after scan
  - Display progress bar during generation
  - _Requirements: 5.1, 5.2, 5.3_

- [x] 11. Add ThumbnailProgressBar component




  - Create component to display batch generation progress
  - Show completed/total count and percentage
  - Display current photo being processed
  - Auto-hide when generation completes
  - Style with Tailwind CSS
  - _Requirements: 5.3_

- [x] 12. Integrate virtual scrolling with react-window


  - Install react-window dependency
  - Create VirtualGalleryGrid component using FixedSizeGrid
  - Calculate dynamic column count based on viewport width
  - Configure overscanRowCount for smooth scrolling
  - Set appropriate column width and row height
  - _Requirements: 1.1, 1.4_

- [x] 13. Update GalleryGrid to use virtual scrolling


  - Replace standard grid with VirtualGalleryGrid
  - Pass photos array and click handlers
  - Maintain responsive column layout
  - Test with 10,000+ photos
  - _Requirements: 1.1_

- [x] 14. Add cache management UI in settings






  - Create CacheSettings component
  - Display cache statistics (size, count)
  - Add "Clear Cache" button
  - Show confirmation dialog before clearing
  - Update stats after clearing
  - _Requirements: 3.5_

- [ ] 15. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [x] 16. Performance testing and optimization





  - Test scrolling performance with 10,000+ photos
  - Measure thumbnail generation time
  - Profile memory usage during batch generation
  - Verify 60fps scrolling is maintained
  - Optimize bottlenecks if needed
  - _Requirements: 1.1, 2.2, 2.3_

- [x] 18. Implement cache metadata repair functionality
  - Add repair_cache_metadata() function to scan and validate all cache entries
  - Remove metadata entries for non-existent thumbnail files
  - Remove metadata entries for zero-byte (invalid) thumbnail files
  - Delete invalid thumbnail files from disk
  - Return count of removed entries
  - _Requirements: 8.1, 8.2, 8.3_

- [x] 18.1 Write property test for cache metadata consistency





  - **Property 11: Cache metadata consistency**
  - **Validates: Requirements 8.2, 8.3**

- [ ] 18.2 Write property test for cache repair idempotence
  - **Property 12: Cache repair idempotence**
  - **Validates: Requirements 8.1, 8.7**

- [x] 19. Add cache validation to get_cached_thumbnail
  - Verify thumbnail file actually exists before returning path
  - Check file size is greater than zero bytes
  - Remove invalid files automatically
  - Return None to trigger regeneration for missing/invalid thumbnails
  - _Requirements: 8.5, 8.6_

- [ ] 19.1 Write property test for thumbnail validation
  - **Property 13: Thumbnail validation before serving**
  - **Validates: Requirements 8.5**

- [x] 20. Integrate cache repair on application startup
  - Call repair_cache_metadata() during app initialization
  - Log number of entries repaired if any were found
  - Handle errors gracefully without blocking startup
  - _Requirements: 8.1, 8.4_

- [x] 21. Add background thumbnail regeneration after cache load
  - Trigger batch thumbnail generation when loading cached photos
  - Generate thumbnails for any photos missing from cache
  - Run in background without blocking UI
  - Show progress in console/UI
  - _Requirements: 8.6_

- [x] 21.1 Optimize batch thumbnail generation to prevent UI freeze
  - Create generate_thumbnail_only() function that doesn't save metadata
  - Modify batch_generate_thumbnails() to collect entries during generation
  - Batch metadata updates into single save operation at the end
  - Eliminate file system contention from concurrent metadata writes
  - _Requirements: 5.1, 5.4_

- [x] 21.1 Optimize batch thumbnail generation to prevent UI freeze
  - Create generate_thumbnail_only() function that doesn't save metadata
  - Modify batch_generate_thumbnails() to collect entries during generation
  - Batch metadata updates into single save operation at the end
  - Eliminate file system contention from concurrent metadata writes
  - _Requirements: 5.1, 5.4_

- [x] 22. Add cache repair command for manual use





  - Create repair_cache_metadata_command Tauri command
  - Expose command to frontend via useTauri hook
  - Add "Repair Cache" button in settings UI
  - Show results (number of entries repaired) to user
  - _Requirements: 8.1_

- [x] 23. Implement embedded thumbnail extraction from EXIF ✅
  - Add exif crate dependency to Cargo.toml
  - Implement extract_embedded_thumbnail() in embedded_thumbnail.rs
  - Extract thumbnail from EXIF JPEGInterchangeFormat tag
  - Decode embedded JPEG thumbnail data
  - Return DynamicImage for further processing
  - _Requirements: 8.1, 8.2_

- [x] 23.1 Write property test for embedded extraction priority ✅
  - **Property 14: Embedded thumbnail extraction priority**
  - **Validates: Requirements 8.1, 8.2**

- [x] 24. Integrate embedded thumbnail extraction into cache generation




  - Check has_embedded_thumbnail() before generating
  - Try extract_embedded_thumbnail() first
  - Validate extracted thumbnail quality (>= 200x200)
  - Save extracted thumbnail to cache if adequate
  - Fall back to generation if extraction fails or inadequate
  - _Requirements: 8.2, 8.3, 8.4, 8.6_

- [x] 24.1 Write property test for embedded thumbnail cache storage


  - **Property 17: Embedded thumbnail cache storage**
  - **Validates: Requirements 8.3**

- [x] 25. Implement chunked background thumbnail service





  - Create ThumbnailService struct with app_handle and is_running state
  - Implement start() method that spawns background thread
  - Skip first 30 photos (already generated during scan)
  - Process remaining photos in chunks of 5
  - Add 500ms pause between chunks using thread::sleep
  - Emit progress events after each chunk
  - _Requirements: 10.1, 10.2, 10.3, 10.4_

- [x] 25.1 Write property test for chunked processing consistency


  - **Property 15: Chunked processing consistency**
  - **Validates: Requirements 10.2, 10.3**

- [x] 26. Add display order prioritization to background service ✅
  - Modify start() to accept display_order parameter
  - Reorder photo paths by display priority before processing
  - Process visible photos first, then in scroll order
  - Skip first 30 (already done)
  - Updated Tauri command and TypeScript hook
  - _Requirements: 5.8, 10.6_

- [x] 27. Implement stop and resume capability for background service




  - Add stop() method to set is_running to false
  - Check is_running flag in processing loop
  - Break loop gracefully when stopped
  - On app restart, detect missing thumbnails and resume processing
  - _Requirements: 10.6_

- [x] 28. Integrate background service into frontend ✅
  - Add startThumbnailService to useTauri hook
  - Call startThumbnailService after scan completes
  - Listen for thumbnail-progress events
  - Update UI as thumbnails become available
  - Show background progress indicator in bottom-right corner
  - Listen for completion event to hide progress
  - _Requirements: 5.4, 5.6_

- [x] 28.1 Write property test for background processing non-blocking


  - **Property 18: Background processing non-blocking**
  - **Validates: Requirements 10.4, 10.5**

- [x] 29. Add first 30 priority to scan command ✅
  - Modify scan_directory_command to generate first 30 thumbnails
  - Emit progress events for first 30 (1/30, 2/30, etc.)
  - Use embedded extraction for first 30 if available
  - Return photos only after first 30 thumbnails ready
  - _Requirements: 5.1, 5.2_

- [x] 29.1 Write property test for first 30 viewport priority


  - **Property 16: First 30 viewport priority**
  - **Validates: Requirements 5.1, 5.2**

- [x] 30. Enhance progress UI for hybrid approach ✅
  - Show "Generating first 30 thumbnails..." during scan
  - Show "X of 30 complete" progress
  - Show "Background processing remaining photos..." after scan
  - Display background progress in status bar or footer
  - Add optional pause/resume controls
  - _Requirements: 5.3_

- [x] 31. Checkpoint - Ensure all hybrid implementation tests pass





  - Ensure all tests pass, ask the user if questions arise.

- [x] 32. Integration testing for hybrid approach





  - Test first 30 thumbnails generated during scan
  - Test app opens immediately with first 30 ready
  - Test background service processes remaining photos
  - Test chunked processing with 500ms pauses
  - Test embedded extraction for JPEG and RAW files
  - Test display order prioritization
  - Test resume capability on app restart
  - Test 60fps scrolling maintained during background processing
  - _Requirements: All_

- [ ] 33. Performance testing for hybrid approach
  - Test with 10,000+ photos
  - Measure time to first 30 thumbnails
  - Measure total time for all thumbnails
  - Verify embedded extraction speedup (3-25x)
  - Verify UI remains responsive during background processing
  - Measure CPU and memory usage
  - _Requirements: 1.1, 5.1, 5.2, 8.1, 10.4, 10.5_
