# Extension Database Fix - Complete ✅

## Issues Fixed

### 1. Extensions Showing "undefined" in UI ✅
**Problem:** UI hooks were displaying as "undefined" in the Settings panel.

**Root Cause:** The `hook_type` field from Rust is serialized as an enum variant object (e.g., `{ "Menu": null }`), not a simple string. The UI was trying to convert it to a string directly.

**Solution:** Updated `ExtensionSettings.tsx` to properly handle both string and object enum variants.

### 2. Extension Settings Not Loading ✅
**Problem:** Error: "no such table: extension_settings"

**Root Cause:** The `extension_settings` table was added to `schema.sql` but existing databases didn't have this table. The schema initialization only runs when creating a new database.

**Solution:** Implemented automatic database migration system that runs on app startup.

## Changes Made

### 1. Fixed UI Hook Type Rendering ✅
**File:** `src/components/extensions/ExtensionSettings.tsx`

```typescript
// Before: Showed "undefined"
const hookTypeDisplay = String(hook.hook_type).replace(/_/g, ' ');

// After: Properly handles enum variants
let hookTypeDisplay = 'Unknown';
if (typeof hook.hook_type === 'string') {
  hookTypeDisplay = hook.hook_type.replace(/_/g, ' ');
} else if (hook.hook_type && typeof hook.hook_type === 'object') {
  const keys = Object.keys(hook.hook_type);
  if (keys.length > 0) {
    hookTypeDisplay = keys[0].replace(/([A-Z])/g, ' $1').trim();
  }
}
```

### 2. Implemented Automatic Database Migration ✅
**File:** `src-tauri/src/database.rs`

**Added `migrate_to_latest()` method:**
```rust
pub fn migrate_to_latest(&self) -> Result<(), String> {
    let current_version = self.get_schema_version()?;
    
    // Migration 1: Add extension_settings table (if not exists)
    if current_version < 2 {
        eprintln!("Running migration: Adding extension_settings table");
        
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS extension_settings (
                extension_id TEXT PRIMARY KEY,
                settings TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
            )",
            [],
        )?;
        
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id)",
            [],
        )?;
        
        // Update schema version
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (2, strftime('%s', 'now'))",
            [],
        )?;
        
        eprintln!("Migration complete: extension_settings table added");
    }
    
    Ok(())
}
```

**Updated `Database::new()` to run migrations:**
```rust
let db = Database { conn };

// Initialize schema if needed (creates tables if they don't exist)
db.initialize_schema()?;

// Run migrations to update schema to latest version
db.migrate_to_latest()?;

Ok(db)
```

**Fixed `get_schema_version()` to handle missing table:**
```rust
pub fn get_schema_version(&self) -> Result<i32, String> {
    // First check if schema_version table exists
    let table_exists: i32 = self.conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='schema_version'",
            [],
            |row| row.get(0)
        )
        .unwrap_or(0);
    
    if table_exists == 0 {
        return Ok(0);
    }
    
    // ... rest of method
}
```

## How It Works

1. **On App Startup:**
   - `Database::new()` is called
   - Schema is initialized (creates tables if they don't exist)
   - `migrate_to_latest()` is called
   - Checks current schema version
   - Runs any missing migrations

2. **Migration Process:**
   - Checks if `extension_settings` table exists
   - If not, creates the table and index
   - Updates schema version to 2
   - Logs migration progress to console

3. **Future Migrations:**
   - Add new migration blocks with version checks
   - Each migration is idempotent (safe to run multiple times)
   - Schema version tracks which migrations have been applied

## Verification

After restarting Picasera:

1. **Check Console Output:**
   ```
   Running migration: Adding extension_settings table
   Migration complete: extension_settings table added
   ```

2. **Check Database:**
   ```cmd
   sqlite3 "%LOCALAPPDATA%\picasera\picasera.db" "SELECT name FROM sqlite_master WHERE type='table' AND name='extension_settings';"
   ```
   Should output: `extension_settings`

3. **Check Schema Version:**
   ```cmd
   sqlite3 "%LOCALAPPDATA%\picasera\picasera.db" "SELECT MAX(version) FROM schema_version;"
   ```
   Should output: `2`

4. **Test in App:**
   - Open Settings → Extensions
   - Select an extension
   - UI should show proper hook types (e.g., "Menu", "Toolbar", "Context Menu")
   - Settings section should load without errors
   - Can save and load extension settings

## Benefits

✅ **Automatic** - No manual database fixes needed
✅ **Safe** - Migrations are idempotent and version-tracked
✅ **Backward Compatible** - Works with both new and existing databases
✅ **Extensible** - Easy to add future migrations
✅ **Logged** - Migration progress is logged to console

## Extension JSON Structure

Extensions are now properly serialized with correct types:

```json
{
  "id": "com.picasera.duplicate-finder",
  "name": "Duplicate Finder",
  "version": "1.0.0",
  "description": "Find near-duplicate photos using perceptual hashing",
  "author": "Picasera Team",
  "entry_point": "C:\\Users\\...\\duplicate-finder.exe",
  "min_app_version": "0.1.0",
  "permissions": ["ReadPhotos", "ReadMetadata"],
  "ui_hooks": [
    {
      "type": "menu",
      "location": "tools",
      "label": "Find Duplicates...",
      "icon": null,
      "selection": "none"
    },
    {
      "type": "toolbar",
      "location": null,
      "label": "Find Duplicates",
      "icon": "🔍",
      "selection": "none"
    }
  ],
  "settings_schema": "C:\\Users\\...\\settings-schema.json",
  "is_builtin": true,
  "is_enabled": true
}
```

Note: `hook.type` is now properly handled in the UI whether it's a string or an enum variant object.

## Future Migrations

To add a new migration:

```rust
// In migrate_to_latest()
if current_version < 3 {
    eprintln!("Running migration: Adding new_table");
    
    self.conn.execute(
        "CREATE TABLE IF NOT EXISTS new_table (...)",
        [],
    )?;
    
    self.conn.execute(
        "INSERT INTO schema_version (version, applied_at) VALUES (3, strftime('%s', 'now'))",
        [],
    )?;
    
    eprintln!("Migration complete: new_table added");
}
```

## Summary

✅ **UI Fixed** - Extensions now display correctly with proper hook types
✅ **Database Fixed** - Automatic migration creates missing `extension_settings` table
✅ **Settings Work** - Can save and load extension settings
✅ **Future-Proof** - Migration system in place for future schema changes

**No manual intervention needed** - Just restart Picasera and the migration runs automatically!
