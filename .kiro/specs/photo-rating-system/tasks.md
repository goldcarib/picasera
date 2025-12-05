# Implementation Plan

- [x] 1. Add rating column to database

  - Add `rating INTEGER DEFAULT 0` column to photos table
  - Create index on rating column for fast filtering
  - Write migration function to run on app startup
  - Test migration with existing database
  - _Requirements: 8.1, 8.2, 8.3_


- [x] 2. Update Rust Photo model and repository ✅
  - Add `rating: i32` field to Photo struct
  - Update `load_index()` to include rating column
  - Update `save_index()` to save rating values
  - Implement `set_photo_rating(photo_path, rating)` function
  - Implement `get_rating_statistics()` function
  - _Requirements: 8.1, 8.3, 8.5_
  - **Status**: Complete - Database methods implemented with validation


- [ ] 3. Create Tauri commands for rating operations
  - Implement `set_photo_rating_command(photo_path, rating)`
  - Implement `batch_set_rating_command(photo_paths, rating)`
  - Implement `get_rating_statistics_command()`
  - Add input validation (rating must be 0-5)
  - Add proper error handling

  - _Requirements: 1.3, 4.3, 5.1_

- [ ] 4. Update TypeScript Photo type
  - Add `rating: number` field to Photo interface
  - Add RatingStats interface
  - Add RatingFilterOption type
  - Update Zustand store to include rating filter state
  - Add actions: setRatingFilter, updatePhotoRating
  - _Requirements: 1.4, 3.1, 5.1_

- [x] 5. Create StarRating component

  - Create reusable star rating widget
  - Implement 5 clickable stars
  - Add hover preview (highlight stars on hover)
  - Add click handler to set rating
  - Support readonly mode for display only
  - Add size variants (small, medium, large)
  - Style with gold filled stars and gray empty stars
  - _Requirements: 1.1, 1.2, 7.1, 7.2, 7.3_


- [ ] 6. Create RatingOverlay component
  - Create overlay that appears on photo hover
  - Position StarRating widget over photo
  - Add semi-transparent background
  - Implement fade in/out animation
  - Call set_photo_rating_command on star click
  - Update photo in store after rating change
  - _Requirements: 1.1, 1.2, 1.3, 1.4_


- [x] 7. Integrate RatingOverlay into PhotoThumbnail ✅

  - Add hover state to PhotoThumbnail
  - Show RatingOverlay when hovering
  - Display current rating persistently on thumbnail
  - Update rating display when changed
  - Add debounce to prevent flicker (100ms)
  - _Requirements: 1.1, 1.4, 7.1_
  - **Status**: Complete - Compact top-right corner widget design
  - **UX Improvement**: Changed from full-screen overlay to non-intrusive corner widget
  - Click propagation stopped to prevent accidental photo opening
  - Photo remains fully visible during rating

- [x] 8. Add rating display to fullscreen viewer

  - Add StarRating component to viewer header or info panel
  - Display current photo's rating
  - Make stars clickable to change rating

  - Update rating immediately on click
  - Update gallery thumbnail when rating changes
  - _Requirements: 2.1, 2.2, 2.3, 2.4_


- [x] 9. Add keyboard shortcuts for rating ✅
  - Add keyboard listener for keys 1-5 (set rating)
  - Add keyboard listener for key 0 (clear rating)
  - Work in both gallery and fullscreen viewer
  - Show visual feedback when rating via keyboard (StarRating component updates immediately)
  - Prevent conflicts with other shortcuts (Ctrl+0 and Ctrl+1 reserved for zoom)
  - _Requirements: 2.5_
  - **Status**: Complete - Keyboard shortcuts implemented in FullscreenViewer
  - Keys 1-5 set rating, 0 clears rating
  - Ctrl+0 = Fit to screen (zoom), Ctrl+1 = Actual size (zoom)
  - Disabled during edit modes (crop, filter, face tagging)

- [ ] 10. Create RatingFilter component
  - Create dropdown filter with rating options
  - Show options: 5★, 4+★, 3+★, 2+★, 1+★, Unrated
  - Display count for each rating level
  - Call get_rating_statistics_command to get counts
  - Update selected rating in store on selection
  - Show "Clear filter" option
  - _Requirements: 3.1, 5.1, 5.2_

- [ ] 11. Integrate RatingFilter into GalleryView
  - Add RatingFilter to filter bar
  - Connect to Zustand store (ratingFilter state)
  - Update useFilteredPhotos hook to filter by rating
  - Implement filter logic for each option (5★, 4+★, etc.)
  - Show rating filter chip when active
  - Combine rating filter with other filters (AND logic)
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [ ] 12. Implement batch rating
  - Add "Set Rating" to context menu for selected photos
  - Create BatchRatingDialog component
  - Show number of photos being rated
  - Display large StarRating widget
  - Call batch_set_rating_command on confirm
  - Update all affected photos in store
  - Show progress indicator for large batches
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ] 13. Add rating to search functionality
  - Update search logic to recognize "rating:5" syntax
  - Support "rating:4+" for range queries
  - Support "unrated" keyword
  - Combine rating search with filename search
  - Display rating in search results
  - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [ ] 14. Create rating statistics display
  - Add rating stats to Settings or Dashboard
  - Show count and percentage for each rating level
  - Display as bar chart or list
  - Make stats clickable to filter by that rating
  - Update stats when ratings change
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 15. Add visual polish and animations
  - Smooth star fill animation on hover
  - Fade in/out for rating overlay
  - Pulse effect when rating is set
  - Consistent star colors (gold filled, gray empty)
  - Proper contrast in dark mode
  - Hover effects on filter buttons
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [ ] 16. Test and optimize
  - Test single photo rating
  - Test batch photo rating
  - Test rating filter (all options)
  - Test search by rating
  - Test keyboard shortcuts
  - Test with large photo libraries (10,000+ photos)
  - Profile filter performance (<50ms target)
  - Test rating statistics accuracy
  - _Requirements: All_
