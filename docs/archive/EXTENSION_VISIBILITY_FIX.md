# Extension Visibility Fix - Complete ✅

## Issues Identified and Fixed

### Issue 1: Extensions in Wrong Location ✅
**Problem:** Extensions were built in the project directory but the app looks for them in AppData.

**Solution:** Created installation scripts that copy built extensions to the correct location.

### Issue 2: Duplicate Finder Entry Point Mismatch ✅
**Problem:** Manifest had `"entry_point": "duplicate-finder"` but file was `duplicate-finder.exe`.

**Solution:** Fixed manifest to use `"entry_point": "duplicate-finder.exe"`.

### Issue 3: Data Storage Split Between Local and Roaming ✅
**Problem:** Extensions were in Roaming AppData (`%APPDATA%`) while database/thumbnails were in Local AppData (`%LOCALAPPDATA%`).

**Solution:** Consolidated all data to Local AppData for consistency and correctness.

## Changes Made

### 1. Fixed Duplicate Finder Manifest ✅
**File:** `extensions/duplicate-finder/manifest.json`
```json
// Changed from:
"entry_point": "duplicate-finder"

// To:
"entry_point": "duplicate-finder.exe"
```

### 2. Created Installation Scripts ✅
**Files:** 
- `extensions/install-extensions.bat` (Windows)
- `extensions/install-extensions.sh` (macOS/Linux)

These scripts copy built extensions from the project directory to the correct AppData location.

### 3. Consolidated Data Storage ✅
**Files:**
- `src-tauri/src/extension_directory.rs` - Changed to use `data_local_dir()`
- `src-tauri/src/commands/preset_commands.rs` - Changed to use `data_local_dir()`
- `extensions/install-extensions.bat` - Updated to use `%LOCALAPPDATA%`

All Picasera data is now in Local AppData:
- **Windows:** `%LOCALAPPDATA%\picasera\`
- **macOS:** `~/Library/Application Support/picasera/`
- **Linux:** `~/.local/share/picasera/`

## How to Fix Extension Visibility

### Step 1: Build Extensions
```cmd
cd extensions
build-extensions.bat
```

### Step 2: Install Extensions
```cmd
install-extensions.bat
```

This copies the built extensions to `%LOCALAPPDATA%\picasera\extensions\`.

### Step 3: Restart Picasera
Close and reopen the app to load the extensions.

### Step 4: Verify
Extensions should now appear in:
- Toolbar buttons (🔄 Convert, 🖼️ Collage, 🔍 Find Duplicates)
- Tools menu
- Right-click context menu (for multi-select operations)

## Verification Commands

### Check Extensions Are Installed
```cmd
dir "%LOCALAPPDATA%\picasera\extensions"
```

You should see:
```
com.picasera.batch-converter
com.picasera.photo-collage
com.picasera.duplicate-finder
```

### Check Each Extension Has Required Files
```cmd
dir "%LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter"
```

You should see:
```
manifest.json
batch-converter.exe
settings-schema.json (optional)
```

## Complete Workflow

### First Time Setup
```cmd
# 1. Navigate to extensions directory
cd extensions

# 2. Build all extensions
build-extensions.bat

# 3. Install to AppData
install-extensions.bat

# 4. Start Picasera
cd ..
npm run tauri dev
```

### After Making Changes
```cmd
# 1. Rebuild extensions
cd extensions
build-extensions.bat

# 2. Reinstall
install-extensions.bat

# 3. Restart Picasera (close and reopen)
```

## Why Extensions Weren't Appearing

1. **Wrong Location:** Extensions were in `extensions/` (project directory) but the app looks in `%LOCALAPPDATA%\picasera\extensions\`

2. **Entry Point Mismatch:** Duplicate finder manifest didn't match the actual executable name

3. **Data Split:** Extensions were configured for Roaming AppData but should be in Local AppData

## What's Fixed Now

✅ **Correct Location:** Extensions install to `%LOCALAPPDATA%\picasera\extensions\`
✅ **Correct Entry Points:** All manifests match actual executable names
✅ **Unified Storage:** All data in Local AppData (no split between Local and Roaming)
✅ **Installation Scripts:** Automated copying of extensions to correct location
✅ **Documentation:** Clear instructions for building and installing

## Extension Locations

### Development (Project Directory)
```
extensions/
├── batch-converter/
│   ├── src/main.rs
│   ├── Cargo.toml
│   ├── manifest.json
│   └── batch-converter.exe (after build)
├── photo-collage/
│   └── ...
└── duplicate-finder/
    └── ...
```

### Runtime (Local AppData)
```
%LOCALAPPDATA%/picasera/extensions/
├── com.picasera.batch-converter/
│   ├── manifest.json
│   ├── batch-converter.exe
│   └── settings-schema.json
├── com.picasera.photo-collage/
│   └── ...
└── com.picasera.duplicate-finder/
    └── ...
```

## Troubleshooting

### Extensions Still Not Appearing

1. **Verify installation:**
   ```cmd
   dir "%LOCALAPPDATA%\picasera\extensions"
   ```

2. **Check console for errors:**
   - Open DevTools in Picasera
   - Look for "Loaded extensions:" message
   - Check for any error messages

3. **Verify manifest.json is valid:**
   - Open each manifest in a text editor
   - Ensure valid JSON syntax
   - Verify `entry_point` matches executable name

4. **Reinstall:**
   ```cmd
   cd extensions
   install-extensions.bat
   ```

5. **Restart Picasera**

### Build Errors

1. **Check Rust is installed:**
   ```cmd
   rustc --version
   cargo --version
   ```

2. **Clean and rebuild:**
   ```cmd
   cd extensions/extension-name
   cargo clean
   cargo build --release
   ```

## Related Documentation

- **DATA_STORAGE_CONSOLIDATION_COMPLETE.md** - Details on data storage changes
- **EXTENSION_NOT_APPEARING_DIAGNOSIS.md** - Detailed diagnosis and troubleshooting
- **EXTENSION_QUICK_REFERENCE.md** - Quick reference for extension development
- **EXTENSION_BUILD_INSTRUCTIONS.md** - Build instructions
- **EXTENSION_ARCHITECTURE_EXPLAINED.md** - Architecture overview

## Summary

All three issues have been fixed:
1. ✅ Installation scripts copy extensions to correct location
2. ✅ Duplicate finder manifest fixed
3. ✅ All data consolidated to Local AppData

**To see extensions in the app:**
1. Run `cd extensions && install-extensions.bat`
2. Restart Picasera
3. Extensions will appear in toolbar, menu, and context menu
