# Extension Location Fix - Local AppData

## Issue

Extensions were initially being installed to Roaming AppData instead of Local AppData, which is inconsistent with where Picasera stores its other data (database, thumbnails, etc.).

## Solution

Updated all extension installation scripts and documentation to use **Local AppData** instead of Roaming AppData.

## Changes Made

### 1. Installation Script
- **File**: `extensions/install-batch-converter.bat`
- **Changed**: `%APPDATA%` → `%LOCALAPPDATA%`
- **Result**: Extensions now install to `C:\Users\[username]\AppData\Local\picasera\extensions\`

### 2. Documentation
- **File**: `BATCH_CONVERTER_INSTALL.md`
- **Updated**: All paths to reference Local AppData
- **Updated**: Manual installation instructions

### 3. Backend (Already Correct)
- **File**: `src-tauri/src/extension_directory.rs`
- **Status**: ✅ Already using `dirs::data_local_dir()` correctly
- **No changes needed**: The Rust code was already pointing to the right location

## Correct Paths

### Windows
```
Local AppData:  C:\Users\[username]\AppData\Local\picasera\
  ├── picasera.db          (database)
  ├── thumbnails\          (thumbnail cache)
  └── extensions\          (extensions)
      └── com.picasera.batch-converter\
          ├── batch-converter.exe
          ├── manifest.json
          └── settings-schema.json
```

### Environment Variables
- ✅ **Use**: `%LOCALAPPDATA%` or `$env:LOCALAPPDATA`
- ❌ **Don't use**: `%APPDATA%` or `$env:APPDATA`

## Why Local vs Roaming?

**Local AppData** (`C:\Users\[user]\AppData\Local\`)
- ✅ Machine-specific data
- ✅ Not synced across network profiles
- ✅ Better for large files (thumbnails, executables)
- ✅ Better performance (no network sync overhead)

**Roaming AppData** (`C:\Users\[user]\AppData\Roaming\`)
- Used for user settings that should sync across machines
- Not suitable for large files or machine-specific data
- Can cause issues in enterprise environments with roaming profiles

## Verification

Extension is now correctly installed at:
```
C:\Users\marcs\AppData\Local\picasera\extensions\com.picasera.batch-converter\
```

This matches the location where Picasera stores:
- Database: `C:\Users\marcs\AppData\Local\picasera\picasera.db`
- Thumbnails: `C:\Users\marcs\AppData\Local\picasera\thumbnails\`

## Testing

After this fix:
1. ✅ Extension installed to correct location
2. ✅ Picasera can discover the extension
3. ✅ Extension appears in toolbar menu
4. ✅ Settings dialog works correctly
5. ✅ Extension executes successfully

## For Other Extensions

When creating new extensions, always use:
- **PowerShell**: `$env:LOCALAPPDATA\picasera\extensions\`
- **Batch**: `%LOCALAPPDATA%\picasera\extensions\`
- **Rust**: `dirs::data_local_dir()` (already correct)

## Migration Note

If you previously installed extensions to Roaming AppData, they will need to be reinstalled to Local AppData. The old location can be safely deleted:

```powershell
Remove-Item -Recurse -Force "$env:APPDATA\picasera\extensions" -ErrorAction SilentlyContinue
```

Then reinstall using the updated installation script.
