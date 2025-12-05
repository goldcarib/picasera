# Object Detection Feature Temporarily Disabled

## Reason
Object detection is causing severe performance issues and app freezing due to sequential processing. The feature has been temporarily hidden from the UI until proper parallel processing can be implemented.

## What Was Hidden

### 1. Toolbar Icon
**Location**: `src/components/AIToggleButtons.tsx`
- Object detection toggle button (scan icon) is now hidden
- Wrapped in `{false && (...)}` to prevent rendering
- Code remains intact for future re-enabling

### 2. Settings Section
**Location**: `src/components/settings/AIFeaturesTab.tsx`
- ObjectDetectionSection is now hidden from AI tab
- Wrapped in `{false && <ObjectDetectionSection />}` 
- Code remains intact for future re-enabling

## Code Status
✅ **All code is preserved** - Nothing was deleted
- Backend commands still exist
- Worker implementation still exists
- Frontend components still exist
- Database integration still exists

## Re-enabling Instructions

When parallel processing is implemented, simply change:

### In AIToggleButtons.tsx:
```typescript
// Change this:
{false && (
  <button onClick={handleObjectDetectionToggle}>
    ...
  </button>
)}

// To this:
<button onClick={handleObjectDetectionToggle}>
  ...
</button>
```

### In AIFeaturesTab.tsx:
```typescript
// Change this:
{false && <ObjectDetectionSection onToast={onToast} />}

// To this:
<ObjectDetectionSection onToast={onToast} />
```

## Required Fix for Re-enabling

Before re-enabling, implement parallel processing in `src-tauri/src/object_detection_worker.rs`:

```rust
use rayon::prelude::*;

// Replace sequential loop:
for (index, photo) in photos.iter().enumerate() {
    // ...
}

// With parallel processing:
photos.par_iter().enumerate().for_each(|(index, photo)| {
    // ... (with proper thread-safe database access)
});
```

**Key requirements**:
1. Thread-safe database access (use `Arc<Mutex<>>` or similar)
2. Proper synchronization for progress updates
3. Rate limiting to prevent system overload
4. Testing with large photo libraries

## Alternative Approaches

If parallel processing is too complex, consider:
1. **Background service**: Run at very low priority
2. **Adaptive batching**: Adjust batch size based on system load
3. **Idle detection**: Only process during idle time
4. **User-controlled batching**: Let users process N photos at a time

## User Impact

**Before**: Users could click object detection icon → app freezes
**After**: Icon is hidden → users can't trigger the freeze
**Future**: Parallel processing implemented → feature re-enabled

## Related Files

**Backend**:
- `src-tauri/src/commands/object_commands.rs` - Commands (intact)
- `src-tauri/src/object_detection_worker.rs` - Worker (intact, needs parallel fix)
- `src-tauri/src/object_detector.rs` - Detector (intact)
- `src-tauri/src/object_database.rs` - Database (intact)

**Frontend**:
- `src/components/AIToggleButtons.tsx` - Icon hidden
- `src/components/settings/AIFeaturesTab.tsx` - Section hidden
- `src/components/settings/ObjectDetectionSection.tsx` - Component intact
- `src/hooks/useTauri.ts` - Hooks intact

## Notes

- Face detection remains enabled (it has better performance characteristics)
- All other AI features continue to work normally
- This is a temporary measure to prevent user frustration
- The feature will be re-enabled once performance issues are resolved
