# Fast Image Loading Diagnostic Checklist

## Current Status
- Images loading in 4.8 seconds (still slow)
- Need to determine if fast loading command is running

## Check Console Logs

When you click on a photo, you should see these logs in order:

### Expected Success Flow:
```
🎬 [PERF] FullscreenViewer mounted: Xms after click
🔍 [PERF] Attempting fast image load for: C:\path\to\photo.jpg
📁 [PERF] Fast image load SUCCESS: XXms
📊 [PERF] Data URL length: XXXXX chars
⚡ [PERF] Total fast load time: XXms
🖼️ [PERF] Image loaded: XXms after click
✅ [PERF] TOTAL TIME (click to render): XXms
```

### If Command Not Found:
```
🎬 [PERF] FullscreenViewer mounted: Xms after click
🔍 [PERF] Attempting fast image load for: C:\path\to\photo.jpg
❌ Fast image load FAILED, using asset protocol fallback
❌ Error details: { name: 'Error', message: 'command not found: read_image_as_data_url', ... }
⚠️ [PERF] Continuing with asset protocol fallback
🖼️ [PERF] Image loaded: 4800ms after click
```

### If Command Fails:
```
🎬 [PERF] FullscreenViewer mounted: Xms after click
🔍 [PERF] Attempting fast image load for: C:\path\to\photo.jpg
❌ Fast image load FAILED, using asset protocol fallback
❌ Error details: { name: 'Error', message: 'Failed to read file: ...', ... }
⚠️ [PERF] Continuing with asset protocol fallback
🖼️ [PERF] Image loaded: 4800ms after click
```

## What to Check

### 1. Is the command being called?
- Look for `🔍 [PERF] Attempting fast image load`
- If missing: useEffect isn't running (React issue)
- If present: Command is being invoked

### 2. Is the command registered?
- Look for error: `command not found: read_image_as_data_url`
- If present: Command wasn't registered in Rust
- Solution: Restart dev server (`npm run tauri dev`)

### 3. Is the command failing?
- Look for `❌ Fast image load FAILED`
- Check error message for details
- Common issues:
  - File not found
  - Permission denied
  - Path format issues (Windows backslashes)

### 4. Is the command succeeding but slow?
- Look for `📁 [PERF] Fast image load SUCCESS: XXms`
- If time is >1000ms, the command is slow
- Possible causes:
  - Large file size
  - Slow disk
  - Base64 encoding overhead

## Quick Fixes

### If command not found:
1. Stop dev server (Ctrl+C)
2. Run `npm run tauri dev` again
3. Wait for compilation to complete
4. Try clicking photo again

### If command failing:
1. Check the error message in console
2. Verify file path is correct
3. Check file permissions
4. Try with a different photo

### If command slow:
1. Check file size (should be <10MB for fast loading)
2. Try with a smaller image
3. Consider thumbnail-first approach

## Next Steps Based on Results

### Scenario A: No logs at all
- React component not rendering
- Check if FullscreenViewer is actually opening
- Check browser console for React errors

### Scenario B: Command not found
- Rust command not registered
- Restart dev server
- Check `src-tauri/src/lib.rs` has `read_image_as_data_url` in invoke_handler

### Scenario C: Command failing
- Debug the specific error
- May need to fix Rust command implementation
- Check file path format

### Scenario D: Command succeeding but slow
- Base64 encoding might be the bottleneck
- Consider alternative approaches
- May need to optimize Rust command

## Report Back

Please paste the console output when you click a photo, including:
1. All log messages
2. Any error messages
3. The total time shown

This will help diagnose the exact issue.
