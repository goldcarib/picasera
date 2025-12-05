# Tag Input Field Fix - Complete Solution

## Issue

When typing in the tag input field in the TagEditorDialog, the text was being automatically cleared while typing, making it impossible to add tags.

## Root Causes Identified

### 1. onBlur Handler (Initial Issue - Fixed)
The `onBlur` event handler was calling `addTagsFromInput()` which clears the input field.

### 2. useEffect Dependency on currentTags (Main Issue - Fixed)
The initialization `useEffect` had `currentTags` in its dependency array:
```typescript
useEffect(() => {
  if (isOpen) {
    setInputValue(''); // This was clearing the input!
  }
}, [isOpen, currentTags]); // ❌ currentTags changing triggered reset
```

Every time `currentTags` changed, it would reset `inputValue` to empty string.

### 3. Unstable debouncedSearch Callback (Performance Issue - Fixed)
The `debouncedSearch` callback depended on `tags`, causing it to be recreated every time tags changed.

## Solutions Applied

### Fix 1: Removed onBlur Handler ✅
```typescript
<input
  // onBlur removed - tags only added on Enter/comma
  onChange={(e) => setInputValue(e.target.value)}
  onKeyDown={handleInputKeyDown}
/>
```

### Fix 2: Fixed useEffect Dependencies ✅
```typescript
useEffect(() => {
  if (isOpen) {
    setTags(currentTags.map(t => ({ name: t.name, category: t.category })));
    setInputValue('');
    // ... reset other state
  }
}, [isOpen]); // ✅ Only reset when dialog opens, not when currentTags changes
```

### Fix 3: Stabilized debouncedSearch Callback ✅
```typescript
// Pass tags as parameter instead of using from closure
const debouncedSearch = useCallback(async (query: string, currentTags: {...}[]) => {
  const existingTagNames = currentTags.map(t => t.name.toLowerCase());
  // ... filter logic
}, [searchTags]); // ✅ Stable callback, only depends on searchTags

// Call with current tags
useEffect(() => {
  debounceTimerRef.current = setTimeout(() => {
    debouncedSearch(inputValue, tags);
  }, 300);
}, [inputValue, tags, debouncedSearch]);
```

## Testing Checklist

✅ Can type freely in the tag input field without interruption  
✅ Text persists even when tags are added/removed  
✅ Tags are added when pressing Enter  
✅ Tags are added when pressing comma  
✅ Autocomplete suggestions work correctly  
✅ Selecting a suggestion adds the tag and clears the input  
✅ Dialog can be opened multiple times without issues  

## Impact

This comprehensive fix resolves all issues preventing users from adding tags to photos. The tag editor dialog now works reliably, enabling:
1. Smooth typing experience without interruptions
2. Multiple tags separated by commas
3. Autocomplete suggestions
4. Category assignment

**Task 11: Integrate tags into search functionality** can now be fully tested.
