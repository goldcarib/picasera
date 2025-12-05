# Extension System Integration Review

## Current Status

### ✅ What's Working

1. **Backend Infrastructure** (Complete)
   - Extension discovery and registry
   - Manifest parsing and validation
   - Process management and JSON-RPC protocol
   - Permission system
   - Resource monitoring
   - Tauri commands

2. **Frontend Components** (Complete)
   - ExtensionSettings.tsx - Settings panel
   - ExtensionMenuItems.tsx - Menu integration
   - ExtensionContextMenu.tsx - Context menu integration
   - ExtensionToolbarButtons.tsx - Toolbar buttons
   - ExtensionProgressDialog.tsx - Progress tracking
   - PermissionReviewDialog.tsx - Permission review

3. **Extension Store** (Complete)
   - State management with Zustand
   - Extension loading and execution
   - Enable/disable functionality
   - Hook type filtering

### ❌ Issues Found

#### 1. **UI Components Not Integrated**
The extension UI components exist but are NOT integrated into the main application:
- ExtensionMenuItems not added to any menu
- ExtensionContextMenu not added to PhotoContextMenu
- No way for users to access extensions

#### 2. **Type Import Error**
`ExtensionContextMenu.tsx` imports `Photo` from wrong location:
```typescript
import type { Extension, Photo } from '../../types/extensions';
```
Should be:
```typescript
import type { Extension } from '../../types/extensions';
import type { Photo } from '../../types';
```

#### 3. **Extension Discovery Not Automatic**
Extensions are discovered only when:
- Extension manager is initialized
- User manually reloads extensions

New extensions added to the `extensions/` folder won't appear until:
- App restart, OR
- Manual reload via Settings

#### 4. **No Menu Component**
The previous session mentioned adding extensions to `MainMenu.tsx` and `PhotoContextMenu.tsx`, but:
- `MainMenu.tsx` doesn't exist
- Integration was never completed

## Required Fixes

### Fix 1: Fix Type Import in ExtensionContextMenu

**File**: `src/components/extensions/ExtensionContextMenu.tsx`

```typescript
// WRONG
import type { Extension, Photo } from '../../types/extensions';

// CORRECT
import type { Extension } from '../../types/extensions';
import type { Photo } from '../../types';
```

### Fix 2: Integrate Extensions into PhotoContextMenu

**File**: `src/components/gallery/PhotoContextMenu.tsx`

Add extension context menu items at the bottom of the menu:

```typescript
import { ExtensionContextMenu } from '../extensions/ExtensionContextMenu';

// ... existing code ...

// Add before the closing </div>:
<ExtensionContextMenu 
  selectedPhotos={[photo]}
  onExecute={(extensionId) => {
    console.log('Executing extension:', extensionId);
  }}
  onClose={onClose}
/>
```

### Fix 3: Add Extension Menu to GalleryView Header

**File**: `src/components/GalleryView.tsx`

Add a Tools/Extensions menu button in the header:

```typescript
import { ExtensionMenuItems } from './extensions/ExtensionMenuItems';
import { Wrench } from 'lucide-react';

// Add to header section:
<button
  onClick={() => setShowExtensionsMenu(!showExtensionsMenu)}
  className="p-2 hover:bg-white/10 rounded-lg transition-colors"
  title="Extensions"
>
  <Wrench className="w-5 h-5" />
</button>

{showExtensionsMenu && (
  <div className="absolute top-12 right-0 bg-gray-800 border border-gray-700 rounded-lg shadow-xl z-50 py-1 min-w-[200px]">
    <ExtensionMenuItems onExecute={(id) => {
      console.log('Executing:', id);
      setShowExtensionsMenu(false);
    }} />
  </div>
)}
```

### Fix 4: Add Auto-Discovery on Settings Open

**File**: `src/stores/extensionStore.ts`

Remove the caching that prevents reloading:

```typescript
// REMOVE THIS CHECK:
const { extensions } = get();
if (extensions.length > 0) {
  return;
}

// Always reload to pick up new extensions
```

### Fix 5: Add Extension Reload Button in Settings

**File**: `src/components/extensions/ExtensionSettings.tsx`

Add a "Scan for Extensions" button:

```typescript
<button
  onClick={async () => {
    await reloadExtensions();
  }}
  className="px-4 py-2 bg-white/10 hover:bg-white/15 rounded-lg transition-colors"
>
  Scan for New Extensions
</button>
```

## How Extensions Are Discovered

### Current Discovery Process

1. **On App Start**:
   - Extension manager initializes
   - Scans `{AppData}/picasera/extensions/` directory
   - Reads all `manifest.json` files
   - Validates manifests
   - Registers valid extensions

2. **Extension Directory Structure**:
   ```
   {AppData}/picasera/extensions/
   ├── com.picasera.duplicate-finder/
   │   ├── manifest.json
   │   └── extension.exe (or extension on Unix)
   ├── com.picasera.batch-converter/
   │   ├── manifest.json
   │   └── extension.exe
   └── com.picasera.photo-collage/
       ├── manifest.json
       └── extension.exe
   ```

3. **Manifest Requirements**:
   - Must be valid JSON
   - Must have required fields: id, name, version, entry_point
   - Entry point executable must exist
   - Permissions must be valid

### Making Discovery Automatic

To make new extensions automatically appear:

#### Option A: Watch for File Changes (Recommended)
Add file system watcher to extension manager:

```rust
// In extension_manager.rs
use notify::{Watcher, RecursiveMode, watcher};

impl ExtensionManager {
    pub fn start_watching(&mut self) -> Result<(), String> {
        let (tx, rx) = channel();
        let mut watcher = watcher(tx, Duration::from_secs(2))
            .map_err(|e| format!("Failed to create watcher: {}", e))?;
        
        let extensions_dir = ExtensionDirectory::get_extensions_dir()?;
        watcher.watch(&extensions_dir, RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch directory: {}", e))?;
        
        // Spawn thread to handle events
        std::thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(event) => {
                        // Reload extensions when manifest.json changes
                        if let Some(path) = event.path {
                            if path.ends_with("manifest.json") {
                                // Trigger reload
                            }
                        }
                    }
                    Err(e) => break,
                }
            }
        });
        
        Ok(())
    }
}
```

#### Option B: Periodic Scanning
Add periodic scan every 30 seconds:

```rust
// In extension_manager.rs
pub fn start_periodic_scan(&self) {
    let manager = Arc::clone(&self.inner);
    
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(30));
            
            if let Ok(mut inner) = manager.lock() {
                let _ = inner.reload_extensions();
            }
        }
    });
}
```

#### Option C: Manual Reload (Current)
User must:
1. Open Settings → Extensions
2. Click "Reload Extensions" button
3. New extensions appear

## Testing New Extensions

### To Test Auto-Discovery:

1. **Create a new extension**:
   ```bash
   cd extensions
   cp -r EXTENSION_TEMPLATE my-new-extension
   cd my-new-extension
   ```

2. **Edit manifest.json**:
   ```json
   {
     "id": "com.picasera.my-new-extension",
     "name": "My New Extension",
     "version": "1.0.0",
     "description": "Test extension",
     "author": "Test",
     "entry_point": "extension.exe",
     "min_app_version": "0.1.0",
     "permissions": ["read_photos"],
     "ui_hooks": [{
       "type": "menu",
       "location": "tools",
       "label": "My Extension..."
     }]
   }
   ```

3. **Build the extension**:
   ```bash
   cargo build --release
   cp target/release/extension.exe .
   ```

4. **Copy to extensions directory**:
   ```bash
   # Windows
   xcopy /E /I . "%APPDATA%\picasera\extensions\com.picasera.my-new-extension"
   
   # macOS/Linux
   cp -r . ~/Library/Application\ Support/picasera/extensions/com.picasera.my-new-extension
   ```

5. **Reload extensions**:
   - Open Picasera
   - Settings → Extensions → "Reload Extensions"
   - Your extension should appear

## Recommendations

### Immediate Actions (Required)

1. ✅ **Fix type import** in ExtensionContextMenu.tsx
2. ✅ **Integrate ExtensionContextMenu** into PhotoContextMenu
3. ✅ **Add Extensions menu** to GalleryView header
4. ✅ **Remove caching** from loadExtensions to allow reloading
5. ✅ **Add "Scan for Extensions" button** in Settings

### Future Enhancements (Optional)

1. **File System Watcher**: Auto-detect new extensions without manual reload
2. **Extension Marketplace**: Browse and install extensions from UI
3. **Extension Updates**: Check for and install extension updates
4. **Extension Settings**: Per-extension configuration UI
5. **Extension Logs**: View extension output and errors in UI
6. **Extension Permissions**: Review and approve permissions before first run

## Summary

The extension system backend is complete and functional, but the UI integration is incomplete:

- ❌ Extensions not accessible from main UI
- ❌ Type import error prevents compilation
- ❌ No automatic discovery of new extensions
- ❌ Users can't easily access extension features

After applying the fixes above, users will be able to:
- ✅ Access extensions from context menu (right-click photos)
- ✅ Access extensions from Tools menu
- ✅ Enable/disable extensions in Settings
- ✅ Manually reload to discover new extensions
- ✅ See extension progress during execution
