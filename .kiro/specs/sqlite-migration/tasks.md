# Implementation Plan - SQLite Database (Streamlined)

## Core Database Setup

- [x] 1. Add SQLite dependencies
  - Add `rusqlite` with bundled feature to Cargo.toml
  - Add `r2d2` and `r2d2_sqlite` for connection pooling
  - Add `chrono` for timestamps
  - Test compilation
  - _Requirements: 1.1, 1.2_

- [x] 2. Create database schema SQL file
  - Create `schema.sql` with all table definitions
  - Define photos table with all columns
  - Define exif_data table with foreign key
  - Define photo_colors table
  - Define albums and album_photos tables
  - Define people and face_detections tables
  - Define object_detections table
  - Define activity_tags table
  - Define schema_version table
  - Add all indexes for performance (30+ indexes)
  - _Requirements: 1.2, 10.1, 10.2, 10.3, 10.4_

- [x] 3. Create Database struct and connection management
  - Create `database.rs` module
  - Implement Database struct with Connection
  - Implement `new()` to open/create database
  - Enable foreign keys pragma
  - Implement `initialize_schema()` method
  - Handle database file path resolution
  - Configure WAL mode and performance settings
  - _Requirements: 1.1, 1.2_

- [x] 4. Implement photo CRUD operations
  - Create `insert_photo()` method
  - Create `get_photo()` method
  - Create `get_photos()` with filters
  - Create `update_photo()` method
  - Create `delete_photo()` method
  - Create `batch_insert_photos()` for performance
  - Use transactions for multi-table operations
  - _Requirements: 2.1, 2.2, 2.3, 2.5_

- [x] 5. Implement album operations
  - Create `insert_album()` method
  - Create `get_albums()` method
  - Create `get_album_photos()` method
  - Use junction table for many-to-many
  - _Requirements: 5.1, 5.2_

- [x] 6. Update repository.rs to use SQLite
  - Replace JSON load/save with SQLite calls
  - Update `save_index()` to use database
  - Update `load_index()` to use database
  - Update `save_albums()` to use database
  - Update `load_albums()` to use database
  - Keep JSON functions for backward compatibility
  - _Requirements: 2.1, 2.2, 2.3, 8.1, 8.2, 8.3_

- [x] 7. Update Tauri commands for SQLite
  - Verify all commands use repository layer
  - Commands automatically use SQLite through repository
  - Ensure all commands use transactions
  - _Requirements: 2.1, 2.5, 9.1, 9.2_

- [x] 8. Add database utility commands
  - Create `get_database_stats` command
  - Create `get_database_path` command
  - Create `is_using_sqlite` command
  - _Requirements: 2.1_

- [x] 9. Fix Windows path prefix issue
  - Strip `\\?\` prefix from canonicalized paths
  - Update scanner.rs with `strip_windows_prefix()`
  - Update metadata.rs with `normalize_path_string()`
  - _Requirements: 1.2_

## Optional Migration Support (For Production)

- [x] 10. Create basic migration module
  - Implement `migrate_from_json()` function
  - Create backup functionality
  - Add verification step
  - _Requirements: 1.3, 7.1_

## Future Enhancements (Not Needed for Test Phase)

- [x] 11. Implement EXIF and color data operations


  - Add methods for EXIF CRUD
  - Add methods for color CRUD
  - _Requirements: 3.1, 3.4, 3.5_

- [x] 12. Implement face detection operations

  - Add face detection CRUD methods
  - Add people CRUD methods
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [x] 13. Implement object detection operations

  - Add object detection CRUD methods
  - _Requirements: 4.1, 4.2, 4.3, 4.4_

- [x] 14. Implement activity tag operations


  - Add activity tag CRUD methods
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 15. Implement connection pooling


  - Create DatabasePool struct
  - Configure pool with max connections
  - Update commands to use pool
  - _Requirements: 9.5_

- [x] 16. Add query optimization

  - Implement prepared statements caching
  - Add query result caching
  - Profile slow queries
  - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [x] 17. Performance testing

  - Test with 10,000 photos
  - Test with 100,000 photos
  - Measure query performance
  - Verify performance targets met
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_



- [ ] 18. Schema versioning system
  - Implement migration versioning
  - Add `apply_migrations()` function
  - Handle migration rollback
  - _Requirements: 6.2, 6.3, 6.4, 6.5_

## Status Summary

**Core Database: ✅ COMPLETE**
- SQLite setup and schema
- Photo and album CRUD operations
- Repository layer updated
- Commands working with SQLite
- Path normalization fixed

**What's Working:**
- Photos stored in SQLite with all metadata
- Albums stored in SQLite with associations
- Optimized queries with 30+ indexes
- Automatic schema initialization
- Clean paths (no `\\?\` prefix)

**What's Not Needed Yet:**
- Complex migration logic (we're in test phase)
- Connection pooling (not needed for current scale)
- Advanced query optimization (current performance is good)
- Schema versioning (no migrations yet)

**Next Steps:**
- Continue with face detection implementation
- Continue with object detection implementation
- Test with larger photo libraries
