# Quick Fix Instructions

## Immediate Actions

### 1. Check Browser Console (F12)

Look for these logs to understand what's happening:
```
Starting batch thumbnail generation for X photos...
Thumbnail progress: 1/X (0.5s) - photo.jpg
Thumbnail progress: 2/X (1.0s) - photo2.jpg
...
```

**What to look for:**
- Is progress updating? (If yes, it's working but slow)
- How fast is each photo? (Should be <1 second per photo)
- Are there errors?

### 2. Check Cache Directory

**Windows:** Open File Explorer and paste this in the address bar:
```
%LOCALAPPDATA%\picasero\thumbnails
```

**Check:**
- Does the folder exist?
- Are there `.webp` files?
- Is there a `metadata.json` file?
- How many files vs how many photos?

### 3. Test with Small Set

Try scanning a folder with just 10-20 photos first to verify it works.

## Likely Issues & Solutions

### Issue A: Metadata Lock (Most Likely)

**Symptom:** First few thumbnails generate, then it stalls

**Cause:** Metadata file is being locked/saved after each thumbnail

**Fix:** I need to update the code to batch metadata saves

### Issue B: Cache Not Persisting

**Symptom:** Thumbnails regenerate every time you open the app

**Check:** Look in cache directory - are files there?

**If NO files:** Permission issue or wrong directory
**If files exist:** Cache key mismatch or metadata not loading

### Issue C: Sequential Generation

**Symptom:** Only 1 thumbnail generates at a time (very slow)

**Check:** CPU usage - should be 80-100% across all cores

**If low CPU:** Parallel processing isn't working

## Temporary Workaround

While I investigate, you can:

1. **Scan smaller folders** - Test with 50-100 photos max
2. **Wait it out once** - First generation is slow, but should cache
3. **Check if cached** - Close and reopen app, should be instant second time

## What I Need to Know

Please check and tell me:

1. **Console logs** - What does the progress show?
   - Is it updating?
   - How fast (photos per second)?
   - Any errors?

2. **Cache directory** - Does it exist and have files?
   - Path: `%LOCALAPPDATA%\picasero\thumbnails`
   - How many `.webp` files?

3. **Second open** - After waiting for generation:
   - Close app
   - Reopen app
   - Are thumbnails instant or regenerating?

4. **Photo types** - What format are your photos?
   - All JPEG?
   - Mix of RAW and JPEG?
   - File sizes?

This will help me identify the exact bottleneck!

## Expected vs Actual

**Expected (100 JPEGs):**
- Start generation
- Progress: 10/100 (1s)
- Progress: 20/100 (2s)
- Progress: 100/100 (10s)
- Complete in 10-15 seconds

**If you're seeing:**
- Progress: 1/100 (5s)
- Progress: 2/100 (15s)
- Progress: 3/100 (30s)
- = Something is very wrong!

## Quick Test

Try this in browser console after scanning:
```javascript
// This will show if cache is working
const stats = await window.__TAURI__.invoke('get_cache_stats_command');
console.log('Cache stats:', stats);
```

Should show:
```
{
  thumbnail_count: X,
  total_size_mb: Y,
  cache_dir: "C:\\Users\\...\\picasero\\thumbnails"
}
```
