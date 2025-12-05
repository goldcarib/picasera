# Extension Not Appearing - Diagnosis and Fix

## Problem

Extensions were not appearing in the Picasera app after building them. This was due to two issues:

### Issue 1: Location Mismatch

**Expected Location**: `%APPDATA%\picasera\extensions\com.picasera.{extension-id}\`
**Actual Location**: `extensions\{extension-name}\` (project directory)

The extension system is designed to load extensions from the AppData directory, but the built extensions remained in the project's `extensions/` folder.

### Issue 2: Entry Point Mismatch (Duplicate Finder)

The duplicate-finder manifest had:
```json
"entry_point": "duplicate-finder"
```

But the actual file was `duplicate-finder.exe` on Windows.

## Solution

### Step 1: Fix the Duplicate Finder Manifest

✅ **FIXED**: Changed `"entry_point": "duplicate-finder"` to `"entry_point": "duplicate-finder.exe"`

### Step 2: Install Extensions to AppData

Created installation scripts that copy built extensions to the correct location:

- **Windows**: `extensions/install-extensions.bat`
- **macOS/Linux**: `extensions/install-extensions.sh`

## How to Install Extensions

### Windows

1. Open Command Prompt or PowerShell
2. Navigate to the `extensions` directory:
   ```cmd
   cd extensions
   ```
3. Run the installation script:
   ```cmd
   install-extensions.bat
   ```

**Note:** Extensions are now installed to `%LOCALAPPDATA%\picasera\extensions\` (Local AppData, not Roaming)

### macOS/Linux

1. Open Terminal
2. Navigate to the `extensions` directory:
   ```bash
   cd extensions
   ```
3. Make the script executable (first time only):
   ```bash
   chmod +x install-extensions.sh
   ```
4. Run the installation script:
   ```bash
   ./install-extensions.sh
   ```

## What the Installation Script Does

1. Creates the extensions directory in Local AppData if it doesn't exist:
   - **Windows**: `%LOCALAPPDATA%\picasera\extensions\` (Local AppData)
   - **macOS**: `~/Library/Application Support/picasera/extensions/`
   - **Linux**: `~/.local/share/picasera/extensions/`

2. Copies each extension to its own subdirectory:
   - `com.picasera.batch-converter/`
   - `com.picasera.photo-collage/`
   - `com.picasera.duplicate-finder/`

3. For each extension, copies:
   - `manifest.json` (extension metadata)
   - Executable file (`.exe` on Windows, no extension on Unix)
   - `settings-schema.json` (if present)

## Verifying Installation

After running the installation script:

1. **Check the Local AppData directory**:
   - Windows: Open `%LOCALAPPDATA%\picasera\extensions\` in File Explorer (or run `explorer %LOCALAPPDATA%\picasera\extensions`)
   - macOS: Open `~/Library/Application Support/picasera/extensions/` in Finder
   - Linux: Open `~/.local/share/picasera/extensions/` in your file manager

2. **Verify each extension folder contains**:
   - `manifest.json`
   - Executable file (e.g., `batch-converter.exe`)
   - `settings-schema.json` (optional)

3. **Restart Picasera**

4. **Check for extensions in the app**:
   - Look for extension buttons in the toolbar
   - Check the Tools menu for extension menu items
   - Right-click on photos to see context menu items

## Extension Locations

### Development (Project Directory)
```
extensions/
├── batch-converter/
│   ├── manifest.json
│   ├── batch-converter.exe
│   └── settings-schema.json
├── photo-collage/
│   ├── manifest.json
│   ├── photo-collage.exe
│   └── settings-schema.json
└── duplicate-finder/
    ├── manifest.json
    ├── duplicate-finder.exe
    └── settings-schema.json
```

### Runtime (Local AppData Directory)
```
%LOCALAPPDATA%/picasera/extensions/
├── com.picasera.batch-converter/
│   ├── manifest.json
│   ├── batch-converter.exe
│   └── settings-schema.json
├── com.picasera.photo-collage/
│   ├── manifest.json
│   ├── photo-collage.exe
│   └── settings-schema.json
└── com.picasera.duplicate-finder/
    ├── manifest.json
    ├── duplicate-finder.exe
    └── settings-schema.json
```

## Troubleshooting

### Extensions Still Not Appearing

1. **Check the console for errors**:
   - Open DevTools in Picasera (if available)
   - Look for extension loading errors

2. **Verify manifest.json is valid**:
   - Open each manifest.json in a text editor
   - Ensure it's valid JSON (no syntax errors)
   - Verify the `entry_point` matches the actual executable name

3. **Check executable permissions** (macOS/Linux):
   ```bash
   ls -la ~/.local/share/picasera/extensions/*/
   ```
   Executables should have execute permission (`-rwxr-xr-x`)

4. **Manually verify extension discovery**:
   - Check if the extension manager is initializing
   - Look for "Loaded extensions:" in the console

### Rebuilding Extensions

If you make changes to an extension:

1. Rebuild the extension:
   ```cmd
   cd extensions
   build-extensions.bat
   ```

2. Reinstall to AppData:
   ```cmd
   install-extensions.bat
   ```

3. Restart Picasera

## Complete Workflow

### First Time Setup

```cmd
# 1. Build all extensions
cd extensions
build-extensions.bat

# 2. Install to AppData
install-extensions.bat

# 3. Start Picasera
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

## Extension System Architecture

```
┌─────────────────────────────────────────┐
│         Picasera Application            │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │    Extension Manager (Rust)       │ │
│  │                                   │ │
│  │  - Discovers extensions in        │ │
│  │    %APPDATA%/picasera/extensions/ │ │
│  │  - Parses manifest.json           │ │
│  │  - Validates permissions          │ │
│  │  - Registers UI hooks             │ │
│  └───────────────────────────────────┘ │
│                                         │
│  ┌───────────────────────────────────┐ │
│  │    Extension Store (React)        │ │
│  │                                   │ │
│  │  - Loads extensions on startup    │ │
│  │  - Provides UI integration        │ │
│  │  - Handles execution              │ │
│  └───────────────────────────────────┘ │
└─────────────────────────────────────────┘
                    │
                    ↓
        ┌───────────────────────────┐
        │  Local AppData Extensions │
        │                           │
        │  com.picasera.*           │
        │  ├── manifest.json        │
        │  ├── executable           │
        │  └── settings-schema      │
        └───────────────────────────┘
```

## Next Steps

1. ✅ Run `install-extensions.bat` to copy extensions to AppData
2. ✅ Restart Picasera
3. ✅ Verify extensions appear in the UI
4. Test extension functionality

## Summary

The extensions weren't appearing because they were in the wrong location. The extension system looks for extensions in the Local AppData directory (`%LOCALAPPDATA%\picasera\extensions\`), not the project directory. Running the installation script copies the built extensions to the correct location where Picasera can find them.

**Important:** Extensions are now stored in **Local AppData** (not Roaming AppData) for better performance and correct semantics. See `DATA_STORAGE_CONSOLIDATION_COMPLETE.md` for details.
