# Implementation Plan

- [x] 1. Create backend commands for system folder paths and multi-directory scanning
  - ✅ Implemented `get_system_folders_command` using `dirs` crate to return Documents, Pictures, Desktop, Downloads paths
  - ✅ Implemented `scan_multiple_directories_command` to scan multiple paths in parallel with deduplication
  - ✅ Implemented `scan_all_drives_command` to enumerate and scan all accessible drives
  - ✅ Added platform-specific system directory exclusions (Windows, Program Files, System, etc.)
  - ✅ Handle permission errors gracefully without crashing
  - ✅ Commands registered in lib.rs
  - _Requirements: 2.5, 3.2, 3.3_

- [ ]* 1.1 Write property test for multi-directory scanning
  - **Property 4: Scan path correctness**
  - **Validates: Requirements 2.5, 4.4**

- [ ]* 1.2 Write property test for permission error handling
  - **Property 10: Permission error handling**
  - **Validates: Requirements 3.3**




- [x] 2. Update frontend hooks to support new scan commands
  - ✅ Added `getSystemFolders()` function to useTauri hook
  - ✅ Added `scanMultipleDirectories()` function to useTauri hook
  - ✅ Added `scanAllDrives()` function to useTauri hook
  - ✅ Type definitions match backend SystemFolders interface


  - ✅ All functions have proper error handling
  - ✅ TypeScript compilation passes
  - _Requirements: 2.1, 3.1, 4.1_

- [x] 3. Create ImportOptionsSelector component
  - ✅ Created new component file `src/components/setup/ImportOptionsSelector.tsx`
  - ✅ Implemented three radio button options: Common Folders, Whole Computer, Custom Folder
  - ✅ Added proper TypeScript types for props and state
  - ✅ Implemented mutual exclusivity logic for option selection
  - ✅ Styled with Tailwind CSS matching existing design
  - _Requirements: 1.2, 1.3_

- [ ]* 3.1 Write unit test for option mutual exclusivity
  - Test that selecting one option deselects others
  - Test that only one option can be selected at a time


  - _Requirements: 1.3_

- [ ]* 3.2 Write property test for mutual exclusivity
  - **Property 1: Mutual exclusivity of import options**
  - **Validates: Requirements 1.3**

- [x] 4. Create FolderToggles component

  - Create new component file `src/components/setup/FolderToggles.tsx`
  - Implement horizontal layout with 4 toggle cards (Documents, Pictures, Desktop, Downloads)
  - Display folder name and full path in each card
  - Implement toggle on/off functionality



  - Add hover effects and visual feedback
  - Handle cases where system folders are unavailable
  - _Requirements: 2.1, 2.2, 2.3_

- [ ]* 4.1 Write property test for folder toggle state
  - **Property 2: Folder toggle state management**
  - **Validates: Requirements 2.2, 2.3**

- [x] 5. Create ImportPreview component

  - Create new component file `src/components/setup/ImportPreview.tsx`
  - Display selected folder paths for common mode



  - Display warning message for whole computer mode
  - Display selected path for custom mode
  - Show empty state when no option selected
  - Add tooltip support for truncated paths
  - _Requirements: 7.1, 7.2, 7.3, 7.5_

- [ ]* 5.1 Write unit tests for preview display
  - Test preview shows correct information for each mode
  - Test tooltip appears on hover for long paths
  - _Requirements: 7.1, 7.2, 7.3, 7.5_

- [x] 6. Refactor SetupScreen component with new import options
  - ✅ Added state management for import mode and folder selections
  - ✅ Integrated ImportOptionsSelector component
  - ✅ Conditionally render FolderToggles when common mode selected
  - ✅ Integrated ImportPreview component
  - ✅ Updated import button enable/disable logic
  - ✅ Added header text "Picasera is ready to search for pictures on your computer"
  - _Requirements: 1.1, 1.4, 1.5, 2.4_

- [ ]* 6.1 Write property test for import button logic
  - **Property 3: Import button enablement logic**
  - **Validates: Requirements 1.5, 2.4**

- [ ]* 6.2 Write unit tests for SetupScreen state management
  - Test initial state has no option selected
  - Test import button is disabled initially
  - Test state updates correctly on user interactions
  - _Requirements: 1.4, 1.5_

- [x] 7. Implement common folders import flow

  - Call `getSystemFolders()` on component mount to get folder paths
  - Handle folder toggle changes and update state
  - On import click, call `scanMultipleDirectories()` with selected folder paths
  - Reuse existing progress display and photo-discovered event handling
  - Handle errors and display user-friendly messages
  - _Requirements: 2.5, 5.1, 5.2, 5.5_

- [ ]* 7.1 Write property test for progress events
  - **Property 7: Progress event emission**
  - **Validates: Requirements 5.1, 5.2**

- [ ]* 7.2 Write property test for error handling
  - **Property 5: Error handling consistency**
  - **Validates: Requirements 5.5**

- [x] 8. Implement whole computer import flow

  - On option select, display warning about scan duration
  - On import click, call `scanAllDrives()` command
  - Display progress with current drive/directory being scanned
  - Reuse existing photo-discovered event handling
  - Handle permission errors gracefully
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [ ]* 8.1 Write integration test for whole computer scan
  - Test that scan completes without crashing
  - Test that progress events are emitted
  - Test that final count is displayed
  - _Requirements: 3.2, 3.4, 3.5_

- [x] 9. Update custom folder import flow

  - Keep existing folder dialog behavior
  - Update to deselect option if dialog is cancelled
  - Ensure import button enables after folder selection
  - Call `scan_directory_command` (NOT scan_directory_with_albums_command)
  - Maintain backward compatibility with existing behavior
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [ ]* 9.1 Write unit tests for custom folder flow
  - Test dialog opens on option select
  - Test option deselects on dialog cancel
  - Test import button enables after folder selection
  - _Requirements: 4.1, 4.2, 4.3_

- [x] 10. Remove folder-based album creation



  - Update all scan operations to use `scan_directory_command` instead of `scan_directory_with_albums_command`
  - Remove album loading from GalleryView component on startup
  - Remove folder-based album display from sidebar
  - Keep manual album creation functionality intact
  - Update database queries to not load folder-based albums
  - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [ ]* 10.1 Write property test for no album creation
  - **Property 6: No automatic album creation**
  - **Validates: Requirements 6.1**

- [ ]* 10.2 Write unit tests for album removal
  - Test that scan operations don't create albums
  - Test that gallery doesn't load folder-based albums
  - Test that manual albums still work
  - _Requirements: 6.2, 6.3, 6.4, 6.5_

- [x] 11. Ensure database persistence works for all import modes
  - ✅ All import modes save photos to database via `saveIndex(photos)` call
  - ✅ All import modes transition to gallery view via `setLoading(false)` after scan
  - ✅ Photos loaded correctly from database via `load_index_command` 
  - ✅ No albums created during import (uses scan commands without album creation)
  - ✅ Large library optimization: >1000 photos use progressive loading to avoid UI freeze
  - _Requirements: 5.3, 5.4_

- [ ]* 11.1 Write property test for database persistence
  - **Property 8: Database persistence consistency**
  - **Validates: Requirements 5.3, 5.4**

- [ ] 12. Implement UI reactivity and visual feedback
  - Ensure all state changes update UI immediately
  - Add loading states for system folder retrieval
  - Add visual feedback for toggle interactions
  - Add visual indication of selected import option
  - Add helper text when import button is disabled
  - _Requirements: 7.4, 8.1, 8.4, 8.5_

- [ ]* 12.1 Write property test for UI reactivity
  - **Property 9: UI state reactivity**
  - **Validates: Requirements 7.4**

- [ ]* 12.2 Write unit tests for visual feedback
  - Test that selected option is visually indicated
  - Test that disabled button shows helper text
  - _Requirements: 8.4, 8.5_

- [ ] 13. Add responsive design for different screen sizes
  - Implement horizontal layout for folder toggles on desktop
  - Implement 2x2 grid for folder toggles on tablet
  - Implement vertical stack for folder toggles on mobile
  - Test layout on different screen sizes
  - Ensure all elements are accessible on mobile
  - _Requirements: 8.1_

- [ ]* 13.1 Write unit tests for responsive layout
  - Test that layout changes based on screen size
  - Test that all elements remain accessible
  - _Requirements: 8.1_

- [ ] 14. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 15. Cross-platform testing and polish
  - Test on Windows with system folder paths
  - Test on macOS with system folder paths
  - Test on Linux with XDG directories
  - Verify whole computer scan works on all platforms
  - Verify system directory exclusions work correctly
  - Polish UI styling and animations
  - _Requirements: All_

- [ ]* 15.1 Write integration tests for cross-platform compatibility
  - Test system folder retrieval on all platforms
  - Test drive enumeration on all platforms
  - Test system directory exclusions
  - _Requirements: 2.1, 3.2, 3.3_

- [ ] 16. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.
