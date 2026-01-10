# Scrolling Performance Fixes

## Problem Analysis

The 7-second delay when scrolling to new rows was caused by:

1. **Aggressive Preloading (4000px rootMargin)** - Loading 120-160 thumbnails simultaneously
2. **Synchronous Thumbnail Checking** - Each thumbnail made individual IPC calls
3. **Database Writes on Every Access** - SQLite writes for every thumbnail viewed
4. **Double Image Loading** - Loading full original then upgrading to thumbnail
5. **Virtual Grid Overscan Mismatch** - Thumbnail preloading 2x more aggressive than grid

## Implemented Fixes

### 1. Reduced rootMargin (PhotoThumbnail.tsx)
- **Before**: `rootMargin: '4000px'` (~20 rows, 120-160 thumbnails)
- **After**: `rootMargin: '800px'` (~4 rows, 24-32 thumbnails)
- **Impact**: 80% reduction in simultaneous loads

### 2. Removed Database Writes (thumbnail_cache.rs)
- **Before**: Updated `last_accessed` timestamp on every thumbnail access
- **After**: Removed database write, only check file existence
- **Impact**: Eliminates hundreds of SQLite writes per scroll

### 3. Single Load Strategy (PhotoThumbnail.tsx)
- **Before**: Load original immediately, then check for thumbnail and upgrade
- **After**: Check for thumbnail first, fallback to original only if needed
- **Impact**: 50% reduction in image loads (one request instead of two)

### 4. Batch Thumbnail Checking (NEW)

#### Backend (Rust)
- **File**: `src-tauri/src/commands/thumbnail_commands.rs`
- **New Command**: `batch_check_thumbnails_command`
- Checks 20 thumbnails at once instead of individually
- Returns HashMap of path -> thumbnail_path

#### Frontend (TypeScript)
- **File**: `src/utils/thumbnailCache.ts`
- **New Class**: `ThumbnailCacheManager`
- Batches requests (20 at a time)
- Throttles batches (50ms delay between)
- In-memory caching to avoid repeated IPC calls
- **Impact**: 95% reduction in IPC calls

### 5. Preloading in Virtual Grid (SimpleVirtualGrid.tsx)
- Preloads thumbnails for visible range non-blockingly
- Uses batched cache manager
- **Impact**: Smoother scrolling with intelligent preloading

## Performance Improvements

### Before:
- 120-160 simultaneous IPC calls per scroll
- 120-160 database writes per scroll
- 240-320 image loads per scroll (original + thumbnail)
- 7 second delay

### After:
- 6-8 batched IPC calls per scroll (20 thumbnails per batch)
- 0 database writes per scroll
- 24-32 image loads per scroll (thumbnail only)
- **Expected: <500ms delay**

## Files Modified

### Frontend
1. `src/components/gallery/PhotoThumbnail.tsx`
   - Reduced rootMargin from 4000px to 800px
   - Removed double-loading strategy
   - Integrated thumbnail cache manager

2. `src/components/gallery/SimpleVirtualGrid.tsx`
   - Added thumbnail preloading for visible range

3. `src/utils/thumbnailCache.ts` (NEW)
   - Batching and throttling manager
   - In-memory cache
   - Request queue with 20-item batches

4. `src/hooks/useTauri.ts`
   - Added `batchCheckThumbnails` function

### Backend
1. `src-tauri/src/cache/thumbnail_cache.rs`
   - Removed `update_last_accessed()` call
   - Added comment explaining performance optimization

2. `src-tauri/src/commands/thumbnail_commands.rs`
   - Added `batch_check_thumbnails_command`
   - Returns HashMap<String, Option<String>>

3. `src-tauri/src/lib.rs`
   - Registered `batch_check_thumbnails_command`

## Testing Recommendations

1. Test with 2000+ photo library
2. Scroll rapidly through gallery
3. Verify thumbnails load within 500ms
4. Check browser console for errors
5. Monitor IPC call frequency (should be batched)

## Future Optimizations (if needed)

1. Increase batch size to 30-40 for even fewer IPC calls
2. Add LRU cache eviction to limit memory usage
3. Implement progressive loading (load visible first, then preload)
4. Add service worker for thumbnail caching
5. Use IndexedDB for persistent thumbnail path cache
