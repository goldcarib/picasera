# CRITICAL FIX: Tags Tables Were Missing from Database Schema

## The Problem

The `tags` and `photo_tags` tables were **completely missing** from the database schema! That's why:
- Tags were being created in the `tags` table (it was being created on-the-fly by the code)
- But `photo_tags` associations were failing (foreign key constraints couldn't be satisfied)
- Tags couldn't be loaded back because the association table didn't exist

## Root Cause

The schema file (`src-tauri/src/schema.sql`) was missing the table definitions for:
1. `tags` - Stores tag names, categories, and usage counts
2. `photo_tags` - Junction table linking photos to tags (many-to-many)

## Fix Applied

### 1. Added Tables to Schema ✅

**File**: `src-tauri/src/schema.sql`

Added:
```sql
-- Manual photo tags
CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    category TEXT,
    usage_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);

-- Photo-tag associations (many-to-many)
CREATE TABLE IF NOT EXISTS photo_tags (
    photo_path TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (photo_path, tag_id),
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);
```

### 2. Added Indexes ✅

```sql
CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name);
CREATE INDEX IF NOT EXISTS idx_tags_category ON tags(category);
CREATE INDEX IF NOT EXISTS idx_tags_usage ON tags(usage_count DESC);
CREATE INDEX IF NOT EXISTS idx_photo_tags_photo ON photo_tags(photo_path);
CREATE INDEX IF NOT EXISTS idx_photo_tags_tag ON photo_tags(tag_id);
```

### 3. Added Migration for Existing Databases ✅

**File**: `src-tauri/src/database.rs`

Added Migration 4 that:
- Creates `tags` table if it doesn't exist
- Creates `photo_tags` table if it doesn't exist
- Creates all necessary indexes
- Updates schema version to 5

This migration will run automatically when the app starts.

## What This Fixes

✅ **Tags will now save to photo_tags table**  
✅ **Tags will persist across app restarts**  
✅ **Tags will load correctly when photos are loaded**  
✅ **Foreign key constraints will work properly**  

## Testing

After rebuilding:

### 1. Add a Tag
1. Click "Edit Tags" on a photo
2. Add a tag (e.g., "vacation")
3. Click Save

### 2. Check Database
```sql
-- Should have the tag:
SELECT * FROM tags WHERE name = 'vacation';

-- Should have the association (THIS WAS FAILING BEFORE):
SELECT * FROM photo_tags WHERE tag_id = (SELECT id FROM tags WHERE name = 'vacation');
```

### 3. Restart App
1. Close the app
2. Reopen it
3. Hover over the photo
4. **Expected**: Tag tooltip shows "vacation" ✅

### 4. Edit Tags Again
1. Click "Edit Tags" on the same photo
2. **Expected**: "vacation" appears in the tag list ✅

## Why This Happened

The tag feature was added later, and the schema file wasn't updated. The code was trying to insert into tables that didn't exist in the schema, causing silent failures.

## Rebuild Required

```bash
# Stop the app (Ctrl+C)
npm run tauri dev
```

The migration will run automatically on startup and create the missing tables.

## All Fixes Summary

This session fixed THREE critical issues:

1. ✅ **Ratings being wiped** - Added `rating` column to INSERT statements
2. ✅ **Tags tables missing** - Added `tags` and `photo_tags` to schema + migration
3. ⚠️ **Star UI bug** - Still needs investigation (separate issue)

After rebuilding, both ratings AND tags should persist correctly!
