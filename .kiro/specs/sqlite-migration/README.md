# SQLite Migration Spec

## Overview

This spec defines the migration of Picasero's data storage from JSON files to SQLite database to support large photo libraries (100,000+ photos) with improved performance, query capabilities, and data integrity.

## Why SQLite?

At 100,000 photos with face detection, object detection, and activity tagging:

**Projected Data Volume:**
- Photos: ~5 MB
- Face Detections: ~4 MB  
- Object Detections: ~7.5 MB
- Activity Tags: ~0.5 MB
- **Total: ~17 MB** (and growing)

**JSON Limitations:**
- Must load entire file into memory
- No incremental updates (rewrite entire file)
- No indexing (linear search)
- Slow filtering and queries
- Concurrent access issues

**SQLite Benefits:**
- Incremental updates (single record changes)
- Indexed queries (50x faster filtering)
- Efficient joins across tables
- Concurrent access with proper locking
- Memory efficient (load only what's needed)
- Fast startup (no JSON parsing)

## What Stays in JSON

Small, infrequent data that doesn't need querying:
- `settings.json` - User preferences (~1-5 KB)
- `filter_presets.json` - Saved filter combinations (~5-20 KB)
- `activity_rejections.json` - Rejected suggestions (~10-50 KB)

## What Moves to SQLite

Large, frequently queried data:
- Photo index (100,000+ records)
- Albums (thousands of records)
- Face detections (200,000+ records)
- Object detections (500,000+ records)
- Activity tags (100,000+ records)
- People/persons (hundreds to thousands)

## Database Schema

### Core Tables
- `photos` - Main photo index with metadata
- `exif_data` - EXIF metadata (one-to-one with photos)
- `photo_colors` - Dominant colors (one-to-many)
- `albums` - Album definitions
- `album_photos` - Album-photo associations (many-to-many)
- `people` - Person records for face tagging
- `face_detections` - Face detection results
- `object_detections` - Object detection results
- `activity_tags` - Activity tags for photos
- `schema_version` - Migration version tracking

### Performance Indexes
- Date indexes (year, month)
- Location indexes (country)
- Object class indexes
- Person indexes
- Foreign key indexes

## Migration Strategy

### Automatic Migration
1. On first run with SQLite, check if JSON files exist
2. If JSON exists and SQLite is empty, trigger migration
3. Create backup of JSON files
4. Load JSON data
5. Insert into SQLite with progress tracking
6. Verify record counts match
7. Keep JSON as backup (user can delete manually)

### Schema Versioning
- Track schema version in database
- Apply pending migrations on startup
- Support rollback on migration failure
- Maintain backward compatibility

## Performance Targets

| Operation | JSON (10k photos) | SQLite (100k photos) |
|-----------|-------------------|----------------------|
| Load index | ~500ms | <100ms |
| Filter by date | ~200ms | <50ms |
| Filter by object | ~300ms | <50ms |
| Add photo | ~500ms (rewrite) | <10ms |
| Search | ~400ms | <100ms |
| Startup | ~500ms | <100ms |

## Implementation Status

- [ ] Requirements: Complete
- [ ] Design: Complete
- [ ] Tasks: Complete (27 tasks, 13 optional test tasks)
- [ ] Implementation: Not started

## Getting Started

**Important:** This migration should be implemented **before** face detection and object detection to avoid having to migrate those features later.

To begin implementing:
1. Open `.kiro/specs/sqlite-migration/tasks.md`
2. Click "Start task" next to Task 1: Add SQLite dependencies
3. Follow the implementation plan sequentially

## Impact on Other Specs

### Face Detection
- Update to use SQLite for face storage
- Face detections table already defined in schema
- People table for person tagging

### Object Detection
- Update to use SQLite for object storage
- Object detections table already defined in schema
- Activity tags table for activity tagging

### Existing Features
- Photo index: Migrate from JSON to SQLite
- Albums: Migrate from JSON to SQLite
- Filters: Update to query SQLite
- Search: Update to query SQLite

## Migration Checklist

- [ ] Backup JSON files before migration
- [ ] Verify all data migrated correctly
- [ ] Test performance with large library
- [ ] Update all Tauri commands
- [ ] Update frontend to handle SQLite responses
- [ ] Test concurrent access
- [ ] Document new database schema
- [ ] Keep JSON files as backup until confirmed working

## Rollback Plan

If migration fails or issues arise:
1. JSON backup files are preserved
2. Delete `picasera.db`
3. Restart application (will use JSON)
4. Report issue for investigation

## Future Enhancements

- Full-text search (FTS5 extension)
- Database encryption (SQLCipher)
- Cloud sync with conflict resolution
- Scheduled database compaction (VACUUM)
- Query result caching
- Export to CSV/JSON/SQL dump

## Notes

- SQLite is embedded (no server needed)
- Single file database (`picasera.db`)
- ACID compliant (atomic, consistent, isolated, durable)
- Supports up to 281 terabytes
- Proven reliability (used by browsers, mobile apps, etc.)
- Cross-platform (Windows, macOS, Linux)
