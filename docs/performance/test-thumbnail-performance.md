# Quick Thumbnail Performance Test

## Run This Test

1. **Start the app in dev mode:**
   ```bash
   npm run tauri dev
   ```

2. **Open browser DevTools** (F12)

3. **Click on a photo in the gallery**

4. **Check the logs:**

### Expected Output (FAST - Everything Working):

**Terminal (Rust logs):**
```
[RUST-PERF] get_cached_thumbnail_command called for: C:\Users\...\photo.jpg
[PERF] Query execution: 0.5ms
[PERF] get_cache_dir(): 0.2ms
[PERF] path.join(): 0.05ms
[PERF] path.exists(): 0.8ms
[PERF] TOTAL get_cached_thumbnail: 1.55ms
[RUST-PERF] get_cached_thumbnail_command completed in: 1.6ms
```

**Browser Console:**
```
🔍 [PERF] Starting progressive load for: C:\Users\...\photo.jpg
📁 [PERF] Thumbnail check: 15ms
✅ [PERF] Thumbnail displayed
🖼️ [PERF] Preloading full-res in background...
✅ [PERF] Full-res preloaded: 45ms after thumbnail
⚡ [PERF] Total time: 60ms
```

**Result:** ✅ **FAST** - Photo appears in <100ms

---

### Problem Output (SLOW - Something Wrong):

**Terminal (Rust logs):**
```
[RUST-PERF] get_cached_thumbnail_command called for: C:\Users\...\photo.jpg
[PERF] Query execution: 0.5ms
[PERF] get_cache_dir(): 0.2ms
[PERF] path.join(): 0.05ms
[PERF] path.exists(): 2500ms  ← PROBLEM HERE!
[PERF] TOTAL get_cached_thumbnail: 2501ms
[RUST-PERF] get_cached_thumbnail_command completed in: 2502ms
```

**Browser Console:**
```
🔍 [PERF] Starting progressive load for: C:\Users\...\photo.jpg
📁 [PERF] Thumbnail check: 2550ms  ← SLOW!
✅ [PERF] Thumbnail displayed
```

**Result:** ❌ **SLOW** - 2.5 second delay

---

## Interpreting Results

### If Query Execution is Slow (>5ms):
**Problem:** Database not using connection pool or database on slow disk

**Fix:**
1. Verify `DB_POOL.get_connection()` is being used
2. Check database location (should be on local SSD)
3. Run: `cargo clean && cargo build`

### If get_cache_dir() is Slow (>2ms):
**Problem:** Cache directory path computation or disk access

**Fix:**
1. Check cache location: `~/.cache/picasera/thumbnails` (Linux/Mac) or `%LOCALAPPDATA%\picasera\thumbnails` (Windows)
2. Verify lazy_static caching is working
3. Move cache to local SSD if on network drive

### If path.exists() is Slow (>5ms):
**Problem:** Disk I/O or antivirus scanning

**Fix:**
1. **Most Common:** Antivirus scanning cache directory
   - Add `%LOCALAPPDATA%\picasera\thumbnails` to exclusions
2. Cache on network drive - move to local SSD
3. Too many files in cache - clear cache

### If Frontend invoke is Slow (>50ms):
**Problem:** IPC overhead or Rust backend slow

**Fix:**
1. Check Rust logs to see if backend is slow
2. If backend is fast but frontend is slow, it's IPC overhead
3. Verify no JavaScript blocking main thread

---

## Quick Fixes to Try

### Fix 1: Rebuild Rust Backend
```bash
cd src-tauri
cargo clean
cargo build --release
cd ..
npm run tauri dev
```

### Fix 2: Clear Thumbnail Cache
```bash
# Linux/Mac
rm -rf ~/.cache/picasera/thumbnails/*

# Windows (PowerShell)
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\picasera\thumbnails\*"
```

### Fix 3: Exclude from Antivirus (Windows)
1. Open Windows Security
2. Virus & threat protection → Manage settings
3. Exclusions → Add or remove exclusions
4. Add folder: `%LOCALAPPDATA%\picasera\thumbnails`

### Fix 4: Verify Database Location
```bash
# Should be on local SSD, not network drive
# Linux/Mac
ls -la ~/.local/share/picasera/picasera.db

# Windows
dir %LOCALAPPDATA%\picasera\picasera.db
```

---

## Report Your Results

**Please share:**

1. **Rust terminal logs** (copy the [RUST-PERF] and [PERF] lines)
2. **Browser console logs** (copy the 🔍 [PERF] lines)
3. **Which operation is slow?**
   - Query execution?
   - get_cache_dir()?
   - path.exists()?
   - Frontend invoke?
4. **System info:**
   - OS: Windows/Mac/Linux
   - Disk type: SSD/HDD/Network
   - Antivirus: Windows Defender/Other/None

This will help identify the exact bottleneck!
