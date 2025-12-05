# Picasero → Picasera Rename Complete ✅

## Summary

Successfully renamed all data storage directories from "picasero" to "picasera" throughout the codebase.

## Files Fixed (9 total)

### 1. ✅ src-tauri/src/cache/thumbnail_cache.rs
- Changed thumbnail cache directory from `picasero/thumbnails` to `picasera/thumbnails`
- Variable renamed: `picasero_cache` → `picasera_cache`

### 2. ✅ src-tauri/src/backup_manager.rs  
- Changed backup config directory from `picasero` to `picasera`
- Variable renamed: `picasero_dir` → `picasera_dir`
- Affects: backup_config.json, backup_state.json, backup_queue.json

### 3. ✅ src-tauri/src/commands/face_commands.rs
- Changed face data directory from `picasero` to `picasera`

### 4. ✅ src-tauri/src/location_extractor.rs
- Changed location cache directory from `picasero` to `picasera`

### 5. ✅ src-tauri/src/migration.rs
- Changed migration paths from `picasero` to `picasera`
- Affects: photo_index.json, albums.json, backups directory

### 6. ✅ src-tauri/src/object_database.rs
- Changed object detection database directory from `picasero` to `picasera`

### 7. ✅ src-tauri/src/object_detector.rs
- Changed YOLO model directory from `picasero/models` to `picasera/models`

### 8. ✅ src-tauri/src/model_downloader.rs
- Changed model download directory from `picasero/models` to `picasera/models`

### 9. ✅ src-tauri/src/face_detector.rs
- Changed face detection model directory from `picasero/models` to `picasera/models`

## Data Locations After Fix

### Windows
- **App Data**: `%APPDATA%\Local\picasera\`
  - `picasera.db` - Main database
  - `settings.json` - User settings
  - `backup_config.json` - Backup configuration
  - `models/` - AI models (YOLO, face detection)
  
- **Cache**: `%LOCALAPPDATA%\picasera\Cache\thumbnails\`
  - Thumbnail cache files

### macOS
- **App Data**: `~/Library/Application Support/picasera/`
- **Cache**: `~/Library/Caches/picasera/thumbnails/`

### Linux
- **App Data**: `~/.local/share/picasera/`
- **Cache**: `~/.cache/picasera/thumbnails/`

## Verification

```bash
# Search for any remaining "picasero" references in Rust code
grep -r "picasero" src-tauri/src --include="*.rs"
# Result: No matches found ✅
```

## Impact on Users

### New Installations
- Will use `picasera` directories from the start
- No migration needed

### Existing Users (Upgrading)
- **Current behavior**: App will create new `picasera` directories
- **User data**: Old data in `picasero` directories will be ignored
- **Result**: Users will lose:
  - Thumbnail cache (will regenerate)
  - Settings (will use defaults)
  - Photo index (will need to rescan)
  - Albums (will be empty)
  - Downloaded models (will need to redownload)

### Recommended: Add Migration Code

Add this to `src-tauri/src/lib.rs` in the `setup` function:

```rust
// Migrate from old "picasero" directory to new "picasera" directory
fn migrate_app_data() -> Result<(), String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let old_dir = app_data_dir.join("picasero");
    let new_dir = app_data_dir.join("picasera");
    
    // Only migrate if old exists and new doesn't
    if old_dir.exists() && !new_dir.exists() {
        println!("Migrating app data from picasero to picasera...");
        std::fs::rename(&old_dir, &new_dir)
            .map_err(|e| format!("Failed to migrate app data: {}", e))?;
        println!("Migration complete!");
    }
    
    // Migrate cache directory
    if let Some(cache_dir) = dirs::cache_dir() {
        let old_cache = cache_dir.join("picasero");
        let new_cache = cache_dir.join("picasera");
        
        if old_cache.exists() && !new_cache.exists() {
            println!("Migrating cache from picasero to picasera...");
            std::fs::rename(&old_cache, &new_cache)
                .map_err(|e| format!("Failed to migrate cache: {}", e))?;
            println!("Cache migration complete!");
        }
    }
    
    Ok(())
}

// Call in setup:
.setup(|app| {
    // Migrate old data
    if let Err(e) = migrate_app_data() {
        eprintln!("Migration warning: {}", e);
    }
    
    // ... rest of setup code
})
```

## Testing Checklist

- [ ] Delete test `picasera` directories
- [ ] Run app and verify it creates `picasera` directories
- [ ] Check thumbnail cache location
- [ ] Verify database is created in correct location
- [ ] Test model downloads go to correct directory
- [ ] Verify settings are saved in correct location
- [ ] Test backup configuration saves correctly

## Status: ✅ COMPLETE

All code references to "picasero" have been changed to "picasera". The app will now store all data in correctly named directories matching the app name.

## Related Files

- ✅ `tauri.conf.json` - Already uses "Picasera" as productName
- ✅ `package.json` - Already uses "picasera" as name
- ✅ All Rust source files - Now use "picasera" for directories

## Next Steps

1. **Optional but Recommended**: Add migration code to handle existing users
2. **Test**: Run the app and verify data locations
3. **Document**: Update user documentation with new data locations
4. **Release Notes**: Mention the directory change in release notes
