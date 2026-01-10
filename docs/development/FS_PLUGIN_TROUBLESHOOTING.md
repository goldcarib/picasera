# FS Plugin Troubleshooting

## Current Issue

The fs plugin is installed but images are still loading slowly (4+ seconds), indicating the plugin is failing and falling back to the asset protocol.

## Diagnostic Steps

### 1. Check Browser Console

Look for these log messages:
- `🔍 [PERF] Attempting fs plugin read for:` - Shows the path being read
- `📁 [PERF] fs plugin read SUCCESS:` - Indicates successful read
- `❌ fs plugin load FAILED` - Indicates failure with error details

### 2. Common Issues

#### Permission Denied
The fs plugin requires explicit permissions in `capabilities/default.json`. 

**Current permissions:**
```json
"fs:allow-read-file",
"fs:allow-read-text-file",
"fs:default",
"fs:allow-read-dir",
"fs:allow-exists",
"fs:allow-stat"
```

#### Path Format Issues
Windows paths might need special handling:
- Backslashes vs forward slashes
- Drive letters (C:\, D:\, etc.)
- UNC paths (\\server\share)

#### Scope Restrictions
Tauri v2 uses a capability-based permission system. The fs plugin might be restricted to certain directories.

### 3. Testing

Add detailed logging to see the exact error:
```typescript
console.log('🔍 [PERF] Attempting fs plugin read for:', photo.path);
// ... readFile call ...
console.error('❌ Error details:', {
  name: error instanceof Error ? error.name : 'Unknown',
  message: error instanceof Error ? error.message : String(error),
  path: photo.path
});
```

### 4. Alternative Approaches

If the fs plugin continues to fail, consider:

1. **Use Tauri Command Instead**
   - Create a Rust command that reads the file
   - Return as base64 or binary
   - More control over permissions

2. **Optimize Asset Protocol**
   - Investigate why asset protocol is slow
   - May be unavoidable overhead

3. **Hybrid Approach**
   - Use fs plugin for small files
   - Use asset protocol for large files
   - Implement smart fallback logic

## Next Steps

1. Run the app and check browser console for error messages
2. Identify the specific error (permission, path format, etc.)
3. Adjust configuration based on error
4. If fs plugin can't work, implement Rust command alternative
