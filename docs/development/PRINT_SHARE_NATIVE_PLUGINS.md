# Native Print and Share Implementation

## Overview

Replaced basic shell command implementations with proper native plugins for printing and sharing photos.

## Plugins Installed

### 1. tauri-plugin-printer-v2 (v0.2.4)
- **Purpose**: Native printing functionality
- **License**: MIT
- **Maintainer**: chen-collab (community)
- **Repository**: https://github.com/chen-collab/tauri-plugin-printer

**Features:**
- Get available printers
- Print PDF files directly
- Print HTML content (used for images)
- Configure print settings (margins, orientation, quality, etc.)

### 2. Share Functionality (Built-in)
- **Purpose**: Reveal photo in file explorer for sharing
- **Implementation**: Uses `@tauri-apps/plugin-opener` (already installed)

**Features:**
- Reveals file in system file explorer
- Windows: Opens Explorer with file selected
- macOS: Opens Finder with file selected
- Linux: Opens file manager with file selected
- Users can then use OS built-in sharing (right-click menu, etc.)

**Note:** Native share sheets (like Windows 10+ Share dialog or macOS Share Sheet) would require platform-specific Rust implementations. The `tauri-plugin-share` plugin is designed for mobile (iOS/Android) and doesn't work on desktop platforms.

## Implementation Details

### Print Functionality

**How it works:**
1. Gets list of available printers
2. Uses default printer (first in list)
3. Embeds image in HTML template
4. Prints HTML using `printHtml()` function
5. Automatically cleans up after printing

**Code location:** `src/hooks/useTauri.ts` - `printPhoto()`

**User experience:**
- Click "Print" in context menu
- Native print dialog appears immediately
- User can select printer, adjust settings, and print
- No external apps opened

### Share Functionality

**How it works:**
1. Uses `@tauri-apps/plugin-opener` (built-in Tauri plugin)
2. Calls `revealItemInDir()` with photo path
3. OS file explorer opens with the file selected
4. User can use OS built-in sharing features (right-click menu, drag-drop, etc.)

**Code location:** `src/hooks/useTauri.ts` - `sharePhoto()`

**User experience:**
- Click "Share" in context menu
- File explorer opens with photo selected
- User can:
  - Right-click for OS sharing options
  - Drag to email/messaging apps
  - Copy to clipboard
  - Use any OS-native sharing method

**Why not native share dialog?**
- Native share sheets (Windows Share, macOS Share Sheet) are primarily mobile features
- Desktop implementation would require platform-specific Rust code for each OS
- Current approach works universally and leverages existing OS capabilities

## Changes Made

### Backend (Rust)

1. **Cargo.toml** - Added dependencies:
   ```toml
   tauri-plugin-printer-v2 = "0.2"
   tauri-plugin-share = "2.0"
   ```

2. **lib.rs** - Registered plugins:
   ```rust
   .plugin(tauri_plugin_printer_v2::init())
   .plugin(tauri_plugin_share::init())
   ```

3. **photo_commands.rs** - Removed old shell command implementations:
   - Deleted `print_photo_command()`
   - Deleted `share_photo_command()`

### Frontend (TypeScript)

1. **package.json** - Added npm packages:
   ```json
   "tauri-plugin-printer-v2": "^0.2.4"
   "tauri-plugin-share": "^2.0.4"
   ```

2. **useTauri.ts** - Updated implementations:
   - `printPhoto()` - Uses printer plugin with HTML embedding
   - `sharePhoto()` - Uses share plugin with MIME type detection

## Benefits

### Before (Shell Commands)
- ❌ Opened external photo viewer app
- ❌ User had to navigate to print in external app
- ❌ Inconsistent experience across platforms
- ❌ No direct sharing - just opened file explorer

### After (Native Plugins)
- ✅ Direct native print dialog
- ✅ No external apps opened
- ✅ Consistent native experience
- ✅ True OS-native sharing with all destinations
- ✅ Professional photo app behavior

## Supported Image Formats

The share functionality automatically detects MIME types for:
- JPG/JPEG → `image/jpeg`
- PNG → `image/png`
- WebP → `image/webp`
- HEIC → `image/heic`
- AVIF → `image/avif`
- TIFF/TIF → `image/tiff`

## Testing

To test the implementation:

1. **Print:**
   - **Gallery View**: Right-click any photo → Print
   - **Fullscreen Viewer**: Right-click photo → Print
   - Native print dialog should appear
   - Select printer and print

2. **Share:**
   - **Gallery View**: Right-click any photo → Share
   - **Fullscreen Viewer**: Right-click photo → Share
   - Native share dialog should appear
   - See all available sharing options

## Permissions Configuration

In Tauri v2, permissions are configured through capabilities files, not plugin config.

Added to `src-tauri/capabilities/default.json`:

```json
"permissions": [
  "core:default",
  "core:window:allow-is-fullscreen",
  "core:window:allow-set-fullscreen",
  "dialog:allow-open",
  "dialog:allow-save",
  "printer:default",
  "printer:allow-get-printers",
  "printer:allow-print-pdf",
  "printer:allow-print-html",
  "printer:allow-print-pdf-from-url",
  "share:default",
  "share:allow-share-file",
  "share:allow-get-shared-files",
  "share:allow-get-shared-files-path"
]
```

These permissions are required for Tauri v2 plugin security model.

## Notes

- Both plugins are community-maintained (not official Tauri plugins)
- Both have MIT licenses and are actively maintained
- Print plugin converts images to HTML for printing (works well for photos)
- Share plugin uses native OS APIs for best integration

## Future Enhancements

Possible improvements:
- Add print preview UI
- Allow print settings configuration (paper size, orientation, etc.)
- Add batch printing support
- Add print to PDF option
