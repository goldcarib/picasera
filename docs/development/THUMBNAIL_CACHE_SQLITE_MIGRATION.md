# Thumbnail Cache SQLite Migration - Implementation Plan

## Changes Being Made

### 1. Schema Update ✅
Added `thumbnail_cache` table to `schema.sql`:
```sql
CREATE TABLE IF NOT EXISTS thumbnail_cache (
    cache_key TEXT PRIMARY KEY,
    source_path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    last_accessed INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);
```

### 2. Remove Slow Operations
- ❌ Remove embedded thumbnail extraction (too slow)
- ❌ Remove JSON metadata file operations
- ❌ Remove cache repair on startup
- ❌ Remove legacy JSON fallback calls

### 3. Simplify Thumbnail Generation
- Generate thumbnails directly from images (no embedded extraction)
- Use SQLite for all metadata operations
- Batch inserts for performance
- Fast indexed queries for cache lookups

### 4. Startup Optimization
- Remove `check_cache_size()` from startup (runs on-demand instead)
- Remove cache repair
- Database initialization only

## Expected Performance Improvements

### Before (JSON + Embedded Extraction)
- 5 minutes to load with no thumbnails
- Many thumbnail failures
- Slow embedded extraction attempts
- JSON file I/O bottleneck

### After (SQLite + Direct Generation)
- < 30 seconds to load with no thumbnails
- Reliable thumbnail generation
- No embedded extraction delays
- Fast SQLite queries

## Implementation Steps

1. ✅ Update schema.sql with thumbnail_cache table
2. 🔧 Rewrite thumbnail_cache.rs to use SQLite
3. 🔧 Remove embedded thumbnail extraction
4. 🔧 Remove JSON metadata operations
5. 🔧 Remove cache repair from startup
6. 🔧 Remove legacy JSON calls from repository.rs
7. 🔧 Test with large library

## Files to Modify

1. `src-tauri/src/schema.sql` - ✅ Add thumbnail_cache table
2. `src-tauri/src/cache/thumbnail_cache.rs` - 🔧 Complete rewrite
3. `src-tauri/src/lib.rs` - 🔧 Remove cache repair from startup
4. `src-tauri/src/repository.rs` - 🔧 Remove legacy JSON calls
5. `src-tauri/src/commands/thumbnail_commands.rs` - 🔧 Remove repair command

## Breaking Changes

- Old JSON metadata files will be ignored (migration not needed - cache can be regenerated)
- Cache repair command removed (no longer needed with SQLite)
- Embedded thumbnail extraction removed (too slow, not worth it)

## Migration Strategy

**No migration needed!** Thumbnails can be regenerated on-demand. Old JSON metadata will be ignored.
