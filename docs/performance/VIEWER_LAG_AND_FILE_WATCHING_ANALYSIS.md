# Viewer Lag and File Watching Analysis

## Issue 1: Photo Viewer Lag

### Problem
Clicking a photo to view it in fullscreen has noticeable lag (~200-500ms).

### Root Causes Identified

1. **Async Fullscreen Check (Line 486-520)**
   ```typescript
   useEffect(() => {
     const checkFullscreen = async () => {
       const appWindow = getCurrentWindow();
       const fullscreen = await appWindow.isFullscreen();  // ← IPC call!
       setIsFullscreen(fullscreen);
     };
     checkFullscreen();
   }, []);
   ```
   - Makes IPC call to Tauri on every viewer mount
   - Blocks rendering until fullscreen state is known
   - Adds 50-100ms latency

2. **Fullscreen Polling (Line 503-518)**
   ```typescript
   const pollInterval = setInterval(async () => {
     const fullscreen = await appWindow.isFullscreen();  // ← Every second!
     setIsFullscreen(fullscreen);
   }, 1000);
   ```
   - Polls fullscreen state every second
   - Unnecessary for most use cases
   - Adds overhead

3. **Component Mount Overhead**
   - FullscreenViewer is a large component with many features
   - Multiple useEffect hooks run on mount
   - State initialization for zoom, pan, crop, filters, etc.

4. **Image Loading**
   - `convertFileSrc()` called immediately
   - No preloading of next/previous images
   - Browser must decode full-resolution image

### Recommended Fixes

#### Fix 1: Defer Fullscreen Check
```typescript
useEffect(() => {
  // Don't block rendering - check fullscreen after mount
  const timer = setTimeout(async () => {
    try {
      const appWindow = getCurrentWindow();
      const fullscreen = await appWindow.isFullscreen();
      setIsFullscreen(fullscreen);
    } catch (error) {
      console.error('Failed to check fullscreen state:', error);
    }
  }, 0);  // Run after render
  
  return () => clearTimeout(timer);
}, []);
```

#### Fix 2: Remove Polling, Use Event Listener
```typescript
useEffect(() => {
  const appWindow = getCurrentWindow();
  
  // Listen for fullscreen changes instead of polling
  const unlisten = appWindow.onFocusChanged(async () => {
    const fullscreen = await appWindow.isFullscreen();
    setIsFullscreen(fullscreen);
  });
  
  return () => {
    unlisten.then(fn => fn());
  };
}, []);
```

#### Fix 3: Preload Images
```typescript
// In GalleryView, preload next/previous images when viewer opens
useEffect(() => {
  if (currentPhotoIndex !== null) {
    // Preload next image
    if (currentPhotoIndex < filteredPhotos.length - 1) {
      const nextImg = new Image();
      nextImg.src = convertFileSrc(filteredPhotos[currentPhotoIndex + 1].path);
    }
    // Preload previous image
    if (currentPhotoIndex > 0) {
      const prevImg = new Image();
      prevImg.src = convertFileSrc(filteredPhotos[currentPhotoIndex - 1].path);
    }
  }
}, [currentPhotoIndex, filteredPhotos]);
```

#### Fix 4: Use Thumbnails for Initial Display
```typescript
// Show thumbnail immediately, then swap to full res
const [imageUrl, setImageUrl] = useState<string>(fullResUrl);

useEffect(() => {
  const loadImages = async () => {
    try {
      // Try to get cached thumbnail
      const thumbnailPath = await invoke<string | null>('get_cached_thumbnail_command', { 
        photoPath: photo.path 
      });
      
      if (thumbnailPath) {
        // Use thumbnail immediately
        const thumbnailUrl = convertFileSrc(thumbnailPath);
        setImageUrl(thumbnailUrl);
        
        // Load full-res in background
        const img = new Image();
        img.onload = () => setImageUrl(fullResUrl);
        img.src = fullResUrl;
      } else {
        // No thumbnail, use full-res directly
        setImageUrl(fullResUrl);
      }
    } catch (error) {
      // Fallback to full-res
      setImageUrl(fullResUrl);
    }
  };
  
  loadImages();
}, [photo.path, fullResUrl]);
```

### Implementation Status

✅ **Fix 1 Complete**: Fullscreen check deferred, polling removed (FullscreenViewer.tsx)
✅ **Fix 3 Complete**: Image preloading implemented (GalleryView.tsx)
✅ **Fix 4 Complete**: Thumbnail-first loading implemented (FullscreenViewer.tsx)

### Expected Improvement
- **Before**: 200-500ms lag
- **After**: <50ms lag (instant feel)

---

## Issue 2: File System Watching

### Current State
**No file system watching is implemented.** Changes to the photo folder are not detected.

### Impact
- New photos added to folder don't appear
- Deleted photos still show in gallery
- Renamed photos cause errors
- User must manually re-scan

### Recommended Implementation

#### Option 1: Tauri File System Watcher (Recommended)

**Backend (Rust):**
```rust
use notify::{Watcher, RecursiveMode, Event};
use std::sync::mpsc::channel;

pub struct FileWatcher {
    watcher: RecommendedWatcher,
    watched_path: PathBuf,
}

impl FileWatcher {
    pub fn new(path: PathBuf, window: Window) -> Result<Self, String> {
        let (tx, rx) = channel();
        
        let mut watcher = notify::recommended_watcher(move |res: Result<Event, _>| {
            if let Ok(event) = res {
                // Emit event to frontend
                let _ = window.emit("fs-change", event);
            }
        }).map_err(|e| format!("Failed to create watcher: {}", e))?;
        
        watcher.watch(&path, RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch path: {}", e))?;
        
        Ok(Self { watcher, watched_path: path })
    }
}

#[tauri::command]
pub fn start_file_watcher(path: String, window: Window) -> Result<(), String> {
    let watcher = FileWatcher::new(PathBuf::from(path), window)?;
    // Store watcher in app state
    Ok(())
}
```

**Frontend (TypeScript):**
```typescript
useEffect(() => {
  const setupWatcher = async () => {
    // Start watching the photo directory
    await invoke('start_file_watcher', { path: photoDirectory });
    
    // Listen for file system changes
    const unlisten = await listen('fs-change', (event: any) => {
      const { kind, paths } = event.payload;
      
      if (kind === 'create') {
        // New photo added - index it
        paths.forEach(async (path: string) => {
          if (isImageFile(path)) {
            const photo = await invoke('index_single_photo_command', { path });
            addPhoto(photo);
          }
        });
      } else if (kind === 'remove') {
        // Photo deleted - remove from gallery
        paths.forEach((path: string) => {
          removePhoto(path);
        });
      } else if (kind === 'modify') {
        // Photo modified - re-index
        paths.forEach(async (path: string) => {
          const photo = await invoke('index_single_photo_command', { path });
          updatePhoto(photo);
        });
      }
    });
    
    return unlisten;
  };
  
  setupWatcher();
}, [photoDirectory]);
```

#### Option 2: Periodic Polling (Simpler, Less Efficient)

```typescript
useEffect(() => {
  // Poll for changes every 30 seconds
  const interval = setInterval(async () => {
    // NOTE: scan_directory_command has been replaced by streaming scan commands
    const currentPhotos = await invoke('scan_directory_with_albums_command', { 
      path: photoDirectory 
    }).then(result => result.photos);
    
    // Compare with existing photos
    const newPhotos = currentPhotos.filter(p => 
      !photos.some(existing => existing.path === p.path)
    );
    
    const deletedPhotos = photos.filter(p =>
      !currentPhotos.some(current => current.path === p.path)
    );
    
    if (newPhotos.length > 0 || deletedPhotos.length > 0) {
      setPhotos(currentPhotos);
      showToast(`${newPhotos.length} added, ${deletedPhotos.length} removed`);
    }
  }, 30000);  // 30 seconds
  
  return () => clearInterval(interval);
}, [photoDirectory, photos]);
```

### Recommended Approach

**Use Option 1 (File System Watcher)** because:
- Real-time updates (no delay)
- More efficient (event-driven vs polling)
- Better user experience
- Industry standard approach

**Implementation Steps:**
1. Add `notify` crate to `Cargo.toml`
2. Create `file_watcher.rs` module
3. Add Tauri commands for start/stop watching
4. Add frontend listener for fs-change events
5. Handle create/delete/modify events appropriately

### Dependencies Required

**Cargo.toml:**
```toml
[dependencies]
notify = "6.1"
```

### User Experience Improvements

With file watching:
- ✅ Drag photos into folder → Instantly appear in gallery
- ✅ Delete photos in file explorer → Instantly removed from gallery
- ✅ Edit photos externally → Thumbnails auto-refresh
- ✅ No manual re-scan needed
- ✅ Always in sync with file system

---

## Priority Recommendations

### High Priority (Implement Now)
1. **Fix viewer lag** - Defer fullscreen check, remove polling
2. **Preload images** - Load next/previous when viewer opens

### Medium Priority (Next Sprint)
3. **File system watching** - Implement notify-based watcher
4. **Lazy load heavy features** - Defer crop/filter initialization

### Low Priority (Future)
5. **Optimize component mount** - Code split large components
6. **Image decode optimization** - Use Web Workers for decoding

---

## Testing Plan

### Viewer Lag Testing
1. Click photo in gallery
2. Measure time to viewer appearing
3. Target: <50ms (instant feel)

### File Watching Testing
1. Add photo to watched folder
2. Verify appears in gallery within 1 second
3. Delete photo from folder
4. Verify removed from gallery within 1 second
5. Edit photo externally
6. Verify thumbnail refreshes

---

## Estimated Impact

### Viewer Lag Fix
- **Development Time**: 2-3 hours
- **Performance Gain**: 75-80% faster (200-500ms → <50ms)
- **User Experience**: Feels instant

### File System Watching
- **Development Time**: 4-6 hours
- **User Experience**: Dramatically better (no manual re-scans)
- **Reliability**: Always in sync with file system
