# Extension Execution Fix - Missing Settings Field

## Problem

All extensions were failing with:
```
invalid args `input` for command `execute_extension`: missing field `settings`
```

## Root Cause

The `ExtensionInput` object was missing the required `settings` field when invoking extensions.

## Solution

Added `settings: {}` to the `ExtensionInput` in the `invokeExtension` method.

### Code Change

**File**: `src/stores/extensionStore.ts`

**Before**:
```typescript
const input: ExtensionInput = {
  photos: photos.map(path => ({ 
    path,
    metadata: {
      width: 0,
      height: 0,
      date_created: 0,
    }
  })),
  action,
};
```

**After**:
```typescript
const input: ExtensionInput = {
  photos: photos.map(path => ({ 
    path,
    metadata: {
      width: 0,
      height: 0,
      date_created: 0,
    }
  })),
  action,
  settings: {}, // Required field - empty object for default settings
};
```

## Why This Works

The Rust backend expects the `ExtensionInput` to have a `settings` field. Even if the extension doesn't need custom settings, the field must be present (can be an empty object `{}`).

## Testing

Now when you click an extension action:
1. ✅ Batch Converter → Should work
2. ✅ Photo Collage → Should work
3. ✅ Duplicate Finder → Should work

## Expected Behavior

- Extensions should execute successfully
- Success toast should appear
- Menu should close on success
- If extension fails for other reasons, error toast will show the actual error

---

**Status**: ✅ Fixed - Extensions should now execute correctly
**Date**: 2024
**Impact**: Critical - Core functionality now works
