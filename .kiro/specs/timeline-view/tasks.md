# Implementation Plan

- [ ] 1. Create date grouping utility
  - Implement `groupPhotosByDate` function
  - Sort photos by date (newest first)
  - Handle photos without date metadata (use file modified date)
  - Group photos by day
  - _Requirements: 1.1, 1.2, 1.3, 2.1_

- [ ]* 1.1 Write unit tests for date grouping
  - Test chronological sorting
  - Test grouping by day
  - Test fallback to file modified date
  - Test with mixed date formats
  - _Requirements: 1.1, 1.2, 2.1_

- [ ] 2. Create DateGroup component
  - Create `DateGroup.tsx` component
  - Display date header with formatted date
  - Show photo count for the group
  - Render photos in responsive grid
  - Add collapse/expand functionality
  - Show preview thumbnails when collapsed
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [ ] 3. Create TimelineView component
  - Create `TimelineView.tsx` component
  - Implement virtual scrolling with react-window
  - Render DateGroup components
  - Handle photo click events
  - Implement infinite scroll loading
  - Start at most recent photos
  - _Requirements: 1.1, 1.4, 1.5, 5.1, 5.2_

- [ ]* 3.1 Write unit tests for TimelineView
  - Test rendering with various photo counts
  - Test virtual scrolling behavior
  - Test photo click handling
  - _Requirements: 1.1, 1.4, 5.1_

- [ ] 4. Create FloatingDateIndicator component
  - Create `FloatingDateIndicator.tsx` component
  - Display current viewing date
  - Show on scroll, hide after 2 seconds
  - Handle date range display (multiple dates visible)
  - Position without obstructing photos
  - Smooth fade in/out animations
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ] 5. Implement scroll position tracking
  - Track current visible date while scrolling
  - Update floating indicator
  - Debounce updates for performance
  - Calculate visible date from scroll position
  - _Requirements: 4.1, 4.2_

- [ ] 6. Create DatePicker component
  - Create `DatePicker.tsx` component
  - Display available years and months
  - Show photo counts for each period
  - Highlight current viewing date
  - Handle date selection
  - _Requirements: 3.1, 3.5_

- [ ] 7. Implement date jump functionality
  - Scroll to selected date from DatePicker
  - Handle dates with no photos (jump to nearest)
  - Highlight target date group
  - Smooth scroll animation
  - _Requirements: 3.2, 3.3, 3.4_

- [ ] 8. Add timeline view mode to store
  - Add `viewMode` state ('grid' | 'timeline')
  - Add `setViewMode` action
  - Add `timelineScrollPosition` state
  - Persist view mode preference
  - _Requirements: 6.1, 6.5_

- [ ] 9. Create view mode toggle button
  - Add timeline/grid toggle to header
  - Show current view mode
  - Switch between views on click
  - Preserve photo selection when switching
  - Maintain scroll context
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

- [ ] 10. Integrate timeline view with GalleryView
  - Conditionally render TimelineView or GalleryGrid
  - Pass filtered photos to timeline
  - Handle photo selection
  - Ensure filters work with timeline
  - _Requirements: 1.1, 6.1, 6.2_

- [ ] 11. Optimize timeline performance
  - Implement virtual scrolling with proper row heights
  - Memoize date groups calculation
  - Optimize re-renders with React.memo
  - Test with 10,000+ photos
  - Ensure 60fps scrolling
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ]* 11.1 Write performance tests
  - Test rendering time with large libraries
  - Test scroll performance
  - Test memory usage
  - _Requirements: 5.1, 5.2, 5.4_

- [ ] 12. Add collapse/expand state management
  - Track collapsed date groups in store
  - Persist collapsed state
  - Update UI when toggling
  - Show preview when collapsed
  - _Requirements: 2.4, 2.5_

- [ ] 13. Final testing and polish
  - Test with various photo library sizes
  - Test date picker with edge cases
  - Test view switching
  - Verify performance targets
  - Test with photos missing dates
  - Ensure responsive design
  - _Requirements: All_
