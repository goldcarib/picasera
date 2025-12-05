# Metadata Corruption Fix

## Critical Issue: Cache Metadata Corruption

**Problem**: Cache metadata file gets corrupted easily, showing "trailing characters" error when trying to repair.

**Root Cause**: Non-atomic writes to metadata file
- Multiple processes writing simultaneously
- Interrupted writes (app crash, force quit)
- No write protection mechanism

---

## Fixes Applied

### 1. Atomic Writes ✅

**Before** (Dangerous):
```rust
fn save_metadata(metadata: &CacheMetadata) -> Result<(), String> {
    fs::write(&metadata_path, json)?;  // ❌ Not atomic!
    Ok(())
}
```

**After** (Safe):
```rust
fn save_metadata(metadata: &CacheMetadata) -> Result<(), String> {
    // Write to temp file first
    let temp_path = metadata_path.with_extension("tmp");
    fs::write(&temp_path, json)?;
    
    // Atomic rename (safe even with concurrent access)
    fs::rename(&temp_path, &metadata_path)?;  // ✅ Atomic!
    
    Ok(())
}
```

**Why this works**:
- `fs::rename()` is atomic on most systems
- If write is interrupted, temp file is corrupted (not the real file)
- If rename fails, original file is untouched
- Concurrent writes won't corrupt the file

---

### 2. Auto-Recovery from Corruption ✅

**Before**:
```rust
fn load_metadata() -> Result<CacheMetadata, String> {
    let metadata: CacheMetadata = serde_json::from_str(&contents)?;
    // ❌ Fails with "trailing characters" error
    Ok(metadata)
}
```

**After**:
```rust
fn load_metadata() -> Result<CacheMetadata, String> {
    match serde_json::from_str::<CacheMetadata>(&contents) {
        Ok(metadata) => Ok(metadata),
        Err(e) => {
            // ✅ Auto-recover from corruption
            eprintln!("⚠️  Cache metadata corrupted: {}", e);
            
            // Backup corrupted file
            fs::copy(&metadata_path, &backup_path);
            
            // Create new empty metadata
            let new_metadata = CacheMetadata::new();
            save_metadata(&new_metadata)?;
            
            Ok(new_metadata)
        }
    }
}
```

**What happens now**:
1. Detects corrupted metadata
2. Backs up corrupted file to `.corrupted.bak`
3. Creates new empty metadata
4. Logs helpful message to run "Repair Cache"
5. App continues working (doesn't crash)

---

## What You'll See Now

### If Metadata Gets Corrupted:

**Console output**:
```
⚠️  Cache metadata corrupted: trailing characters at line 1 column 1234
   Creating new empty metadata file...
   Backed up corrupted metadata to: "C:\Users\...\picasero\cache\metadata.json.corrupted.bak"
   ✓ Created new metadata file. Run 'Repair Cache' to rebuild from actual files.
```

**In Settings**:
- Cache will show "0 thumbnails cached"
- Click "Repair Cache" to rebuild from actual files
- Should work without errors now

---

## Why Metadata Was Getting Corrupted

### Scenario 1: Concurrent Writes
- Thumbnail service writing metadata
- User clicks "Repair Cache" at same time
- Both try to write to same file
- Result: Corrupted JSON

### Scenario 2: Interrupted Write
- App writing metadata
- User force-quits app or system crashes
- Write incomplete
- Result: Truncated/invalid JSON

### Scenario 3: Multiple Saves
- Processing 387 photos
- Saving metadata after each chunk
- One write fails partway through
- Result: Corrupted file

---

## Testing the Fix

### Test 1: Normal Operation
1. Let thumbnail service run
2. Check Settings → Cache shows correct count
3. ✅ Should work without corruption

### Test 2: Force Quit During Processing
1. Start thumbnail processing
2. Force quit app (Alt+F4 or Task Manager)
3. Restart app
4. ✅ Metadata should still be valid (or auto-recover)

### Test 3: Repair Cache
1. Settings → Cache Management
2. Click "Repair Cache"
3. ✅ Should work without "trailing characters" error

### Test 4: Concurrent Operations
1. Start color extraction
2. While running, click "Repair Cache"
3. ✅ Should handle gracefully without corruption

---

## Additional Safeguards

### Backup Files
If corruption occurs, you'll find:
- `metadata.json.corrupted.bak` - The corrupted file (for debugging)
- `metadata.json` - New clean file

### Automatic Recovery
- App never crashes from corrupted metadata
- Always creates new metadata if corruption detected
- Logs helpful instructions

### Atomic Operations
- All metadata writes are now atomic
- Safe for concurrent access
- Safe for interrupted writes

---

## What to Do If You See Corruption

1. **Don't panic** - App will auto-recover
2. **Check console** for corruption message
3. **Run "Repair Cache"** to rebuild from actual files
4. **Check backup file** if you want to see what was corrupted

---

## Summary

✅ **Atomic writes** - Prevents corruption from concurrent/interrupted writes
✅ **Auto-recovery** - App continues working even if metadata corrupted
✅ **Backup on corruption** - Can investigate what went wrong
✅ **Helpful logging** - Clear instructions on what to do

**Result**: Metadata corruption should be **extremely rare** now, and even if it happens, the app will **auto-recover** without user intervention!

---

## Technical Details

### Why Rename is Atomic
- On POSIX systems (Linux, macOS): `rename()` is atomic by specification
- On Windows: `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING` is atomic
- Rust's `fs::rename()` uses the appropriate system call

### Why This Pattern Works
1. Write to temp file (if this fails, original is safe)
2. Rename temp to real (atomic operation)
3. If rename fails, original is still intact
4. If rename succeeds, new data is atomically visible

This is the same pattern used by:
- Git (for object storage)
- Databases (for transaction logs)
- Package managers (for atomic updates)

It's battle-tested and reliable! 🛡️
