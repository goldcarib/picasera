# Extension System Debug Summary

## What I Just Did

Added comprehensive debug logging to help diagnose why extensions aren't appearing in the context menu.

## Changes Made

### 1. Enhanced Store Logging (`src/stores/extensionStore.ts`)

**In `loadExtensions()`:**
- 🔍 Shows when extension loading starts
- ✅ Confirms extension manager initialization
- 📊 Shows total extension count
- 📦 Logs each extension's details (id, name, enabled status, hooks)

**In `getExtensionsByHookType()`:**
- 🔍 Shows which hook type is being filtered
- 📊 Shows total extensions before filtering
- Logs each extension's evaluation (enabled, hasHook, hook types)
- ✅ Shows final filtered count

### 2. Context Menu Logging (`src/components/extensions/ExtensionContextMenu.tsx`)

Already has:
- All extensions in store
- Context menu extensions after filtering
- Selected photos count

## How to Debug

### Step 1: Run the App

```bash
npm run tauri dev
```

### Step 2: Open Browser Console (F12)

### Step 3: Select Photos and Right-Click

You should see output like:

```
🔍 Starting loadExtensions...
🔍 Initializing extension manager...
✅ Extension manager initialized
🔍 Fetching extensions...
✅ Loaded extensions: [...]
📊 Extension count: 3
📦 Extension 1: {id: "com.picasera.batch-converter", name: "Batch Converter", ...}
📦 Extension 2: {id: "com.picasera.photo-collage", name: "Photo Collage", ...}
📦 Extension 3: {id: "com.picasera.duplicate-finder", name: "Duplicate Finder", ...}

🔍 Filtering extensions by hook type: "context_menu"
📊 Total extensions: 3
  - Batch Converter: enabled=true, hasHook=true, hooks=context_menu
  - Photo Collage: enabled=true, hasHook=true, hooks=context_menu
  - Duplicate Finder: enabled=true, hasHook=false, hooks=menu
✅ Filtered extensions: 2

All extensions in store: [3 extensions]
Context menu extensions: [2 extensions]
Selected photos count: 3
```

## What to Look For

### ✅ Good Signs

1. **Extension count > 0**: Extensions are loading
2. **enabled=true**: Extensions are enabled
3. **hasHook=true**: Extension has the right hook type
4. **Filtered extensions > 0**: Extensions pass filtering
5. **Context menu shows items**: UI is working

### ❌ Bad Signs

1. **Extension count: 0**
   - Extensions not installed
   - Extension directory not found
   - Manifest parsing failed

2. **enabled=false**
   - Extension disabled in settings
   - Need to enable in Settings → Extensions

3. **hasHook=false**
   - Manifest doesn't have context_menu hook
   - Hook type mismatch (check manifest.json)

4. **Filtered extensions: 0**
   - All extensions filtered out
   - Check selection requirements
   - Check enabled status

5. **Error messages**
   - Check backend logs
   - Check manifest syntax
   - Check file permissions

## Quick Fixes

### If Extension Count is 0

1. **Build extensions:**
   ```bash
   cd extensions
   build-extensions.bat  # Windows
   ```

2. **Install extensions:**
   ```bash
   xcopy /E /I batch-converter "%APPDATA%\picasera\extensions\com.picasera.batch-converter"
   xcopy /E /I photo-collage "%APPDATA%\picasera\extensions\com.picasera.photo-collage"
   xcopy /E /I duplicate-finder "%APPDATA%\picasera\extensions\com.picasera.duplicate-finder"
   ```

3. **Restart app** or click "Scan for New" in Settings

### If Extensions Load But Don't Appear

1. **Check enabled status** in Settings → Extensions
2. **Check manifest format** - should use `"type": "context_menu"`
3. **Check selection requirements** - "none", "single", or "multiple"

### If Hooks Don't Match

Check manifest.json:
```json
{
  "ui_hooks": [
    {
      "type": "context_menu",  // ← Must be "context_menu"
      "label": "Convert Selected...",
      "selection": "multiple"  // ← Must match your use case
    }
  ]
}
```

## Expected Behavior

When working correctly:

1. **Console shows:**
   - 3 extensions loaded
   - 2 context menu extensions (batch-converter, photo-collage)
   - 1 menu extension (duplicate-finder)

2. **Context menu shows:**
   - "Convert Selected..." (when photos selected)
   - "Create Collage from Selected..." (when photos selected)

3. **Clicking extension:**
   - Executes successfully
   - Creates new files
   - Shows success message

## Next Steps

1. **Run the app** with new debug logging
2. **Check console output** - copy and paste the logs
3. **Identify the issue:**
   - Extensions not loading? → Check installation
   - Extensions loading but not appearing? → Check hooks/filtering
   - Extensions appearing but not working? → Check execution

4. **Report back** with console output for further diagnosis

## Reference

See `EXTENSION_DEBUG_GUIDE.md` for detailed troubleshooting steps.
