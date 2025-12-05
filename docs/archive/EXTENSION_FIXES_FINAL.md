# Extension Toolbar Fixes - Final

## Issues Fixed

### 1. ✅ Console Spam
**Problem**: Console was logging thousands of times per second
**Cause**: Debug logging in render function
**Fix**: Moved logging to useEffect that only triggers when menu opens

### 2. ✅ Duplicate Actions
**Problem**: Each extension showing 3 copies of same action (menu, toolbar, context_menu)
**Cause**: Showing all ui_hooks without deduplication
**Fix**: Filter to show only "toolbar" type hooks, with fallback to first unique label

### 3. ⚠️ Actions Not Working
**Problem**: Clicking actions shows "Unknown error"
**Cause**: Need to investigate - added better error logging
**Fix**: Enhanced error logging to show full error details

---

## Changes Made

### ExtensionToolbarButton.tsx

**Console Spam Fix**:
```typescript
// Before: Logged on every render
console.log(`🧩 ExtensionToolbarButton...`);

// After: Only logs when menu opens
React.useEffect(() => {
  if (isOpen) {
    console.log(`🧩 ExtensionToolbarButton...`);
  }
}, [isOpen, ...]);
```

**Better Error Logging**:
```typescript
console.error(`❌ ${extensionName} failed:`, {
  error,
  errorType: typeof error,
  errorMessage,
  extensionId,
  action,
  photoCount: photos.length
});
```

### ExtensionMenu.tsx

**Duplicate Actions Fix**:
```typescript
// Show only toolbar hooks to avoid duplicates
const hooks = extension.ui_hooks?.filter(h => h.hook_type === 'toolbar') || [];

// Fallback: if no toolbar hooks, show first hook of each unique label
const displayHooks = hooks.length > 0 ? hooks : 
  extension.ui_hooks?.filter((h, i, arr) => 
    arr.findIndex(x => x.label === h.label) === i
  ).slice(0, 1) || [];
```

---

## Expected Behavior Now

### Menu Display
Each extension should show **one action**:
- ✅ Batch Converter → "Convert"
- ✅ Photo Collage → "Collage"  
- ✅ Duplicate Finder → "Find Duplicates"

### Console Output
Only logs when you **open the menu**:
```
🧩 ExtensionToolbarButton (gallery): {
  totalExtensions: 3,
  enabledExtensions: 3,
  extensions: [...]
}
```

### Error Handling
When action fails, shows detailed error:
```
❌ Batch Converter failed: {
  error: {...},
  errorType: "string",
  errorMessage: "...",
  extensionId: "com.picasera.batch-converter",
  action: "Convert",
  photoCount: 2
}
```

---

## Next Steps for "Unknown Error"

The extensions are failing with "Unknown error". This could be:

1. **Extension executables missing**: The `.exe` files might not exist
2. **Extension not initialized**: Backend might not have loaded extensions properly
3. **Invalid input format**: The photo paths or action format might be wrong
4. **Backend error**: Rust extension system might be returning generic error

### To Debug:
1. Check browser console for the detailed error object
2. Check if extension `.exe` files exist in `extensions/` folders
3. Verify backend is receiving the invoke call
4. Check Rust console/logs for backend errors

### Quick Test:
Try running this in browser console:
```javascript
const { useExtensionStore } = await import('./stores/extensionStore');
const store = useExtensionStore.getState();
console.log('Extensions:', store.extensions);
await store.invokeExtension('com.picasera.duplicate-finder', 'Find Duplicates', []);
```

---

## Files Modified

1. `src/components/extensions/ExtensionToolbarButton.tsx`
   - Moved debug logging to useEffect
   - Enhanced error logging
   - Fixed variable scope issue

2. `src/components/extensions/ExtensionMenu.tsx`
   - Filter to show only toolbar hooks
   - Fallback for extensions without toolbar hooks
   - Deduplicate by label

---

**Status**: 
- ✅ Console spam fixed
- ✅ Duplicate actions fixed
- ⚠️ Extension execution needs investigation
