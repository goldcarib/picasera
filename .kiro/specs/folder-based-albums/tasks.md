# Implementation Plan: Folder-Based Albums

- [x] 1. Update data models and database schema
  - [x] Update Album struct in Rust with new fields (parent_id, folder_path, is_manual, is_orphaned)
  - [x] Update Album interface in TypeScript to match
  - [x] Create database migration for albums table (migrate_albums_to_hierarchy in migration.rs)
  - [x] Add indexes for parent_id and folder_path (already in schema.sql)
  - [x] Update insert_album and get_albums methods to handle new fields
  - _Requirements: 2.1, 4.1, 5.1, 6.3, 6.4_
  - **Status: COMPLETE** - All data models updated, migration function created, database methods handle new fields

- [ ]* 1.1 Write property test for album model
  - **Property 12: Manual album distinction**
  - **Validates: Requirements 5.1**

- [ ]* 1.2 Write property test for parent ID storage
  - **Property 18: Parent ID storage**
  - **Validates: Requirements 6.3**

- [x] 2. Implement database migration for existing albums

  - [x] Create migration function to add new columns (migrate_albums_to_hierarchy)
  - [x] Set is_manual=true for all existing albums
  - [x] Set parent_id=null and folder_path=null for existing albums
  - [x] Integrate migration into app startup (lib.rs)
  - [x] Test migration with sample data
  - _Requirements: 6.1, 6.2_
  - **Status: COMPLETE** - Migration runs automatically on app startup

- [ ]* 2.1 Write unit tests for migration
  - Test migration preserves existing album data
  - Test migration sets correct default values
  - Test migration is idempotent
  - _Requirements: 6.1, 6.2_

- [x] 3. Implement folder scanner module
  - [x] Create FolderScanner struct in Rust
  - [x] Implement build_folder_tree() to walk directory structure
  - [x] Implement folder_tree_to_albums() to convert tree to albums
  - [x] Handle empty parent folders (create parent albums)
  - _Requirements: 1.1, 1.2_
  - **Status: COMPLETE** - FolderScanner fully implemented in folder_scanner.rs

- [ ]* 3.1 Write property test for folder scanning
  - **Property 1: Album creation from folders**
  - **Validates: Requirements 1.1, 1.2**

- [ ]* 3.2 Write property test for album naming
  - **Property 2: Album naming from folders**
  - **Validates: Requirements 1.3**

- [x] 4. Implement unique album name generation
  - [x] Create generate_unique_name() function
  - [x] Handle duplicate folder names in different paths
  - [x] Use path-based disambiguation (e.g., "Photos (Vacation)", "Photos (Work)")
  - [x] Implement ensure_unique_names() to detect and fix duplicates
  - _Requirements: 1.4_
  - **Status: COMPLETE** - Unique name generation with parent folder disambiguation

- [ ]* 4.1 Write property test for unique names
  - **Property 3: Unique album names for duplicate folders**
  - **Validates: Requirements 1.4**

- [x] 5. Implement parent-child relationship tracking
  - [x] Update folder_tree_to_albums() to set parent_id
  - [x] Ensure parent albums are created before children
  - [x] Store folder_path for all folder-based albums
  - _Requirements: 2.1, 4.1_
  - **Status: COMPLETE** - Parent-child relationships properly tracked in album hierarchy

- [ ]* 5.1 Write property test for parent-child relationships
  - **Property 4: Parent-child relationship storage**
  - **Validates: Requirements 2.1**

- [ ]* 5.2 Write property test for folder path storage
  - **Property 7: Folder path storage**
  - **Validates: Requirements 4.1, 6.4**

- [x] 6. Update album repository for hierarchy
  - [x] Implement save_albums_with_hierarchy()
  - [x] Implement load_albums_with_hierarchy()
  - [x] Add validate_hierarchy() to check referential integrity
  - [x] Handle orphaned parent references gracefully
  - _Requirements: 6.1, 6.2, 6.5_
  - **Status: COMPLETE** - Hierarchy validation and persistence functions implemented in repository.rs

- [ ]* 6.1 Write property test for hierarchy persistence
  - **Property 17: Hierarchy persistence**
  - **Validates: Requirements 6.1, 6.2**

- [ ]* 6.2 Write property test for referential integrity
  - **Property 19: Referential integrity**
  - **Validates: Requirements 6.5**

- [x] 7. Implement scan_directory_with_albums command


  - Create new Tauri command that scans and creates albums
  - Integrate FolderScanner with existing photo scanning
  - Return both photos and albums in ScanResult
  - Update existing scan_directory to use new command
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

- [ ]* 7.1 Write integration test for directory scanning
  - Create test directory structure
  - Scan and verify albums created correctly
  - Verify hierarchy matches folder structure
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

- [x] 8. Implement rescan functionality


  - Create rescan_album_folders() command
  - Detect new folders and create albums
  - Detect renamed folders and update album names
  - Detect deleted folders and mark albums as orphaned
  - Preserve manually added photos in folder-based albums
  - _Requirements: 4.2, 4.3, 4.4, 4.5, 5.5_

- [ ]* 8.1 Write property test for rescan updates
  - **Property 8: Rescan updates hierarchy**
  - **Validates: Requirements 4.2**

- [ ]* 8.2 Write property test for folder rename
  - **Property 9: Folder rename updates album**
  - **Validates: Requirements 4.3**

- [ ]* 8.3 Write property test for deleted folders
  - **Property 10: Deleted folder marks orphaned**
  - **Validates: Requirements 4.4**

- [ ]* 8.4 Write property test for new folders
  - **Property 11: New folders create albums**
  - **Validates: Requirements 4.5**

- [ ]* 8.5 Write property test for manual photo preservation
  - **Property 16: Manual photo preservation on rescan**
  - **Validates: Requirements 5.5**

- [x] 9. Update album commands for hierarchy support


  - Update create_album_command to accept parent_id parameter
  - Update get_albums_command to return hierarchy information
  - Ensure add_photo_to_album works with folder-based albums
  - Update delete_album_command to handle children (cascade or prevent)
  - _Requirements: 5.3, 5.4_

- [ ]* 9.1 Write property test for manual album hierarchy
  - **Property 14: Manual album hierarchy support**
  - **Validates: Requirements 5.3**

- [ ]* 9.2 Write property test for photo addition
  - **Property 15: Photo addition to folder-based albums**
  - **Validates: Requirements 5.4**

- [ ]* 9.3 Write property test for mixed album retrieval
  - **Property 13: Mixed album retrieval**
  - **Validates: Requirements 5.2**

- [x] 10. Implement album filtering logic



  - Update photo filtering to use only direct album photos
  - Exclude child album photos from parent album view
  - Implement efficient database query for filtering
  - _Requirements: 2.5, 3.4_

- [ ]* 10.1 Write property test for album photo filtering
  - **Property 5: Album photo filtering**
  - **Validates: Requirements 2.5, 3.4**

- [ ]* 10.2 Write property test for direct photo count
  - **Property 6: Direct photo count**
  - **Validates: Requirements 3.5, 8.4**

- [x] 11. Create AlbumTree component


  - Create new AlbumTree.tsx component
  - Implement buildAlbumTree() utility to convert flat list to tree
  - Add expansion/collapse state management
  - Render albums with proper indentation
  - _Requirements: 2.2, 2.3, 2.4, 3.3_

- [ ]* 11.1 Write unit tests for tree building
  - Test buildAlbumTree() with various album structures
  - Test with no albums, flat albums, nested albums
  - Test with orphaned parent references
  - _Requirements: 2.2_

- [x] 12. Create AlbumTreeNode component


  - Create AlbumTreeNode.tsx for recursive rendering
  - Add expand/collapse button for parent albums
  - Implement indentation based on depth level
  - Add selection highlighting
  - _Requirements: 2.2, 2.3, 2.4, 3.1, 3.3_

- [ ]* 12.1 Write unit tests for tree node rendering
  - Test rendering with and without children
  - Test expansion state toggling
  - Test selection state
  - _Requirements: 2.3, 2.4_

- [x] 13. Create AlbumIcon component


  - Create AlbumIcon.tsx to display appropriate icon
  - Show folder icon for folder-based albums
  - Show different icon for manual albums
  - Show warning icon for orphaned albums
  - Add tooltip with folder path for folder-based albums
  - _Requirements: 8.1, 8.2, 8.3, 8.5_

- [ ]* 13.1 Write unit tests for icon selection
  - Test icon selection based on album type
  - Test tooltip content
  - Test orphaned album indicator
  - _Requirements: 8.1, 8.2, 8.3, 8.5_

- [x] 14. Update album store for hierarchy


  - Add expandedAlbumIds state to store
  - Add toggleAlbumExpansion action
  - Add getAlbumTree helper method
  - Add getChildAlbums and getParentAlbum helpers
  - _Requirements: 2.3, 2.4_

- [ ]* 14.1 Write unit tests for store helpers
  - Test getAlbumTree() builds correct structure
  - Test getChildAlbums() returns correct children
  - Test getParentAlbum() finds correct parent
  - _Requirements: 2.1_

- [x] 15. Integrate AlbumTree into main UI



  - Replace existing AlbumList with AlbumTree
  - Update album selection to use hierarchy
  - Ensure photo filtering works with hierarchical albums
  - Test with both manual and folder-based albums
  - _Requirements: 2.2, 3.4, 5.2_

- [ ]* 15.1 Write integration tests for album tree
  - Test album selection updates gallery
  - Test expansion/collapse doesn't affect selection
  - Test mixed manual and folder-based albums
  - _Requirements: 2.2, 3.4, 5.2_

- [x] 16. Update useTauri hook


  - Add scanDirectoryWithAlbums function
  - Add rescanAlbumFolders function
  - Add createManualAlbum function with parent_id parameter
  - Update error handling for new commands
  - _Requirements: 1.1, 4.2, 5.3_

- [ ]* 16.1 Write unit tests for hook functions
  - Test scanDirectoryWithAlbums returns albums
  - Test rescanAlbumFolders updates hierarchy
  - Test createManualAlbum with parent
  - _Requirements: 1.1, 4.2, 5.3_

- [x] 17. Add photo count display


  - Show direct photo count for each album
  - Exclude child album photos from count
  - Show child album count for parent albums
  - Update count display in AlbumTreeNode
  - _Requirements: 3.5, 8.4_

- [x] 18. Implement performance optimizations


  - Add virtualization for large album lists (react-window)
  - Implement lazy loading of child albums
  - Cache album tree structure in memory
  - Add database indexes for efficient queries
  - _Requirements: 7.1, 7.2, 7.3, 7.5_

- [ ]* 18.1 Write performance tests
  - Test loading 1000+ albums
  - Measure tree rendering time
  - Test filtering with 10,000+ photos
  - _Requirements: 7.1, 7.3_

- [x] 19. Add user feedback and visual polish


  - Add loading indicators during scan
  - Add success/error toasts for operations
  - Add confirmation dialog for destructive operations
  - Improve hover states and transitions
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ]* 19.1 Write UI interaction tests
  - Test loading indicators appear
  - Test toasts display correctly
  - Test confirmation dialogs work
  - _Requirements: 8.1, 8.2, 8.3_

- [x] 20. Update documentation


  - Update README with folder-based album feature
  - Document keyboard shortcuts for album navigation
  - Add troubleshooting guide for orphaned albums
  - Document rescan functionality

- [x] 21. Checkpoint - Ensure all tests pass




  - Ensure all tests pass, ask the user if questions arise.
