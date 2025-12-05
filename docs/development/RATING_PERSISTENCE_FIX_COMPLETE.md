# Rating Persistence Fix Complete

## Problem
Ratings were being saved to the database but not persisting across app restarts:
- ✅ Ratings saved to database correctly
- ✅ In-memory updates worked during session
- ❌ Ratings disappeared when app restarted
- ❌ Filter showed correct counts from database but photos didn't have ratings

## Root Cause
The `scan_directory_command` function scanned the filesystem and created fresh Photo objects from file metadata, but **never loaded existing ratings from the database**. 

When the app started:
1. Scan filesystem → Create Photo objects with `rating: 0`
2. Save to database → Overwrites existing ratings with 0!
3. Display photos → All show as unrated

## Solution
Modified `scan_directory_command` to load existing ratings from the database after scanning:

```rust
// After scanning all photos
for photo in &mut all_photos {
    if let Ok(Some(existing_photo)) = db.get_photo(&photo.path) {
        // Preserve the rating from the database
        photo.rating = existing_photo.rating;
    }
}
```

## Additional Fixes
1. **Rating Filter Stats Refresh**: Filter dropdown now refreshes statistics when opened
2. **Console Logging**: Added logging to help debug rating updates

## Files Modified
1. **src-tauri/src/commands/photo_commands.rs**
   - Added rating loading from database after filesystem scan
   - Preserves existing ratings instead of overwriting with 0

2. **src/components/rating/RatingFilter.tsx**
   - Refresh statistics when dropdown opens

3. **src/components/gallery/PhotoThumbnail.tsx**
   - Added console logging for rating updates

4. **src/stores/appStore.ts**
   - Added console logging for store updates

## Testing
After restarting the app:
1. All previously rated photos should show their ratings in the overlay
2. Filter counts should match the number of photos displayed
3. Filtering by rating should show all matching photos

## Next Steps
You can remove the console.log statements once you've verified everything works correctly.
