# Tag Input Field Fix

## Issue

When typing in the tag input field in the TagEditorDialog, the text was being automatically cleared/backspaced as fast as you could type.

## Root Cause

The `onBlur` event handler on the input field was calling `addTagsFromInput()` which:
1. Processes the input text
2. Adds tags to the list
3. **Clears the input field** with `setInputValue('')`

The `onBlur` event was firing unexpectedly while typing, causing the input to be cleared immediately.

## Solution

**Removed the `onBlur` handler** from the input field. Tags are now only added when the user explicitly:
- Presses **Enter**
- Presses **comma (,)**
- Selects a suggestion from the autocomplete dropdown

## Code Change

```typescript
// Before (caused the issue):
<input
  onBlur={() => {
    setTimeout(() => {
      if (!suggestionsRef.current?.contains(document.activeElement)) {
        addTagsFromInput();
      }
    }, 200);
  }}
  // ... other props
/>

// After (fixed):
<input
  // onBlur removed - tags only added on explicit user action
  // ... other props
/>
```

## Testing

✅ Can now type freely in the tag input field  
✅ Text is not cleared while typing  
✅ Tags are added when pressing Enter  
✅ Tags are added when pressing comma  
✅ Autocomplete suggestions still work  
✅ Selecting a suggestion adds the tag and clears the input  

## Impact

This fix resolves the blocking issue that pre
vented users from adding tags to photos. The tag editor dialog now works as expected, allowing users to:
1. Type tag names freely
2. Add multiple tags separated by commas
3. Use autocomplete suggestions
4. Assign categories to tags

This enables full testing of **Task 11: Integrate tags into search functionality**.
