# Extension Hook Type Field Name Fix ✅

## Problem

Extensions were showing "Unknown" for their UI hook types in the Settings panel, and the extension system wasn't properly recognizing hook types.

## Root Cause

**Field name mismatch between Rust serialization and TypeScript interface:**

### Rust Side (extension_models.rs)
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiHook {
    #[serde(rename = "type", alias = "hook_type")]  // Serializes as "type"
    pub hook_type: UiHookType,
    // ...
}
```

The `#[serde(rename = "type")]` attribute means:
- **Reading JSON** (manifest.json): Accepts both `"type"` and `"hook_type"` (via alias)
- **Writing JSON** (to frontend): Always uses `"type"` as the field name

### TypeScript Side (extensions.ts) - BEFORE
```typescript
export interface UiHook {
  hook_type: 'menu' | 'toolbar' | 'context_menu' | 'settings_panel';  // ❌ Wrong!
  // ...
}
```

### Actual JSON Being Sent
```json
{
  "type": "context_menu",  // ← Field is "type", not "hook_type"
  "label": "Convert Selected..."
}
```

## Solution

Updated TypeScript interface to match the actual JSON structure:

### TypeScript Side (extensions.ts) - AFTER
```typescript
export interface UiHook {
  type: 'menu' | 'toolbar' | 'context_menu' | 'settings_panel';  // ✅ Correct!
  // ...
}
```

## Files Modified

### 1. Type Definition
- **src/types/extensions.ts**
  - Changed `hook_type` → `type` in `UiHook` interface

### 2. Components
- **src/components/extensions/ExtensionSettings.tsx**
  - Changed `hook.hook_type` → `hook.type`
  - Simplified display logic (removed complex type checking)

- **src/components/extensions/ExtensionToolbarButtons.tsx**
  - Changed `h.hook_type === 'toolbar'` → `h.type === 'toolbar'` (2 occurrences)

- **src/components/extensions/ExtensionContextMenu.tsx**
  - Changed `h.hook_type === 'context_menu'` → `h.type === 'context_menu'` (2 occurrences)

- **src/components/extensions/ExtensionMenuItems.tsx**
  - Changed `h.hook_type === 'menu'` → `h.type === 'menu'`

### 3. Store
- **src/stores/extensionStore.ts**
  - Simplified `getExtensionsByHookType` logic
  - Changed from complex type checking to simple: `hook.type === hookType`

## Testing

✅ All TypeScript files compile without errors
✅ No diagnostics found in any modified files

## Expected Behavior After Fix

### Settings Panel
- Extensions now show correct hook types:
  - "Context Menu" (instead of "Unknown")
  - "Toolbar" (instead of "Unknown")
  - "Menu" (instead of "Unknown")

### Extension Integration
- Context menu extensions appear when right-clicking photos
- Toolbar extensions appear in the header toolbar
- Menu extensions appear in the Tools menu

## Why This Happened

The Rust code was designed to accept both field names when **reading** manifests (for flexibility), but always uses `"type"` when **writing** JSON to the frontend. The TypeScript interface was written to match the manifest format (`hook_type`) instead of the serialized format (`type`).

## Lesson Learned

When working with Rust serde serialization:
1. Check both `rename` and `alias` attributes
2. Remember that `rename` affects **serialization** (writing), while `alias` only affects **deserialization** (reading)
3. TypeScript interfaces should match the **serialized** format, not the source format

## Next Steps

1. Restart the app: `npm run tauri dev`
2. Open Settings → Extensions
3. Verify hook types display correctly
4. Test extension execution from context menu and toolbar
