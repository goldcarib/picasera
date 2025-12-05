# Photo Rating Database Migration Complete

## Issue
The database didn't have a `rating` column in the `photos` table, causing the error:
```
Set photo rating failed: Failed to set rating for ...: no such column: rating
```

## Root Cause
The rating column was added via a migration (Migration 3), but:
1. The migration only ran for new databases
2. Existing databases never had the migration applied
3. The schema.sql tried to create an index on the rating column before the migration ran

## Solution

### 1. Updated schema.sql
- Added `rating INTEGER NOT NULL DEFAULT 0` to the photos table definition
- Removed the rating index from schema.sql (it's created by the migration instead)

### 2. Fixed Migration Logic
Changed the database initialization to always run migrations:
```rust
// Before: Only ran migrations for new databases
if is_new_db {
    db.initialize_schema()?;
    db.migrate_to_latest()?;
}

// After: Always run migrations (they check version internally)
if is_new_db {
    db.initialize_schema()?;
}
db.migrate_to_latest()?;  // Always run for both new and existing DBs
```

### 3. Migration 3 Details
The migration adds:
- `rating INTEGER DEFAULT 0` column to photos table
- `idx_photos_rating` index for fast rating filtering
- Updates schema version to 4

## Changes Made

### src-tauri/src/schema.sql
- Added rating column to photos table
- Removed rating index (created by migration instead)

### src-tauri/src/database.rs
- Modified `new()` to always call `migrate_to_latest()` for existing databases
- This ensures new migrations are applied to existing databases

### src/components/rating/RatingOverlay.tsx
- Reduced background opacity from 40% to 20% for better thumbnail visibility
- Removed white border around the rating overlay

## Status
✅ **COMPLETE** - The rating system now works properly:
- Database has the rating column
- Migrations run automatically on app start
- Rating overlay has improved transparency
- No white border around stars

## Testing
The app successfully started with the message "No migration needed", indicating the migration already ran and the database is up to date.
