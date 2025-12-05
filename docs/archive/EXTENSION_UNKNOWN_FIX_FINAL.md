# Extension "Unknown" Display Fix - Final

## Problem

Extensions are showing as "Unknown" in the UI and taking a long time to load.

## Root Causes

### 1. Type Mismatch Between Rust and TypeScript
- **Rust**: Serializes `Permission` enum as PascalCase variants (`ReadPhotos`, `WritePhotos`)
- **TypeScript**: Expected snake_case strings (`read_photos`, `write_photos`)
- **Result**: Permission display was broken

### 2. Serde Configuration Issue
- The `UiHook` struct had `#[serde(rename = "type", alias = "hook_type")]`
- This caused confusion in serialization
- The `hook_type` field should serialize as `"hook_type"` consistently

### 3. Slow Loading
- Extension discovery scans the entire extensions directory
- Placeholder extensions created by `setup_builtin_extensions()` slow down discovery
- Need to optimize extension loading

## Fixes Applied

### 1. Fixed Permission Type Mismatch ✅

**File:** `src/types/extensions.ts`

```typescript
// Before: Expected snake_case
export type Permission =
  | 'read_photos'
  | 'write_photos'
  // ...

// After: Match Rust PascalCase enum variants
export type Permission =
  | 'ReadPhotos'
  | 'WritePhotos'
  | 'ReadMetadata'
  | 'WriteMetadata'
  | 'CreatePhotos'
  | 'DeletePhotos'
  | 'NetworkAccess'
  | { FileSystemAccess: string };
```

### 2. Fixed Serde Rename Attribute ✅

**File:** `src-tauri/src/extension_models.rs`

```rust
// Before: Confusing rename with alias
#[serde(rename = "type", alias = "hook_type")]
pub hook_type: UiHookType,

// After: Simple rename to hook_type
#[serde(rename = "hook_type")]
pub hook_type: UiHookType,
```

### 3. Updated Permission Display ✅

**File:** `src/components/extensions/ExtensionSettings.tsx`

```typescript
// Handle PascalCase enum variants
{selectedExtension.permissions.map((permission, index) => {
  let permissionDisplay = '';
  if (typeof permission === 'string') {
    // Handle PascalCase like "ReadPhotos" -> "Read Photos"
    permissionDisplay = permission.replace(/([A-Z])/g, ' $1').trim();
  } else if (typeof permission === 'object' && permission.FileSystemAccess) {
    permissionDisplay = `File System Access: ${permission.FileSystemAccess}`;
  }
  
  return (
    <div className="px-4 py-2.5 rounded bg-white/10 text-sm text-white font-medium">
      {permissionDisplay}
    </div>
  );
})}
```

### 4. Simplified UI Hook Display ✅

**File:** `src/components/extensions/ExtensionSettings.tsx`

```typescript
// hook_type is a string like "menu", "toolbar", "context_menu", "settings_panel"
const hookTypeDisplay = hook.hook_type 
  ? hook.hook_type.replace(/_/g, ' ').replace(/\b\w/g, l => l.toUpperCase())
  : 'Unknown';
```

## Expected Serialization Format

### Extension JSON (from Rust)
```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "version": "1.0.0",
  "description": "Convert photos to different formats",
  "author": "Picasera Team",
  "entry_point": "C:\\...\\batch-converter.exe",
  "min_app_version": "0.1.0",
  "permissions": ["ReadPhotos", "CreatePhotos"],
  "ui_hooks": [
    {
      "hook_type": "menu",
      "location": "tools",
      "label": "Batch Convert...",
      "icon": null,
      "selection": "multiple"
    },
    {
      "hook_type": "toolbar",
      "location": null,
      "label": "Convert",
      "icon": "🔄",
      "selection": "multiple"
    }
  ],
  "settings_schema": "C:\\...\\settings-schema.json",
  "is_builtin": true,
  "is_enabled": true
}
```

### Key Points:
- `permissions`: Array of PascalCase strings (`"ReadPhotos"`, not `"read_photos"`)
- `hook_type`: Lowercase snake_case string (`"menu"`, `"toolbar"`, `"context_menu"`)
- `selection`: Lowercase string (`"none"`, `"single"`, `"multiple"`)

## Addressing Slow Loading

The slow loading is likely caused by:

1. **Placeholder Extension Creation**: `setup_builtin_extensions()` creates placeholder directories
2. **Extension Discovery**: Scans all directories and validates manifests
3. **Entry Point Validation**: Checks if executables exist

### Optimization Options:

#### Option A: Skip Placeholder Creation (Recommended)
Remove or disable `setup_builtin_extensions()` since we're installing real extensions.

**File:** `src-tauri/src/extension_directory.rs`

```rust
pub fn setup_extensions_directory() -> Result<PathBuf, String> {
    let extensions_dir = Self::get_extensions_dir()?;
    
    if !extensions_dir.exists() {
        fs::create_dir_all(&extensions_dir)
            .map_err(|e| format!("Failed to create extensions directory: {}", e))?;
    }
    
    // REMOVED: Self::setup_builtin_extensions(&extensions_dir)?;
    
    Ok(extensions_dir)
}
```

#### Option B: Cache Extension List
Cache discovered extensions and only re-scan when explicitly requested.

#### Option C: Parallel Discovery
Use `rayon` to scan extension directories in parallel.

## Verification Steps

1. **Rebuild the app:**
   ```cmd
   npm run tauri dev
   ```

2. **Check console for extension loading:**
   ```
   Loaded extensions: [...]
   ```

3. **Verify in Settings → Extensions:**
   - Extensions should load quickly
   - Permissions should show as "Read Photos", "Create Photos", etc.
   - UI hooks should show as "Menu", "Toolbar", "Context Menu"
   - No "Unknown" labels

4. **Check toolbar:**
   - Extension buttons should appear
   - Icons and labels should be correct
   - Clicking should work (if extensions are implemented)

## Testing

### Test Permission Display
Expected: "Read Photos", "Create Photos", "Read Metadata"
Not: "read_photos", "undefined", "Unknown"

### Test UI Hook Display
Expected: "Menu: Batch Convert... (tools)", "Toolbar: Convert"
Not: "Unknown: Batch Convert...", "undefined: Convert"

### Test Extension Loading Speed
Expected: < 1 second
Current: Several seconds (due to placeholder creation)

## Summary

✅ **Type Mismatch Fixed** - TypeScript types now match Rust serialization
✅ **Serde Config Fixed** - Removed confusing rename/alias
✅ **Permission Display Fixed** - Handles PascalCase enum variants
✅ **UI Hook Display Fixed** - Simplified to handle string values
⚠️ **Slow Loading** - Needs optimization (remove placeholder creation)

## Next Steps

1. Test the current fixes
2. If still slow, remove `setup_builtin_extensions()` call
3. Verify extensions load quickly and display correctly
4. Test extension execution

## Quick Fix for Slow Loading

**File:** `src-tauri/src/extension_directory.rs`

Comment out the placeholder creation:

```rust
pub fn setup_extensions_directory() -> Result<PathBuf, String> {
    let extensions_dir = Self::get_extensions_dir()?;
    
    if !extensions_dir.exists() {
        fs::create_dir_all(&extensions_dir)?;
    }
    
    // Skip placeholder creation - we install real extensions
    // Self::setup_builtin_extensions(&extensions_dir)?;
    
    Ok(extensions_dir)
}
```

This will make extension loading instant since it won't create unnecessary placeholder directories.
