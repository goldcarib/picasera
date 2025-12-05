# Manual Rating Column Migration

## Issue
The database migration didn't run automatically, so the rating column doesn't exist in your database.

## Solution
I've added a manual migration command that you can run from the browser console.

### Steps to Fix:

1. **Open the app** (it should be running now)

2. **Open the browser DevTools**:
   - Press `F12` or `Ctrl+Shift+I` (Windows/Linux)
   - Or `Cmd+Option+I` (Mac)

3. **Go to the Console tab**

4. **Run this command**:
   ```javascript
   await window.__TAURI__.core.invoke('add_rating_column_manually')
   ```

5. **You should see**: `"Rating column added successfully (or already exists)"`

6. **Refresh the page** or restart the app

7. **Test the rating**: Hover over a photo and click the stars to rate it

## What This Does
The command will:
- Add the `rating INTEGER DEFAULT 0` column to the photos table
- Create an index on the rating column for fast filtering
- Verify the column was added successfully

## Alternative: Check Database Manually

The database is located at:
```
%LOCALAPPDATA%\picasera\picasera.db
```

You can open it with a SQLite browser (like DB Browser for SQLite) and run:
```sql
ALTER TABLE photos ADD COLUMN rating INTEGER DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_photos_rating ON photos(rating);
```

## Why This Happened
The migration system checks the schema version and only runs migrations if the version is lower than expected. Your database was already at version 3 or 4, so it thought the migration had already run, but the rating column wasn't actually added.

The fix ensures the column is added regardless of the version number.

## For Developers

The command is now also available through the TypeScript `useTauri` hook:

```typescript
import { useTauri } from './hooks/useTauri';

const { addRatingColumnManually } = useTauri();

try {
  const result = await addRatingColumnManually();
  console.log(result); // "Rating column added successfully (or already exists)"
} catch (error) {
  console.error('Migration failed:', error);
}
```
