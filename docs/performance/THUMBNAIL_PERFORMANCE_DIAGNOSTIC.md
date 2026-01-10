# Thumbnail Performance Diagnostic Guide

## Current Architecture

### Flow When Opening Viewer
```
User clicks photo
    ↓
FullscreenViewer mounts
    ↓
Progressive loading starts
    ↓
invoke('get_cached_thumbnail_command', { photoPath })
    ↓
[RUST] get_cached_thumbnail_command (with perf logging)
    ↓
[RUST] get_cached_thumbnail() - DB lookup via connection pool
    ↓
Returns thumbnail path or null
    ↓
[FRONTEND] Display thumbnail (if exists) or full-res
    ↓
[FRONTEND] Preload full-res in background
```

## Performance Logging Points

### Rust Backend (Already Implemented)
```rust
// In thumbnail_commands.rs
[RUST-PERF] get_cached_thumbnail_command called for: {path}
[RUST-PERF] get_cached_thumbnail_command completed in: {duration}

// In thumbnail_cache.rs
[PERF] Query execution: {duration}
[PERF] get_cache_dir(): {duration}
[PERF] path.join(): {duration}
[PERF] path.exists(): {duration}
[PERF] TOTAL get_cached_thumbnail: {duration}
```

### Frontend (Already Implemented)
```typescript
// In FullscreenViewer.tsx
🔍 [PERF] Starting progressive load for: {path}
📁 [PERF] Thumbnail check: {duration} ms
✅ [PERF] Thumbnail displayed
🖼️ [PERF] Preloading full-res in background...
✅ [PERF] Full-res preloaded: {duration} ms after thumbnail
⚡ [PERF] Total time: {duration} ms
```

## Expected Performance Targets

| Operation | Target | Acceptable | Slow |
|-----------|--------|------------|------|
| DB Query | <1ms | <5ms | >10ms |
| get_cache_dir() | <1ms | <2ms | >5ms |
| path.join() | <0.1ms | <1ms | >2ms |
| path.exists() | <1ms | <5ms | >10ms |
| **Total Rust** | **<5ms** | **<10ms** | **>20ms** |
| Frontend invoke | <10ms | <20ms | >50ms |
| Thumbnail display | <50ms | <100ms | >200ms |
| **Total UX** | **<100ms** | **<200ms** | **>500ms** |

## Diagnostic Steps

### Step 1: Check Rust Performance Logs

**Run the app and open a photo. Look for:**

```
[RUST-PERF] get_cached_thumbnail_command called for: C:\path\to\photo.jpg
[PERF] Query execution: 0.5ms
[PERF] get_cache_dir(): 0.2ms
[PERF] path.join(): 0.05ms
[PERF] path.exists(): 0.8ms
[PERF] TOTAL get_cached_thumbnail: 1.55ms
[RUST-PERF] get_cached_thumbnail_command completed in: 1.6ms
```

**If you see this ✅ - Rust backend is fast, problem is elsewhere**

**If you see slow times (>10ms) ❌ - Continue to Step 2**

### Step 2: Identify the Bottleneck

#### Scenario A: Query Execution is Slow (>5ms)
**Symptoms:**
```
[PERF] Query execution: 15ms  ← SLOW
```

**Possible Causes:**
1. Database not using connection pool
2. Database file on slow disk (network drive, HDD)
3. Database file corrupted or not indexed
4. Too many concurrent queries

**Solutions:**
```bash
# Check if connection pool is being used
# Look for this in database.rs:
pub static ref DB_POOL: DatabasePool = DatabasePool::new()

# Verify database location
# Should be on local SSD, not network drive

# Check database integrity
sqlite3 ~/.local/share/picasera/picasera.db "PRAGMA integrity_check;"

# Rebuild indexes
sqlite3 ~/.local/share/picasera/picasera.db "REINDEX;"
```

#### Scenario B: get_cache_dir() is Slow (>2ms)
**Symptoms:**
```
[PERF] get_cache_dir(): 8ms  ← SLOW
```

**Possible Causes:**
1. Cache directory on slow disk
2. First call computing path (should be cached)
3. Antivirus scanning cache directory

**Solutions:**
- Check cache location: Should be `~/.cache/picasera/thumbnails` (Linux/Mac) or `%LOCALAPPDATA%\picasera\thumbnails` (Windows)
- Verify it's on local SSD
- Exclude from antivirus scanning
- Verify lazy_static caching is working

#### Scenario C: path.exists() is Slow (>5ms)
**Symptoms:**
```
[PERF] path.exists(): 12ms  ← SLOW
```

**Possible Causes:**
1. Cache directory on network drive
2. Slow disk I/O
3. Antivirus scanning files
4. Too many files in cache directory

**Solutions:**
- Move cache to local SSD
- Exclude cache directory from antivirus
- Clear cache if >100k files: `rm -rf ~/.cache/picasera/thumbnails/*`

### Step 3: Check Frontend Performance

**Look for these logs in browser console:**

```
🔍 [PERF] Starting progressive load for: C:\path\to\photo.jpg
📁 [PERF] Thumbnail check: 15ms  ← Should be <50ms
✅ [PERF] Thumbnail displayed
```

**If thumbnail check is slow (>50ms):**
1. Rust backend is slow (see Step 2)
2. IPC overhead is high (Tauri issue)
3. Too many concurrent requests

### Step 4: Check for Concurrent Request Issues

**Symptoms:**
- First photo opens fast (<100ms)
- Subsequent photos slow (>500ms)
- Logs show increasing times

**Cause:** Frontend batching system may be queuing requests

**Check:**
```typescript
// In thumbnailCache.ts
private readonly BATCH_SIZE = 30;
private readonly BATCH_DELAY = 30;
```

**Solution:** Viewer should bypass batching for immediate display:
```typescript
// In FullscreenViewer.tsx - use direct invoke, not thumbnailCache
const thumbnailPath = await invoke<string | null>('get_cached_thumbnail_command', { 
  photoPath: photo.path 
});
```

## Common Issues and Fixes

### Issue 1: Database Not Using Connection Pool

**Symptom:** Query execution >10ms consistently

**Check:**
```rust
// In thumbnail_cache.rs, line ~200
let conn = DB_POOL.get_connection()?;  // ✅ Should use DB_POOL
```

**If you see:**
```rust
let db = Database::new()?;  // ❌ WRONG - creates new connection
let conn = db.connection()?;
```

**Fix:** Update to use `DB_POOL.get_connection()` directly

### Issue 2: Cache Directory on Network Drive

**Symptom:** get_cache_dir() or path.exists() >5ms

**Check cache location:**
```bash
# Linux/Mac
ls -la ~/.cache/picasera/thumbnails/

# Windows
dir %LOCALAPPDATA%\picasera\thumbnails\
```

**If on network drive (Z:\, \\server\, etc.):**
- Move to local drive
- Update cache path in code

### Issue 3: Antivirus Scanning

**Symptom:** Intermittent slow times, especially path.exists()

**Solution:**
- Add cache directory to antivirus exclusions
- Windows Defender: Settings → Virus & threat protection → Exclusions
- Add: `%LOCALAPPDATA%\picasera\thumbnails`

### Issue 4: Too Many Thumbnails in Cache

**Symptom:** path.exists() slow, cache directory has >100k files

**Check:**
```bash
# Count files in cache
find ~/.cache/picasera/thumbnails/ -type f | wc -l
```

**If >100k files:**
```bash
# Clear cache
rm -rf ~/.cache/picasera/thumbnails/*

# Or use app's clear cache function
```

## Performance Optimization Checklist

- [ ] Database using connection pool (`DB_POOL.get_connection()`)
- [ ] Database on local SSD (not network drive)
- [ ] Cache directory on local SSD
- [ ] Cache directory excluded from antivirus
- [ ] Cache has <100k files
- [ ] Rust logs show <10ms total time
- [ ] Frontend logs show <50ms thumbnail check
- [ ] No concurrent request queuing issues

## Testing Procedure

### Test 1: Single Photo Open
1. Close app
2. Open app
3. Click first photo
4. Check logs for timing
5. **Expected:** <100ms total time

### Test 2: Rapid Navigation
1. Open photo
2. Press arrow key 10 times rapidly
3. Check logs for each photo
4. **Expected:** Each photo <200ms

### Test 3: Cold Start
1. Clear cache: `rm -rf ~/.cache/picasera/thumbnails/*`
2. Open app
3. Click photo (no thumbnail exists)
4. Check logs
5. **Expected:** Falls back to full-res, <500ms

## Next Steps Based on Results

### If Rust backend is fast (<10ms):
- Problem is in frontend or IPC
- Check browser console for errors
- Verify no JavaScript blocking
- Check if too many concurrent requests

### If Rust backend is slow (>10ms):
- Identify specific bottleneck (query, cache_dir, exists)
- Apply fixes from "Common Issues" section
- Retest after each fix

### If both are fast but UX is slow:
- Problem is in image loading/rendering
- Check network tab for asset protocol requests
- Verify browser caching is working
- Check for memory issues

## Reporting Issues

When reporting performance issues, include:

1. **Rust logs** (from terminal/console)
2. **Frontend logs** (from browser DevTools)
3. **System info:**
   - OS and version
   - Disk type (SSD/HDD/Network)
   - Cache location
   - Number of photos in library
   - Number of thumbnails in cache
4. **Timing breakdown:**
   - Query execution time
   - get_cache_dir time
   - path.exists time
   - Total Rust time
   - Frontend invoke time
   - Total UX time

## Success Criteria

✅ **Fast Performance:**
- Rust backend: <10ms
- Frontend invoke: <50ms
- Total UX: <100ms
- User sees thumbnail instantly

✅ **Acceptable Performance:**
- Rust backend: <20ms
- Frontend invoke: <100ms
- Total UX: <200ms
- User sees thumbnail quickly

❌ **Slow Performance (Needs Investigation):**
- Rust backend: >20ms
- Frontend invoke: >100ms
- Total UX: >500ms
- User experiences lag
