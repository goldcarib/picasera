# Photo Disappeared After Rating - Diagnosis

## Symptom
A photo disappeared from the gallery after rating it.

## Possible Causes

### 1. Rating Filter Accidentally Active
**Check**: Is there a rating filter active that's hiding the photo?
- Look at the filter bar - is a rating filter selected?
- The photo might still be there, just filtered out

**Test**: Clear all filters and see if the photo reappears

### 2. Database Corruption
**Possible**: The INSERT statement might have failed and deleted the photo record

**Why this could happen**:
- The `INSERT OR REPLACE` statement we fixed might have issues
- If the INSERT fails, the photo could be removed from the database
- Foreign key constraints might be causing issues

**Check the database**:
```sql
-- Count total photos
SELECT COUNT(*) FROM photos;

-- Check if the specific photo exists
SELECT * FROM photos WHERE path LIKE '%filename%';

-- Check for any NULL or invalid data
SELECT * FROM photos WHERE path IS NULL OR width IS NULL OR height IS NULL;
```

### 3. Frontend State Issue
**Possible**: The photo is in the database but not in the React state

**Test**:
1. Refresh the page (F5)
2. If the photo reappears, it's a state management issue
3. If it doesn't, it's a database issue

### 4. File System Issue
**Possible**: The actual image file was deleted

**Check**:
- Navigate to the photo's location on disk
- Verify the file still exists

## Immediate Actions

### 1. Check Browser Console
Look for errors when you rated the photo:
- Red error messages
- Failed database operations
- State update errors

### 2. Check Rust Console
Look in the terminal where you ran `npm run tauri dev`:
- Database errors
- INSERT failures
- Foreign key constraint violations

### 3. Query the Database
Open the database and check:

**Windows**: `%LOCALAPPDATA%\picasera\picasera.db`

```sql
-- Get total photo count
SELECT COUNT(*) FROM photos;

-- Check for the missing photo (replace with actual filename)
SELECT * FROM photos WHERE path LIKE '%your-photo-name%';

-- Check for photos with ratings
SELECT path, rating FROM photos WHERE rating > 0;

-- Check for any database corruption
PRAGMA integrity_check;
```

### 4. Check Filters
In the app:
1. Look at the filter bar
2. Clear ALL filters (year, month, rating, color, etc.)
3. See if the photo reappears

## Root Cause Analysis

### If Photo is in Database but Not Showing:
- **Frontend filtering issue** - A filter is hiding it
- **State management bug** - React state is out of sync
- **Solution**: Refresh the page or clear filters

### If Photo is NOT in Database:
- **Database operation failed** - The INSERT OR REPLACE deleted it
- **Foreign key constraint** - Related data caused deletion
- **Solution**: Need to fix the database operation

## The INSERT OR REPLACE Issue

The recent fix added `rating` to the INSERT statement:

```rust
"INSERT OR REPLACE INTO photos (..., rating, created_at, updated_at)
 VALUES (..., ?13, ?14, ?15)"
```

**Potential Problem**:
- `INSERT OR REPLACE` deletes the old row and inserts a new one
- If the INSERT fails partway through, the photo is gone
- This could happen if there's a constraint violation

**Better Approach**:
Use `INSERT ... ON CONFLICT DO UPDATE` instead:

```rust
"INSERT INTO photos (...) VALUES (...)
 ON CONFLICT(path) DO UPDATE SET
   rating = excluded.rating,
   updated_at = excluded.updated_at"
```

This updates only the changed fields without deleting the row.

## Recommended Fix

If photos are disappearing, we should:

1. **Change INSERT OR REPLACE to INSERT ... ON CONFLICT DO UPDATE**
2. **Add transaction rollback on error**
3. **Add better error logging**

## What to Report

Please provide:

1. **Browser console output** when you rated the photo
2. **Rust console output** (terminal) when you rated the photo
3. **Database query results**:
   ```sql
   SELECT COUNT(*) FROM photos;
   SELECT * FROM photos WHERE rating > 0;
   ```
4. **Can you find the photo file on disk?**
5. **Does refreshing the page bring it back?**
6. **Are any filters active?**

This will help determine if it's a:
- Filtering issue (easy fix)
- State management issue (medium fix)
- Database corruption issue (needs urgent fix)
