# Implementation Plan

- [ ] 1. Create Library data model
  - Define Library struct in Rust
  - Add id, name, root_path, created_at, last_opened fields
  - Implement serialization/deserialization
  - Create TypeScript Library interface
  - _Requirements: 1.1, 8.1, 8.2_

- [ ] 2. Implement library registry
  - Create libraries.json file structure
  - Implement registry loading/saving
  - Add library to registry on creation
  - Remove library from registry on deletion
  - Track last active library
  - _Requirements: 1.1, 1.3, 5.3, 7.1_

- [ ] 3. Create LibraryManager in Rust
  - Implement LibraryManager struct
  - Add create_library command
  - Add get_libraries command
  - Add switch_library command
  - Add delete_library command
  - Add rename_library command
  - _Requirements: 1.1, 2.1, 5.1, 5.2_

- [ ]* 3.1 Write unit tests for LibraryManager
  - Test library creation
  - Test library switching
  - Test library deletion
  - Test library renaming
  - Test registry persistence
  - _Requirements: 1.1, 2.1, 5.1, 5.2_

- [ ] 4. Implement library-specific paths
  - Create library directory structure
  - Separate index.json per library
  - Separate albums.json per library
  - Separate settings.json per library
  - Separate cache directory per library
  - _Requirements: 3.1, 3.2, 3.3_

- [ ] 5. Implement library switching logic
  - Save current library state before switch
  - Close current library resources
  - Load new library index
  - Load new library settings
  - Update active library context
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [ ] 6. Create LibrarySwitcher component
  - Create `LibrarySwitcher.tsx` dropdown component
  - Display all available libraries
  - Highlight active library
  - Handle library selection
  - Show library photo counts
  - _Requirements: 2.1, 4.1, 4.2_

- [ ] 7. Create LibraryManager component
  - Create `LibraryManager.tsx` full management UI
  - Show list of all libraries
  - Add "Create Library" button
  - Add rename functionality
  - Add delete functionality with confirmation
  - Show library statistics
  - _Requirements: 1.1, 5.1, 5.2, 5.3, 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ] 8. Add library indicator to header
  - Display active library name in app header
  - Show library icon
  - Make clickable to open LibrarySwitcher
  - Show photo count
  - _Requirements: 4.1, 4.4, 4.5_

- [ ] 9. Implement library statistics
  - Calculate total photo count per library
  - Calculate total storage size per library
  - Calculate date range of photos
  - Count albums per library
  - Track last scan date
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ] 10. Add library switching confirmation
  - Show confirmation message after switch
  - Display new library name
  - Show loading state during switch
  - Handle switch errors gracefully
  - _Requirements: 2.5, 4.3_

- [ ] 11. Implement library import/export
  - Create export_library command
  - Package index, albums, settings into archive
  - Create import_library command
  - Validate imported library package
  - Handle path differences on import
  - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [ ] 12. Implement "remember last library" feature
  - Store last active library ID in registry
  - Load last library on app startup
  - Handle unavailable library gracefully
  - Restore previous view state
  - Allow setting default library
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [ ] 13. Implement move photos between libraries
  - Add "Move to Library" option in context menu
  - Show library selection dialog
  - Update source library index
  - Update destination library index
  - Preserve metadata and tags
  - Handle move errors
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [ ] 14. Optimize library switching performance
  - Implement async library loading
  - Show progress indicator
  - Lazy load library metadata
  - Cache library statistics
  - Test with large libraries (10,000+ photos)
  - Ensure switch completes in under 2 seconds
  - _Requirements: 2.5, 10.1, 10.2, 10.3, 10.4, 10.5_

- [ ]* 14.1 Write performance tests
  - Test library switching speed
  - Test with multiple large libraries
  - Test memory usage
  - _Requirements: 10.1, 10.2, 10.4_

- [ ] 15. Handle edge cases
  - Handle last library deletion (prompt for new)
  - Handle corrupted library index
  - Handle missing library directories
  - Handle duplicate library names
  - Test library operations during active scans
  - _Requirements: 1.5, 5.4, 5.5_

- [ ] 16. Final testing and polish
  - Test full library lifecycle
  - Test library switching with various states
  - Test import/export functionality
  - Test move photos between libraries
  - Verify performance targets
  - Test with multiple concurrent libraries
  - _Requirements: All_
