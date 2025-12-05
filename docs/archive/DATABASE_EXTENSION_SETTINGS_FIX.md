# Extension Settings Database Fix

## Problem

Extensions are showing as "undefined" in the UI and settings cannot be loaded due to:
1. Missing `extension_settings` table in the database
2. UI hook type rendering issue showing "undefined"

## Root Cause

The `extension_settings` table was added to `schema.sql` but existing databases don't have this table. The database schema initialization only runs when creating a new database, not when updating existing ones.

## Solutions Implemented

### 1. Fixed UI Hook Type Rendering ✅

**File:** `src/components/extensions/ExtensionSettings.tsx`

The UI was trying to display `hook.hook_type` which is an enum variant from Rust (e.g., `{ Menu: null }`), not a simple string. Fixed by properly handling both string and object enum variants.

**Before:**
```typescript
const hookTypeDisplay = typeof hook.hook_type === 'string' 
  ? hook.hook_type.replace(/_/g, ' ')
  : String(hook.hook_type).replace(/_/g, ' ');
```

**After:**
```typescript
let hookTypeDisplay = 'Unknown';
if (typeof hook.hook_type === 'string') {
  hookTypeDisplay = hook.hook_type.replace(/_/g, ' ');
} else if (hook.hook_type && typeof hook.hook_type === 'object') {
  // Handle enum variants like { Menu: null } or { Toolbar: null }
  const keys = Object.keys(hook.hook_type);
  if (keys.length > 0) {
    hookTypeDisplay = keys[0].replace(/([A-Z])/g, ' $1').trim();
  }
}
```

### 2. Database Schema Issue

The `extension_settings` table exists in `schema.sql` but wasn't created in existing databases.

**Table Definition (already in schema.sql):**
```sql
CREATE TABLE IF NOT EXISTS extension_settings (
    extension_id TEXT PRIMARY KEY,
    settings TEXT NOT NULL,
    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id);
```

**Database Methods (already implemented):**
- `save_extension_settings()` - Saves extension settings as JSON
- `load_extension_settings()` - Loads extension settings from database

## How to Fix Existing Databases

### Option A: Delete and Recreate Database (Recommended for Development)

**Windows:**
```cmd
# Close Picasera first
del "%LOCALAPPDATA%\picasera\picasera.db"
del "%LOCALAPPDATA%\picasera\picasera.db-shm"
del "%LOCALAPPDATA%\picasera\picasera.db-wal"

# Restart Picasera - it will create a new database with the correct schema
```

**macOS:**
```bash
rm ~/Library/Application\ Support/picasera/picasera.db*
```

**Linux:**
```bash
rm ~/.local/share/picasera/picasera.db*
```

### Option B: Manual SQL Migration (Preserve Data)

If you want to keep your existing photos and albums:

1. **Open the database:**
   ```cmd
   sqlite3 "%LOCALAPPDATA%\picasera\picasera.db"
   ```

2. **Run the migration:**
   ```sql
   CREATE TABLE IF NOT EXISTS extension_settings (
       extension_id TEXT PRIMARY KEY,
       settings TEXT NOT NULL,
       updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
   );
   
   CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id);
   
   .quit
   ```

3. **Restart Picasera**

### Option C: Automatic Migration (Future Enhancement)

We could add a migration system that runs on app startup:

```rust
// In database.rs
pub fn migrate_to_latest(&self) -> Result<(), String> {
    let current_version = self.get_schema_version()?;
    
    if current_version < 2 {
        // Add extension_settings table
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS extension_settings (
                extension_id TEXT PRIMARY KEY,
                settings TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
            )",
            [],
        ).map_err(|e| format!("Failed to create extension_settings table: {}", e))?;
        
        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id)",
            [],
        ).map_err(|e| format!("Failed to create index: {}", e))?;
        
        // Update schema version
        self.conn.execute(
            "INSERT INTO schema_version (version, applied_at) VALUES (2, strftime('%s', 'now'))",
            [],
        ).map_err(|e| format!("Failed to update schema version: {}", e))?;
    }
    
    Ok(())
}
```

Then call this in `Database::new()`:
```rust
pub fn new() -> Result<Self, String> {
    // ... existing code ...
    
    let db = Database { conn };
    
    // Initialize schema if needed
    db.initialize_schema()?;
    
    // Run migrations
    db.migrate_to_latest()?;
    
    Ok(db)
}
```

## Verification

After applying the fix:

1. **Check table exists:**
   ```cmd
   sqlite3 "%LOCALAPPDATA%\picasera\picasera.db" "SELECT name FROM sqlite_master WHERE type='table' AND name='extension_settings';"
   ```
   
   Should output: `extension_settings`

2. **Check in app:**
   - Open Picasera
   - Go to Settings → Extensions
   - Select an extension
   - Settings section should load without errors
   - Console should not show "no such table" errors

3. **Test saving settings:**
   - Modify extension settings JSON
   - Click "Save Settings"
   - Should save successfully
   - Reload app and verify settings persist

## Why This Happened

1. **Schema Evolution:** The `extension_settings` table was added after initial development
2. **No Migration System:** The app doesn't have automatic schema migrations
3. **Development Databases:** Existing development databases don't have the new table

## Prevention

For future schema changes:

1. **Add Migration System:** Implement automatic migrations that run on app startup
2. **Version Tracking:** Use `schema_version` table to track applied migrations
3. **Testing:** Test with both new and existing databases
4. **Documentation:** Document schema changes and migration steps

## Current Status

✅ **UI Fixed** - Hook types now display correctly (no more "undefined")
⚠️ **Database** - Requires manual fix or database recreation
🔄 **Future** - Should implement automatic migration system

## Quick Fix for Users

**Simplest solution for development:**
1. Close Picasera
2. Delete `%LOCALAPPDATA%\picasera\picasera.db`
3. Restart Picasera
4. Re-scan your photo directory

This creates a fresh database with the correct schema including the `extension_settings` table.
