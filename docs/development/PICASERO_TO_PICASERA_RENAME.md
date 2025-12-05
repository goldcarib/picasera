# Picasero → Picasera Rename - Data Directory Fix

## Issue

The app was renamed from "Picasero" to "Picasera" but the data storage directories were not updated. This means:
- Thumbnails are stored in `~/.cache/picasero/thumbnails/` instead of `~/.cache/picasera/thumbnails/`
- App data is stored in `%APPDATA%/picasero/` instead of `%APPDATA%/picasera/`
- Models are stored in `picasero/models/` instead of `picasera/models/`

## Files That Need Fixing

### ✅ Already Fixed
1. **src-tauri/src/database.rs** - Uses "picasera" correctly (line 58)
2. **src-tauri/src/cache/thumbnail_cache.rs** - Fixed to use "picasera"
3. **src-tauri/src/backup_manager.rs** - Fixed to use "picasera"

### ⏳ Need Fixing

#### 1. src-tauri/src/commands/face_commands.rs
**Line 142:**
```rust
// BEFORE
let picasero_dir = app_data_dir.join("picasero");

// AFTER
let picasera_dir = app_data_dir.join("picasera");
```

#### 2. src-tauri/src/location_extractor.rs
**Line 176:**
```rust
// BEFORE
let cache_dir = app_data_dir.join("picasero");

// AFTER
let cache_dir = app_data_dir.join("picasera");
```

#### 3. src-tauri/src/migration.rs
**Lines 80, 124, 144:**
```rust
// BEFORE
let picasero_dir = app_data_dir.join("picasero");
let index_path = app_data_dir.join("picasero").join("photo_index.json");
let albums_path = app_data_dir.join("picasero").join("albums.json");

// AFTER
let picasera_dir = app_data_dir.join("picasera");
let index_path = app_data_dir.join("picasera").join("photo_index.json");
let albums_path = app_data_dir.join("picasera").join("albums.json");
```

#### 4. src-tauri/src/object_database.rs
**Line 42:**
```rust
// BEFORE
let db_dir = app_dir.join("picasero");

// AFTER
let db_dir = app_dir.join("picasera");
```

#### 5. src-tauri/src/object_detector.rs
**Line 79:**
```rust
// BEFORE
let model_dir = app_dir.join("picasero").join("models");

// AFTER
let model_dir = app_dir.join("picasera").join("models");
```

#### 6. src-tauri/src/model_downloader.rs
**Line 19:**
```rust
// BEFORE
let model_dir = app_dir.join("picasero").join("models");

// AFTER
let model_dir = app_dir.join("picasera").join("models");
```

#### 7. src-tauri/src/face_detector.rs
**Line 65:**
```rust
// BEFORE
let model_dir = app_dir.join("picasero").join("models");

// AFTER
let model_dir = app_dir.join("picasera").join("models");
```

## Migration Strategy

### Option 1: Automatic Migration (Recommended)
Add migration code to automatically move data from old to new location on first run:

```rust
fn migrate_app_data_directory() -> Result<(), String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let old_dir = app_data_dir.join("picasero");
    let new_dir = app_data_dir.join("picasera");
    
    // If old directory exists and new doesn't, move it
    if old_dir.exists() && !new_dir.exists() {
        std::fs::rename(&old_dir, &new_dir)
            .map_err(|e| format!("Failed to migrate app data: {}", e))?;
        println!("Migrated app data from picasero to picasera");
    }
    
    Ok(())
}
```

### Option 2: Manual Migration
Users manually move their data:
- Windows: Move `%APPDATA%\Local\picasero` to `%APPDATA%\Local\picasera`
- macOS: Move `~/Library/Application Support/picasero` to `~/Library/Application Support/picasera`
- Linux: Move `~/.local/share/picasero` to `~/.local/share/picasera`
- Cache: Move `~/.cache/picasero` to `~/.cache/picasera`

## Impact

### Data Locations Affected
1. **Thumbnails**: `~/.cache/picasero/thumbnails/` → `~/.cache/picasera/thumbnails/`
2. **Database**: `%APPDATA%/picasero/picasera.db` → `%APPDATA%/picasera/picasera.db`
3. **Settings**: `%APPDATA%/picasero/settings.json` → `%APPDATA%/picasera/settings.json`
4. **Albums**: `%APPDATA%/picasero/albums.json` → `%APPDATA%/picasera/albums.json`
5. **Models**: `%APPDATA%/picasero/models/` → `%APPDATA%/picasera/models/`
6. **Backup Config**: `%APPDATA%/picasero/backup_config.json` → `%APPDATA%/picasera/backup_config.json`

### User Experience
- **Without migration**: Users will lose their thumbnails, settings, and index on first run after update
- **With migration**: Seamless transition, no data loss

## Recommendation

Implement automatic migration in the app startup sequence (in `lib.rs` setup function) before any other operations.

## Files Modified So Far

1. ✅ `src-tauri/src/cache/thumbnail_cache.rs` - Fixed
2. ✅ `src-tauri/src/backup_manager.rs` - Fixed

## Remaining Files to Fix

Run this PowerShell command to fix all remaining files:

```powershell
# Fix all Rust files
$files = @(
    "src-tauri/src/commands/face_commands.rs",
    "src-tauri/src/location_extractor.rs",
    "src-tauri/src/migration.rs",
    "src-tauri/src/object_database.rs",
    "src-tauri/src/object_detector.rs",
    "src-tauri/src/model_downloader.rs",
    "src-tauri/src/face_detector.rs"
)

foreach ($file in $files) {
    if (Test-Path $file) {
        (Get-Content $file) -replace 'picasero', 'picasera' | Set-Content $file
        Write-Host "Fixed: $file"
    }
}
```

## Testing

After fixing:
1. Delete test data directories
2. Run the app
3. Verify data is created in `picasera` directories
4. Check thumbnail cache location
5. Verify database location
6. Test model downloads

## Status

- ✅ Issue identified
- ✅ 2 files fixed (thumbnail_cache.rs, backup_manager.rs)
- ⏳ 7 files remaining
- ⏳ Migration code needed
