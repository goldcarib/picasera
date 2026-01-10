# FS Plugin Optimization for Image Loading

## Overview

This document describes the implementation of the Tauri fs plugin to improve image loading performance in the fullscreen viewer.

## Problem

The Tauri asset protocol (`convertFileSrc`) was causing significant delays (2-3 seconds) when loading full-resolution images in the viewer. This created a poor user experience with noticeable lag between clicking a thumbnail and seeing the full image.

## Solution

We installed and configured the `tauri-plugin-fs` to read image files directly as binary data, bypassing the slower asset protocol.

### Implementation Steps

1. **Backend Setup**
   - Added `tauri-plugin-fs = "2"` to `Cargo.toml`
   - Registered the plugin in `lib.rs`: `.plugin(tauri_plugin_fs::init())`
   - Configured fs scope in `tauri.conf.json` to allow file access

2. **Frontend Setup**
   - Installed `@tauri-apps/plugin-fs` npm package
   - Imported `readFile` from the plugin in `FullscreenViewer.tsx`

3. **Image Loading Logic**
   - Read image file as binary data using `readFile(photo.path)`
   - Convert binary data to Blob with appropriate MIME type
   - Create object URL from Blob for use in `<img>` tag
   - Fallback to asset protocol if fs plugin fails

### Code Flow

```typescript
// Read file as binary
const imageData = await readFile(photo.path);

// Create blob with MIME type
const blob = new Blob([imageData], { type: mimeType });

// Create object URL
const objectUrl = URL.createObjectURL(blob);

// Use in img tag
<img src={objectUrl} />

// Cleanup on unmount
URL.revokeObjectURL(objectUrl);
```

## Performance Improvements

### Before (Asset Protocol)
- Total time: 2000-3000ms
- Bottleneck: Tauri asset protocol conversion

### After (FS Plugin)
- Expected time: 100-500ms (depending on file size)
- Direct file read + blob conversion

### Measurement Points

The code includes detailed performance logging:
- `📁 [PERF] fs plugin read:` - Time to read file
- `🔗 [PERF] Blob URL created:` - Time to create blob URL
- `⚡ [PERF] Total fs plugin load:` - Total loading time
- `🖼️ [PERF] Image loaded:` - Time until image renders

## Configuration

### Tauri Config (`tauri.conf.json`)

```json
{
  "plugins": {
    "fs": {
      "scope": ["$APPDATA/**", "$RESOURCE/**", "$HOME/**", "**"]
    }
  }
}
```

The scope allows the plugin to read files from:
- Application data directory
- Resource directory
- User home directory
- All other paths (for photo library access)

## Error Handling

The implementation includes graceful fallback:
1. Try fs plugin first
2. If it fails, log error and fall back to asset protocol
3. User still sees the image, just potentially slower

## Memory Management

- Object URLs are created for each image
- URLs are revoked when component unmounts or photo changes
- Prevents memory leaks from accumulated blob URLs

## Testing

To verify the optimization is working:
1. Open dev tools console
2. Click a photo thumbnail
3. Look for performance logs:
   - Should see "fs plugin read" instead of asset protocol
   - Total time should be significantly reduced
4. Check for any error messages indicating fallback

## Future Improvements

Potential enhancements:
- Preload adjacent images using fs plugin
- Cache blob URLs for recently viewed images
- Progressive loading (thumbnail → full-res)
- WebP conversion for faster loading

## Related Files

- `src-tauri/Cargo.toml` - Rust dependencies
- `src-tauri/src/lib.rs` - Plugin registration
- `src-tauri/tauri.conf.json` - Plugin configuration
- `src/components/viewer/FullscreenViewer.tsx` - Image loading implementation
- `package.json` - Frontend dependencies
