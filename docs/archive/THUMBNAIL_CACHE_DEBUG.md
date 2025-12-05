# Thumbnail Cache Debugging Guide

## Issue

Thumbnails taking forever to load on first view, and seemingly regenerating each time the app opens.

## Cache Location

**Windows:**
```
C:\Users\<username>\AppData\Local\picasero\thumbnails\
├── metadata.json
└── *.webp files
```

**Check if cache exists:**
1. Open File Explorer
2. Type in address bar: `%LOCALAPPDATA%\picasero\thumbnails`
3. Check if `.webp` files exist
4. Check `metadata.json` file

## Debugging Steps

### 1. Verify Cache is Working

Open browser console (F12) and check for these logs:
```
Loading cached index...
Loaded X photos from cache
Starting batch thumbnail generation...
Thumbnail generation complete. X succeeded, Y failed
```

### 2. Check Thumbnail Generation Speed

**Expected speed:**
- JPEG (5MB): ~100-200ms per thumbnail
- RAW (20MB): ~500ms-1s per thumbnail
- With 8 CPU cores: ~8 thumbnails per second

**For 100 photos:**
- All JPEGs: ~12-15 seconds
- Mix of RAW/JPEG: ~30-60 seconds

### 3. Verify Thumbnails Persist

1. Scan a directory (wait for thumbnails to generate)
2. Close the app
3. Reopen the app
4. Thumbnails should load instantly (from cache)

If thumbnails regenerate, cache isn't persisting!

## Common Issues

### Issue 1: Cache Directory Not Created

**Symptom:** Thumbnails regenerate every time
**Solution:** Check if directory exists and has write permissions

### Issue 2: Metadata Not Saving

**Symptom:** Thumbnails exist but aren't recognized
**Solution:** Check `metadata.json` file exists and is valid JSON

### Issue 3: Cache Key Mismatch

**Symptom:** Thumbnails regenerate even though files exist
**Cause:** Cache key includes file modification time
**Solution:** If you modify photos, thumbnails regenerate (this is correct behavior)

### Issue 4: Slow Generation

**Symptom:** Takes minutes to generate thumbnails
**Possible causes:**
- Large RAW files
- Slow disk I/O
- Single-threaded bottleneck
- Too many photos

## Quick Fixes

### Fix 1: Check Cache Stats

Add this to your code temporarily:
```typescript
const { getCacheStats } = useTauri();
const stats = await getCacheStats();
console.log('Cache stats:', stats);
// Should show: thumbnail_count, total_size_mb, cache_dir
```

### Fix 2: Verify Parallel Generation

Check CPU usage during generation:
- Should use 80-100% of all cores
- If only using 1 core, parallel processing isn't working

### Fix 3: Test with Small Set

Try with just 10 photos first:
- Should complete in 1-2 seconds
- If slow, there's a fundamental issue

## Expected Behavior

### First Time (No Cache)
```
1. Scan directory (1-5 seconds)
2. Show placeholders immediately
3. Generate thumbnails in background (10-60 seconds depending on count)
4. Thumbnails appear as generated (1-10 seconds for first batch)
5. All thumbnails loaded within 60 seconds
```

### Subsequent Times (With Cache)
```
1. Load index from disk (instant)
2. Load thumbnails from cache (instant)
3. No generation needed
4. All photos visible immediately
```

## Performance Expectations

| Photo Count | First Load | Cached Load |
|-------------|------------|-------------|
| 100 photos  | 10-15s     | Instant     |
| 500 photos  | 30-45s     | Instant     |
| 1000 photos | 60-90s     | Instant     |
| 5000 photos | 5-10 min   | 1-2s        |

## Troubleshooting Commands

### Check Cache Directory
```powershell
# Windows PowerShell
cd $env:LOCALAPPDATA\picasero\thumbnails
ls
Get-Content metadata.json | ConvertFrom-Json
```

### Check Cache Size
```powershell
# Get total size of thumbnails
(Get-ChildItem -Recurse | Measure-Object -Property Length -Sum).Sum / 1MB
```

### Clear Cache (if corrupted)
```powershell
# Delete entire cache
Remove-Item -Recurse -Force $env:LOCALAPPDATA\picasero\thumbnails
```

## Solution Recommendations

Based on your symptoms ("taking forever, not a single thumbnail"):

### Likely Cause: Sequential Bottleneck

The batch generation might be hitting a lock or sequential operation.

### Immediate Fix

Try reducing the batch size to prioritize visible photos:

```typescript
// Generate thumbnails for first 20 photos immediately
const visiblePaths = newPhotos.slice(0, 20).map(p => p.path);
await batchGenerateThumbnails(visiblePaths, (progress) => {
  console.log(`Priority batch: ${progress.completed}/${progress.total}`);
});

// Then generate rest in background
const remainingPaths = newPhotos.slice(20).map(p => p.path);
batchGenerateThumbnails(remainingPaths, (progress) => {
  setThumbnailProgress(progress);
});
```

### Long-term Fix

Implement progressive generation:
1. Generate thumbnails for visible photos first
2. Generate rest in background
3. Update UI as thumbnails become available

## Next Steps

1. Check cache directory exists
2. Verify metadata.json is being created
3. Test with small photo set (10 photos)
4. Check CPU usage during generation
5. Add logging to see where time is spent
