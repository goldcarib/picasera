# Photo Rating Data Loss - Final Fix

## Problem Summary

Photos were disappearing (losing their ratings) after:
1. Rating a photo
2. Closing the app
3. Reopening the app

The photo would appear to "disappear" because its rating was reset to 0, causing it to be filtered out if any rating filters were active.

## Root Cause

The issue was in the database insertion logic. Even though the code attempted to preserve ratings by:
1. Loading existing ratings during scan
2. Filtering out existing photos in `save_index()`

The underlying `batch_insert_photos()` and `insert_photo()` methods used `INSERT OR REPLACE`, which is **destructive**:

```sql
-- INSERT OR REPLACE is equivalent to:
DELETE FROM photos WHERE path = ?;
INSERT INTO photos (...) VALUES (...);
```

This means if a photo somehow got re-inserted (due to a bug in the filtering logic or any other reason), the entire row would be **deleted and recreated**, losing the rating and tags.

## The Fix

Changed both `insert_photo()` and `batch_insert_photos()` to use `INSERT OR IGNORE` instead:

```rust
// BEFORE (DANGEROUS):
tx.execute(
    "INSERT OR REPLACE INTO photos (...) VALUES (...)",
    ...
)

// AFTER (SAFE):
tx.execute(
    "INSERT OR IGNORE INTO photos (...) VALUES (...)",
    ...
)
```

### What `INSERT OR IGNORE` Does

- If the photo **doesn't exist**: Inserts it normally ✅
- If the photo **already exists**: Does nothing, preserving the existing row with its rating and tags ✅

This is the correct behavior because:
1. New photos get added to the database
2. Existing photos are never touched, preserving user data
3. If you need to update a photo's metadata, use `update_photo()` explicitly

## Files Changed

1. **src-tauri/src/database.rs**
   - `insert_photo()`: Changed to `INSERT OR IGNORE`
   - `batch_insert_photos()`: Changed to `INSERT OR IGNORE`
   - Added comments explaining the behavior

## Testing

After rebuilding:

1. ✅ Rate a photo (1-5 stars)
2. ✅ Close the app
3. ✅ Reopen the app
4. ✅ Photo should still have the correct rating
5. ✅ Photo should not disappear from the gallery

## Why This Fix is Correct

The previous fix attempted to filter out existing photos in `save_index()`, but this was fragile because:
- It relied on the filtering logic being perfect
- Any bug in the filtering would cause data loss
- It was defensive programming at the wrong layer

The new fix is **defensive at the database layer**:
- Even if the filtering fails and we try to re-insert an existing photo
- The database will simply ignore the insert
- User data (ratings, tags) is never lost

This is the principle of **defense in depth** - protect user data at multiple layers, with the database being the final safeguard.

## Related Issues

This fix also prevents:
- Tag data loss (tags are stored separately but referenced by photo path)
- Any other user-generated metadata from being accidentally wiped
- Race conditions where multiple scans might try to insert the same photo

## Rebuild Instructions

```bash
# Rebuild the Rust backend
cd src-tauri
cargo build --release

# Or rebuild the entire app
npm run tauri build
```

After rebuilding, the issue should be completely resolved.
