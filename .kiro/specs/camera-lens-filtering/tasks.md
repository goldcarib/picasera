# Implementation Plan

- [ ] 1. Extend Photo model with camera/lens fields
  - Add `camera_make`, `camera_model`, `lens_model` fields to Photo struct in Rust
  - Add corresponding fields to TypeScript Photo interface
  - Update serialization/deserialization
  - _Requirements: 1.1, 2.1, 3.1_

- [ ] 2. Enhance EXIF extraction for camera/lens data
  - Extract Make tag from EXIF (camera manufacturer)
  - Extract Model tag from EXIF (camera model)
  - Extract LensModel tag from EXIF
  - Implement camera make normalization (NIKON CORPORATION → Nikon)
  - Handle missing EXIF gracefully (set to None)
  - _Requirements: 1.1, 2.1, 3.1_

- [ ]* 2.1 Write unit tests for EXIF extraction
  - Test extraction with various camera brands
  - Test make normalization
  - Test handling of missing EXIF data
  - _Requirements: 1.1, 2.1, 3.1_

- [ ] 3. Create camera statistics commands
  - Implement `get_camera_statistics` Tauri command
  - Implement `get_lens_statistics` Tauri command
  - Calculate photo counts per camera/lens
  - Calculate usage percentages
  - Sort by usage (most used first)
  - _Requirements: 4.1, 4.2, 4.3_

- [ ]* 3.1 Write unit tests for statistics
  - Test camera count accuracy
  - Test lens count accuracy
  - Test percentage calculations
  - Test sorting by usage
  - _Requirements: 4.1, 4.2_

- [ ] 4. Create CameraFilter component
  - Create `CameraFilter.tsx` component
  - Add camera make dropdown
  - Add camera model dropdown (filtered by selected make)
  - Add lens dropdown
  - Display photo counts for each option
  - Add clear filter buttons
  - Style consistently with existing filters
  - _Requirements: 1.2, 1.3, 2.2, 2.3, 3.2, 3.3_

- [ ] 5. Integrate camera/lens filters with store
  - Add `cameraFilter` state to appStore
  - Add `lensFilter` state to appStore
  - Add `setCameraFilter` action
  - Add `setLensFilter` action
  - Persist filter state
  - _Requirements: 1.3, 2.3, 3.3_

- [ ] 6. Extend useFilteredPhotos hook
  - Add camera make filtering logic
  - Add camera model filtering logic
  - Add lens filtering logic
  - Ensure filters work with existing filters (date, location, color)
  - Optimize with useMemo
  - _Requirements: 1.3, 2.3, 3.3, 5.1, 5.2_

- [ ]* 6.1 Write unit tests for filter logic
  - Test camera make filter
  - Test camera model filter
  - Test lens filter
  - Test filter combinations
  - Test with missing camera data
  - _Requirements: 1.3, 2.3, 3.3, 5.1_

- [ ] 7. Add camera/lens filters to FilterBar
  - Add CameraFilter to FilterBar component
  - Position after color filter
  - Update layout to accommodate new filters
  - Ensure responsive design
  - _Requirements: 1.2, 2.2, 3.2_

- [ ] 8. Display camera/lens info in EXIF panel
  - Add camera make/model to ExifPanel
  - Add lens model to ExifPanel
  - Handle missing data gracefully ("Unknown Camera/Lens")
  - Format display consistently
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

- [ ] 9. Create gear statistics view (optional)
  - Add "Gear Stats" section to Settings
  - Display camera usage statistics
  - Display lens usage statistics
  - Make items clickable to apply filter
  - Show usage percentages
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ] 10. Re-index existing photos for camera/lens data
  - Add migration to extract camera/lens from existing photos
  - Show progress during re-indexing
  - Update UI when complete
  - _Requirements: 1.5_

- [ ] 11. Final testing and polish
  - Test with photos from multiple camera brands
  - Test filter combinations
  - Test performance with large libraries
  - Verify UI consistency across layouts
  - Test with photos missing camera data
  - _Requirements: All_
