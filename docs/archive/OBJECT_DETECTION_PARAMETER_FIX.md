# Object Detection Parameter Fix - COMPLETE

## Issue

When clicking the object detection icon, the following error occurred:
```
Object detection error: Error: Start object detection batch failed: 
invalid args `photos` for command `start_object_detection_batch`: 
command start_object_detection_batch missing required key photos
```

## Root Cause

The frontend was passing `photoPaths` (array of strings) to the Tauri command, but the Rust backend expected `photos` (array of Photo objects).

**Frontend (incorrect):**
```typescript
await invoke('start_object_detection_batch', { photoPaths });
```

**Backend (expected):**
```rust
pub async fn start_object_detection_batch(
    photos: Vec<Photo>,  // Expects full Photo objects
    app_handle: AppHandle,
    state: State<'_, ObjectDetectionWorkerState>,
) -> Result<(), String>
```

## Solution

Updated the frontend to pass full Photo objects instead of just photo paths.

### Changes Made

#### 1. useTauri Hook (`src/hooks/useTauri.ts`)

**Before:**
```typescript
startObjectDetectionBatch: async (photoPaths: string[]): Promise<void> => {
  try {
    await invoke('start_object_detection_batch', { photoPaths });
  } catch (error) {
    handleError('Start object detection batch', error);
  }
},
```

**After:**
```typescript
startObjectDetectionBatch: async (photos: Photo[]): Promise<void> => {
  try {
    await invoke('start_object_detection_batch', { photos });
  } catch (error) {
    handleError('Start object detection batch', error);
  }
},
```

#### 2. AIToggleButtons Component (`src/components/AIToggleButtons.tsx`)

**Before:**
```typescript
const photoPaths = photos.map(p => p.path);
await startObjectDetectionBatch(photoPaths);
```

**After:**
```typescript
await startObjectDetectionBatch(photos);
```

## Why Full Photo Objects?

The object detection worker needs full Photo objects because:
1. It needs to access photo metadata (dimensions, EXIF data, etc.)
2. It needs to update the photo index with detection results
3. It provides better context for detection processing

## Testing

✅ Code compiles without errors  
✅ TypeScript types are correct  
✅ Parameter names match between frontend and backend  
✅ Both invocation sites updated (toggle and post-download)

## Files Modified

- `src/hooks/useTauri.ts`: Changed parameter type from `string[]` to `Photo[]`
- `src/components/AIToggleButtons.tsx`: Removed path mapping, pass full photos array

The object detection feature should now work correctly when clicking the toggle button!
