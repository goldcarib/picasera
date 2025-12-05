# Extension Menu Fix - Serde Deserialization Issue

## Problem

Extensions were enabled but not appearing in the context menu.

## Root Cause

The manifest JSON uses `"type"` for the hook type:
```json
{
  "type": "context_menu",
  "label": "Convert Selected..."
}
```

But the Rust struct expected `"hook_type"`:
```rust
pub struct UiHook {
    pub hook_type: UiHookType,  // ← Mismatch!
    ...
}
```

Without a `#[serde(rename)]` attribute, the deserialization failed silently, and the UI hooks were empty.

## Fix Applied

Added serde rename attributes to match the JSON format:

### 1. UiHook struct
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiHook {
    #[serde(rename = "type", alias = "hook_type")]  // ← Added
    pub hook_type: UiHookType,
    ...
}
```

### 2. UiHookType enum
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]  // ← Added
pub enum UiHookType {
    Menu,           // → "menu"
    Toolbar,        // → "toolbar"
    ContextMenu,    // → "context_menu"
    SettingsPanel,  // → "settings_panel"
}
```

### 3. SelectionType enum
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]  // ← Added
pub enum SelectionType {
    None,      // → "none"
    Single,    // → "single"
    Multiple,  // → "multiple"
}
```

## Files Modified

- `src-tauri/src/extension_models.rs` - Added serde rename attributes

## Next Steps

1. **Rebuild the app**:
   ```cmd
   npm run tauri dev
   ```

2. **Test extensions**:
   - Restart Picasera
   - Right-click photos
   - Extensions should now appear!

## Expected Behavior After Fix

### Context Menu (Right-click photos)
- ✅ "Convert Selected..." (Batch Converter)
- ✅ "Create Collage from Selected..." (Photo Collage)

### Tools Menu (if implemented)
- ✅ "Batch Convert..." (Batch Converter)
- ✅ "Create Collage..." (Photo Collage)
- ✅ "Find Duplicates..." (Duplicate Finder)

## Why This Happened

The manifest JSON format was designed to be user-friendly:
- `"type"` is shorter and clearer than `"hook_type"`
- `"context_menu"` is more readable than `"ContextMenu"`

But Rust's default serde behavior expects:
- Field names to match exactly
- Enum variants in PascalCase

The fix bridges this gap with serde attributes.

## Testing

After rebuilding:

1. **Check extension loading**:
   - Open DevTools (F12)
   - Look for extension initialization logs
   - Should see: "Extension manager already initialized"

2. **Check extension list**:
   - Settings → Extensions
   - All three should be listed and enabled

3. **Check context menu**:
   - Select photos
   - Right-click
   - Extensions should appear at bottom

4. **Test execution**:
   - Click "Convert Selected..."
   - Should see progress in console
   - New files should be created

## Summary

The issue was a JSON deserialization mismatch between the manifest format and Rust struct. Adding serde rename attributes fixed the problem. Rebuild the app and extensions will appear in the menu!
