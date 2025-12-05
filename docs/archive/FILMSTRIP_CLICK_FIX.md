# Filmstrip Click-Through and Z-Index Fix

## Issues

### Issue 1: Hidden Filmstrip Blocking Clicks
When the filmstrip auto-hides (after 3 seconds of mouse inactivity), it was still blocking clicks on the bottom portion of the photo viewer, even though it was visually hidden.

### Issue 2: Filmstrip Behind Photo
When visible, the filmstrip was rendering behind the photo, making thumbnails that overlapped with the photo unclickable.

## Root Causes

### Cause 1: Pointer Events
The filmstrip was using CSS transforms (`translate-y-full`) to slide down and hide, but the element was still present in the DOM and intercepting pointer events. Even though it was visually off-screen, it was still blocking mouse interactions in its original position.

### Cause 2: Z-Index Stacking
The filmstrip had no explicit z-index, causing it to render at the default stacking level (z-index: 0), which was below the photo's z-index of 2.

## Solutions

### Solution 1: Pointer Events
Added `pointer-events-none` to the filmstrip when it's hidden, allowing clicks to pass through to elements behind it.

### Solution 2: Z-Index Stacking
Added `z-[5]` to the filmstrip to ensure proper stacking order above the photo but below the header.

### Code Changes

**File:** `src/components/viewer/Filmstrip.tsx`

```typescript
// Before
className={`absolute bottom-0 left-0 right-0 ... ${
  visible ? 'translate-y-0 opacity-100' : 'translate-y-full opacity-0'
}`}

// After
className={`absolute bottom-0 left-0 right-0 ... z-[5] ${
  visible ? 'translate-y-0 opacity-100' : 'translate-y-full opacity-0 pointer-events-none'
}`}
```

### Z-Index Hierarchy

The proper stacking order is now:
- **Header:** `z-10` (top layer - controls always accessible)
- **Filmstrip:** `z-[5]` (middle layer - above photo, below header)
- **Photo (current):** `zIndex: 2` (bottom layer)
- **Photo (previous):** `zIndex: 1` (behind current photo during transitions)

## How It Works

- **When visible (`showUI = true`):**
  - Filmstrip slides up (`translate-y-0`)
  - Fully opaque (`opacity-100`)
  - Pointer events enabled (default)
  - Thumbnails are clickable

- **When hidden (`showUI = false`):**
  - Filmstrip slides down (`translate-y-full`)
  - Fully transparent (`opacity-0`)
  - **Pointer events disabled (`pointer-events-none`)** ✨
  - Clicks pass through to photo viewer

## Benefits

1. **Full Photo Interaction** - Entire photo area is now clickable when UI is hidden
2. **No Dead Zones** - Bottom portion of viewer no longer has unresponsive areas
3. **Clickable Thumbnails** - All filmstrip thumbnails are now clickable, even those overlapping the photo
4. **Proper Layering** - UI elements stack correctly with logical hierarchy
5. **Smooth UX** - Filmstrip still animates smoothly when showing/hiding
6. **Proper Auto-Hide** - UI truly gets out of the way when inactive

## Testing

- [X] Filmstrip hides after 3 seconds of inactivity
- [X] Clicks pass through hidden filmstrip to photo
- [X] Filmstrip becomes clickable when visible
- [X] All thumbnails are clickable, including those overlapping photo
- [X] Filmstrip renders above photo (z-index correct)
- [X] Header renders above filmstrip (z-index correct)
- [X] Smooth transition animation maintained
- [X] No TypeScript errors

## Related Behavior

The filmstrip auto-hides along with other UI elements (header, navigation buttons) after 3 seconds of mouse inactivity. Moving the mouse brings everything back. This fix ensures the hidden filmstrip doesn't interfere with photo interaction.

## Conclusion

Two simple fixes that significantly improve the user experience:
1. **Pointer events fix** - Hidden UI doesn't block interactions
2. **Z-index fix** - Visible filmstrip thumbnails are always clickable

The filmstrip now works perfectly in both visible and hidden states, with proper layering and no interaction issues.
