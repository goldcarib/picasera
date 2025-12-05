# Print & Share Fixes - Complete

## Issues Fixed

### 1. Permission Errors ✅
**Problem:** 
```
printer.get_printers not allowed
share.share_file not allowed
```

**Solution:**
Added plugin permissions to `src-tauri/tauri.conf.json`:

```json
"plugins": {
  "printer": {
    "allow-get-printers": true,
    "allow-print-pdf": true,
    "allow-print-html": true,
    "allow-print-pdf-from-url": true
  },
  "share": {
    "allow-share-file": true,
    "allow-get-shared-files": true,
    "allow-get-shared-files-path": true
  }
}
```

### 2. Missing UI in Fullscreen Viewer ✅
**Problem:** Print and Share options not visible in fullscreen photo viewer

**Solution:**
Added Print and Share to the context menu in `FullscreenViewer.tsx`:

1. **Imported icons:**
   ```typescript
   import { Printer, Share2 } from 'lucide-react';
   ```

2. **Added handlers:**
   ```typescript
   const handlePrintPhoto = async () => { ... }
   const handleSharePhoto = async () => { ... }
   ```

3. **Added menu items:**
   - Print option with Printer icon
   - Share option with Share2 icon
   - Positioned between "Add to Album" and "Delete Photo"
   - Includes error handling with toast notifications

## Complete Feature Locations

### Gallery View (GalleryView.tsx)
- ✅ Print option in context menu
- ✅ Share option in context menu

### Fullscreen Viewer (FullscreenViewer.tsx)
- ✅ Print option in context menu
- ✅ Share option in context menu

## How to Use

### From Gallery:
1. Right-click any photo thumbnail
2. Select "Print" or "Share" from context menu
3. Native dialog appears

### From Fullscreen Viewer:
1. Open photo in fullscreen (click thumbnail)
2. Right-click anywhere on the photo
3. Select "Print" or "Share" from context menu
4. Native dialog appears

## Technical Details

### Print Implementation
- Uses `tauri-plugin-printer-v2`
- Gets available printers via `getPrinters()`
- Uses default printer (first in list)
- Embeds image in HTML template with proper styling
- Prints using `printHtml()` with all required fields:
  - `id`: Unique print job ID
  - `html`: HTML content with embedded image
  - `printer`: Printer name from getPrinters()
  - `remove_after_print`: Auto-cleanup
  - `page_size`: A4 (default)
  - `orientation`: portrait (default)
- Handles Windows file paths (backslash to forward slash conversion)

### Share Implementation
- Uses `tauri-plugin-share`
- Auto-detects MIME type from file extension
- Calls native `shareFile()` with path and MIME type
- Shows OS-native share dialog

### Error Handling
- Try-catch blocks around all plugin calls
- Toast notifications for errors
- Console logging for debugging
- User-friendly error messages

## Files Modified

1. **src-tauri/capabilities/default.json** - Added printer and share permissions (Tauri v2 capabilities)
2. **src-tauri/tauri.conf.json** - Removed incorrect plugin config (not needed in Tauri v2)
3. **src/components/viewer/FullscreenViewer.tsx** - Added print/share to context menu
4. **PRINT_SHARE_NATIVE_PLUGINS.md** - Updated documentation

## Testing Checklist

- [x] TypeScript compiles without errors
- [x] Rust builds without errors
- [x] Permissions configured correctly
- [ ] Print works from gallery view
- [ ] Print works from fullscreen viewer
- [ ] Share works from gallery view
- [ ] Share works from fullscreen viewer
- [ ] Error handling displays toast messages
- [ ] Native dialogs appear correctly

## Next Steps

1. Test print functionality with actual printer
2. Test share functionality on Windows/macOS/Linux
3. Verify error handling works correctly
4. Consider adding keyboard shortcuts (Ctrl+P for print)
5. Consider adding print/share buttons to toolbar (optional)
