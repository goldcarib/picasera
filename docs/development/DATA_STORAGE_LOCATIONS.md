# Data Storage Locations - Analysis and Recommendation

## Current Situation

Picasera is currently storing data in **two different locations** on Windows:

### 1. Local AppData (`%LOCALAPPDATA%\picasera\`)
Used by: `dirs::data_local_dir()` and `dirs::cache_dir()`

**Stored here:**
- ✅ **Database** (`picasera.db`) - Photo index, albums, metadata
- ✅ **Thumbnails** (`thumbnails/`) - Cached thumbnail images
- ✅ **Face Database** (`faces.db`) - Face detection data
- ✅ **Backup Configuration** (`backup_config.json`)
- ✅ **Backup State** (`backup_state.json`)
- ✅ **Backup Queue** (`backup_queue.json`)

**Windows Path:** `C:\Users\{username}\AppData\Local\picasera\`

### 2. Roaming AppData (`%APPDATA%\picasera\`)
Used by: `dirs::data_dir()`

**Stored here:**
- ❌ **Extensions** (`extensions/`) - Extension executables and manifests
- ❌ **Color Grading Presets** (`color_grading_presets/`)

**Windows Path:** `C:\Users\{username}\AppData\Roaming\picasera\`

## Why This Split Exists

The split happened because different parts of the codebase use different `dirs` crate functions:

| Function | Returns | Intended Use |
|----------|---------|--------------|
| `dirs::data_local_dir()` | `%LOCALAPPDATA%` | Machine-specific data that shouldn't roam |
| `dirs::data_dir()` | `%APPDATA%` (Roaming) | User settings that should roam across machines |
| `dirs::cache_dir()` | `%LOCALAPPDATA%` | Temporary/cache data |

## The Problem

**Extensions and presets are in Roaming AppData, but they shouldn't be:**

1. **Extensions are executables** - They are platform-specific (`.exe` on Windows) and should NOT roam between machines
2. **Extensions are large** - Roaming AppData has size limits and syncs across domain-joined machines
3. **Inconsistency** - Most app data is in Local, but extensions are in Roaming

## Recommendation: Consolidate to Local AppData

**All Picasera data should be in Local AppData** because:

1. ✅ **No roaming needed** - Picasera is a local-first app with no cloud sync
2. ✅ **Better performance** - Local AppData doesn't sync, reducing I/O overhead
3. ✅ **Larger storage** - No roaming profile size limits
4. ✅ **Consistency** - All data in one location
5. ✅ **Platform-specific** - Extensions are executables that can't roam anyway

## Proposed Changes

### Change 1: Move Extensions to Local AppData

**File:** `src-tauri/src/extension_directory.rs`

```rust
// BEFORE (line 9)
let app_dir = dirs::data_dir()  // Returns Roaming AppData

// AFTER
let app_dir = dirs::data_local_dir()  // Returns Local AppData
```

### Change 2: Move Presets to Local AppData

**File:** `src-tauri/src/commands/preset_commands.rs`

```rust
// BEFORE (line 7)
let app_data = dirs::data_dir()  // Returns Roaming AppData

// AFTER
let app_data = dirs::data_local_dir()  // Returns Local AppData
```

## Migration Strategy

### Option A: Clean Break (Recommended for Development)

Since the app is still in development:

1. Make the code changes above
2. Update installation scripts to use Local AppData
3. Users will need to reinstall extensions (acceptable for dev phase)

### Option B: Automatic Migration (For Production)

If users already have data in Roaming:

1. On app startup, check if data exists in Roaming AppData
2. If found, copy to Local AppData
3. Delete from Roaming AppData
4. Continue using Local AppData

```rust
fn migrate_from_roaming_to_local() -> Result<(), String> {
    let roaming = dirs::data_dir()
        .ok_or("Could not determine roaming directory")?
        .join("picasera");
    
    let local = dirs::data_local_dir()
        .ok_or("Could not determine local directory")?
        .join("picasera");
    
    if roaming.exists() && !local.exists() {
        // Copy extensions
        let roaming_extensions = roaming.join("extensions");
        let local_extensions = local.join("extensions");
        
        if roaming_extensions.exists() {
            fs::create_dir_all(&local_extensions)?;
            copy_dir_recursive(&roaming_extensions, &local_extensions)?;
        }
        
        // Copy presets
        let roaming_presets = roaming.join("color_grading_presets");
        let local_presets = local.join("color_grading_presets");
        
        if roaming_presets.exists() {
            fs::create_dir_all(&local_presets)?;
            copy_dir_recursive(&roaming_presets, &local_presets)?;
        }
        
        // Delete roaming data
        fs::remove_dir_all(&roaming)?;
    }
    
    Ok(())
}
```

## Final Directory Structure

After consolidation, all data will be in:

**Windows:** `C:\Users\{username}\AppData\Local\picasera\`
**macOS:** `~/Library/Application Support/picasera/`
**Linux:** `~/.local/share/picasera/`

```
%LOCALAPPDATA%/picasera/
├── picasera.db                    # Main database
├── faces.db                       # Face detection database
├── backup_config.json             # Backup settings
├── backup_state.json              # Backup state
├── backup_queue.json              # Backup queue
├── thumbnails/                    # Thumbnail cache
│   ├── abc123.webp
│   ├── def456.webp
│   └── ...
├── extensions/                    # Extensions (MOVED from Roaming)
│   ├── com.picasera.batch-converter/
│   ├── com.picasera.photo-collage/
│   └── com.picasera.duplicate-finder/
└── color_grading_presets/         # Presets (MOVED from Roaming)
    ├── preset1.json
    └── preset2.json
```

## Benefits of Consolidation

1. **Simpler for users** - One location to find all app data
2. **Easier backup** - Backup one directory instead of two
3. **Better performance** - No roaming sync overhead
4. **More storage** - No roaming profile limits
5. **Cleaner uninstall** - Delete one directory to remove all data
6. **Consistent behavior** - All platforms use equivalent "local data" directory

## Implementation Steps

1. ✅ Update `extension_directory.rs` to use `data_local_dir()`
2. ✅ Update `preset_commands.rs` to use `data_local_dir()`
3. ✅ Update installation scripts to target Local AppData
4. ✅ Test on Windows, macOS, and Linux
5. ⚠️ (Optional) Add migration code for existing users
6. ✅ Update documentation

## Recommendation

**Implement Option A (Clean Break)** since:
- App is still in development
- No production users yet
- Simpler implementation
- Cleaner codebase

The changes are minimal (2 lines of code) and will prevent future confusion.
