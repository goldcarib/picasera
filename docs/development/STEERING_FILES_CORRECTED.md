# Steering Files Corrected: Database Specification

## Changes Made

### 1. Updated `.kiro/steering/tasks.md`

**Section 2.4 - Index Persistence**
- ❌ **Old**: "Implement `save_index()` to write JSON to app data directory"
- ✅ **New**: "Implement database schema with SQLite connection"
- Added note: "Uses SQLite (picasera.db), not JSON, for better performance with large libraries"

**Section 2.5 - Index Management Commands**
- ❌ **Old**: "Implement `load_index` Tauri command"
- ✅ **New**: "Implement `load_photos` Tauri command (from SQLite)"
- Added note: "All photo data stored in SQLite database, not JSON files"

### 2. Updated `.kiro/steering/tech.md`

**Backend Dependencies**
- ❌ **Old**: "`serde` / `serde_json` - Mandatory for data serialization to flat JSON"
- ✅ **New**: "`rusqlite` - SQLite database for photo index and metadata storage"
- Clarified that `serde_json` is still used for settings and cache metadata, but not the main photo index

## Why This Matters

### Confusion Prevention
The old documentation suggested JSON was used for the photo index, which could lead to:
- Incorrect assumptions about performance characteristics
- Wrong optimization strategies
- Confusion when debugging database-related issues

### Actual Implementation
The codebase correctly uses:
- **SQLite** (`picasera.db`) for photo index, albums, and metadata
- **JSON** only for:
  - App settings (`settings.json`)
  - Thumbnail cache metadata (`metadata.json`) ← This is the performance bottleneck!

## Related Performance Issue

While the photo index correctly uses SQLite, the **thumbnail cache metadata still uses JSON**, which is causing the performance bottleneck identified in `THUMBNAIL_PERFORMANCE_ANALYSIS.md`.

### Current Architecture
```
Photo Data:
  ✅ SQLite (picasera.db) - Fast, indexed, efficient
  
Thumbnail Cache:
  ❌ JSON (metadata.json) - Slow, full file read/write on every thumbnail
  
Settings:
  ✅ JSON (settings.json) - Appropriate for small, infrequent updates
```

### Recommendation
Migrate thumbnail cache metadata to SQLite for consistency and performance:
```sql
-- Add to existing picasera.db
CREATE TABLE thumbnail_cache (
    cache_key TEXT PRIMARY KEY,
    source_path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    last_accessed INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);
```

## Verification

### Files Checked
- ✅ `src-tauri/src/database.rs` - Uses `rusqlite::Connection`
- ✅ `src-tauri/src/cache/thumbnail_cache.rs` - Uses JSON for cache metadata
- ✅ `.kiro/steering/tasks.md` - Now correctly documents SQLite usage
- ✅ `.kiro/steering/tech.md` - Now correctly lists `rusqlite` as key dependency

### Database Location
- **Path**: `%LOCALAPPDATA%\picasero\picasera.db` (Windows)
- **Format**: SQLite 3
- **Mode**: WAL (Write-Ahead Logging) for better concurrency
- **Tables**: photos, albums, faces, objects, schema_version, etc.

## Next Steps

1. ✅ Steering files corrected
2. 📋 Performance analysis documented
3. 🔧 Implement batch metadata updates (quick win)
4. 🔧 Migrate thumbnail cache to SQLite (long-term solution)

## Summary

The steering files have been updated to accurately reflect that Picasero uses **SQLite for the photo index**, not JSON. This prevents confusion and ensures documentation matches the actual implementation. The thumbnail cache metadata (separate from the photo index) still uses JSON and is the primary performance bottleneck for thumbnail generation.
