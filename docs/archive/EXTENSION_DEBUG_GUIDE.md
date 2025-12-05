# Extension System Debug Guide

## Current Status

✅ **Backend Infrastructure**: Complete and registered
✅ **Extension Commands**: All registered in lib.rs
✅ **Extension Manager**: Implemented and managed
✅ **Frontend Store**: Implemented with proper hooks
✅ **UI Components**: Context menu, toolbar, settings all implemented

## Debug Steps to Find the Issue

### Step 1: Check Browser Console

With the debug logging you just added, open the app and check the browser console (F12) for:

```javascript
// These logs should appear:
console.log('All extensions in store:', extensions);
console.log('Context menu extensions:', contextMenuExtensions);
console.log('Selected photos count:', selectedPhotos.length);
```

**Expected Output:**
- `extensions` should be an array with 3 items (batch-converter, photo-collage, duplicate-finder)
- `contextMenuExtensions` should show extensions with `hook_type: 'context_menu'`
- `selectedPhotos.length` should match your selection

**If extensions array is empty:**
- Extension manager not initialized
- Extensions not discovered
- Manifest parsing failed

### Step 2: Check Extension Manager Initialization

The extension manager should auto-initialize when you call `loadExtensions()`. Check console for:

```
Extension manager already initialized
```

Or errors like:
```
Failed to load extensions: Extension manager not initialized
```

### Step 3: Verify Extension Files Exist

Check that extensions are installed at:

**Windows:**
```
%APPDATA%\picasera\extensions\
  ├── com.picasera.batch-converter\
  │   ├── manifest.json
  │   └── batch-converter.exe
  ├── com.picasera.photo-collage\
  │   ├── manifest.json
  │   └── photo-collage.exe
  └── com.picasera.duplicate-finder\
      ├── manifest.json
      └── duplicate-finder.exe
```

**macOS:**
```
~/Library/Application Support/picasera/extensions/
```

**Linux:**
```
~/.local/share/picasera/extensions/
```

### Step 4: Check Manifest Format

Open one of the manifest.json files and verify the format matches:

```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "version": "1.0.0",
  "description": "Convert photos to different formats",
  "author": "Picasera Team",
  "entry_point": "batch-converter.exe",
  "min_app_version": "0.1.0",
  "permissions": ["read_photos", "create_photos"],
  "ui_hooks": [
    {
      "type": "context_menu",
      "label": "Convert Selected...",
      "selection": "multiple"
    }
  ]
}
```

**Critical Fields:**
- `type` (not `hook_type`) - This is what the manifest uses
- `selection` - Must be "none", "single", or "multiple"
- `entry_point` - Must point to actual executable

### Step 5: Check Backend Logs

Run the app from terminal to see Rust logs:

```bash
npm run tauri dev
```

Look for:
```
Extension manager already initialized
Discovered X images, extracting metadata in parallel...
```

Or errors like:
```
Failed to discover extensions: ...
Failed to parse manifest: ...
```

## Common Issues and Fixes

### Issue 1: Extensions Array is Empty

**Cause:** Extension manager not finding extensions

**Fix:**
1. Build extensions first:
   ```bash
   cd extensions
   build-extensions.bat  # Windows
   ./build-extensions.sh # Unix
   ```

2. Install to app directory:
   ```bash
   # Windows
   xcopy /E /I batch-converter "%APPDATA%\picasera\extensions\com.picasera.batch-converter"
   xcopy /E /I photo-collage "%APPDATA%\picasera\extensions\com.picasera.photo-collage"
   xcopy /E /I duplicate-finder "%APPDATA%\picasera\extensions\com.picasera.duplicate-finder"
   ```

3. Restart app or click "Scan for New" in Settings

### Issue 2: Extensions Load But Don't Appear in Context Menu

**Cause:** `hook_type` mismatch or filtering issue

**Debug:**
```javascript
// In ExtensionContextMenu.tsx, check:
console.log('All extensions:', extensions);
console.log('Context menu extensions:', contextMenuExtensions);
console.log('Available after filtering:', availableExtensions);
```

**Fix:**
- Verify manifest uses `"type": "context_menu"` (not `hook_type`)
- Check `selection` field matches your use case
- Ensure extensions are enabled (`is_enabled: true`)

### Issue 3: Hook Type Not Matching

**Cause:** Frontend checking for `hook_type` but manifest uses `type`

**Already Fixed:** The Rust code has serde rename attributes:
```rust
#[serde(rename = "type", alias = "hook_type")]
pub hook_type: UiHookType,
```

This allows both formats to work.

### Issue 4: Extension Manager Not Initialized

**Cause:** `init_extension_manager` not called or failed

**Fix:**
The store calls it automatically in `loadExtensions()`:
```typescript
try {
  await invoke('init_extension_manager');
} catch (e) {
  console.log('Extension manager already initialized');
}
```

If you see errors, check:
- Extension directory permissions
- Manifest file syntax
- Entry point file exists

## Testing Checklist

- [ ] Extensions built successfully (`build-extensions.bat`)
- [ ] Extensions installed to app directory
- [ ] App restarted or "Scan for New" clicked
- [ ] Browser console shows extensions loaded
- [ ] Context menu shows extension items
- [ ] Clicking extension executes successfully

## Quick Test

1. **Open browser console** (F12)
2. **Select 2-3 photos** in gallery
3. **Right-click** on a photo
4. **Check console output:**
   ```
   All extensions in store: [...]
   Context menu extensions: [...]
   Selected photos count: 3
   ```

5. **Expected result:**
   - Context menu shows "Convert Selected..." and "Create Collage from Selected..."
   - Clicking executes the extension

## If Still Not Working

Add more debug logging to the store:

```typescript
// In extensionStore.ts, loadExtensions method:
loadExtensions: async () => {
  console.log('🔍 Starting loadExtensions...');
  set({ loading: true, error: null });
  
  try {
    console.log('🔍 Initializing extension manager...');
    await invoke('init_extension_manager');
    console.log('✅ Extension manager initialized');
  } catch (e) {
    console.log('ℹ️ Extension manager already initialized');
  }
  
  console.log('🔍 Fetching extensions...');
  const extensions = await invoke<Extension[]>('get_extensions');
  console.log('✅ Loaded extensions:', extensions);
  console.log('📊 Extension count:', extensions.length);
  
  extensions.forEach((ext, i) => {
    console.log(`📦 Extension ${i + 1}:`, {
      id: ext.id,
      name: ext.name,
      enabled: ext.is_enabled,
      hooks: ext.ui_hooks.map(h => h.hook_type)
    });
  });
  
  set({ extensions, loading: false });
},
```

## Next Steps

1. **Run the app** with debug logging
2. **Check console output** for the logs above
3. **Report findings:**
   - Are extensions loading? (check extensions array)
   - Are they filtered correctly? (check contextMenuExtensions)
   - Are they enabled? (check is_enabled field)
   - Do manifests have correct format? (check ui_hooks)

4. **If extensions not loading:**
   - Check if files exist in app directory
   - Check manifest.json syntax
   - Check backend logs for errors

5. **If extensions load but don't appear:**
   - Check hook_type filtering
   - Check selection requirements
   - Check is_enabled status

## Success Criteria

When working correctly, you should see:

1. **Console logs:**
   ```
   All extensions in store: [3 extensions]
   Context menu extensions: [2 extensions with context_menu hooks]
   Selected photos count: 3
   ```

2. **Context menu:**
   - "Convert Selected..." (Batch Converter)
   - "Create Collage from Selected..." (Photo Collage)

3. **Clicking extension:**
   - Console shows execution progress
   - New files created in photo directory
   - Success message displayed

## Reference Files

- **Extension Commands**: `src-tauri/src/commands/extension_commands.rs`
- **Extension Manager**: `src-tauri/src/extension_manager.rs`
- **Extension Store**: `src/stores/extensionStore.ts`
- **Context Menu**: `src/components/extensions/ExtensionContextMenu.tsx`
- **Manifests**: `extensions/*/manifest.json`
- **Build Scripts**: `extensions/build-extensions.bat`
