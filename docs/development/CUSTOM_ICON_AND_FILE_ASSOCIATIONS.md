# Custom Icon & File Associations Guide

## 1. Replacing the Tauri Icon with Your Own

### Step 1: Create Your Icon

You need to create a **1024x1024px PNG** icon for your app. This will be used to generate all the required sizes.

**Requirements:**
- Format: PNG with transparency
- Size: 1024x1024 pixels
- Design: Should look good at small sizes (32x32) and large sizes (512x512)

### Step 2: Generate All Required Icon Formats

Tauri needs icons in multiple formats and sizes:

**Option A: Use Tauri CLI (Recommended)**

```bash
# Install tauri-cli if you haven't
npm install --save-dev @tauri-apps/cli

# Generate all icon formats from your source icon
npm run tauri icon path/to/your-icon-1024x1024.png
```

This will automatically generate:
- `32x32.png` - Taskbar icon (Windows)
- `128x128.png` - macOS dock icon
- `128x128@2x.png` - macOS retina display
- `icon.icns` - macOS bundle icon
- `icon.ico` - Windows executable icon
- Various Windows Store logos (Square*.png)

**Option B: Manual Creation**

If you want to create them manually:

1. **Windows (.ico)**: Use a tool like [IcoFX](https://icofx.ro/) or [GIMP](https://www.gimp.org/)
   - Include sizes: 16x16, 32x32, 48x48, 256x256
   
2. **macOS (.icns)**: Use [Image2Icon](https://img2icnsapp.com/) or command line:
   ```bash
   # On macOS
   mkdir icon.iconset
   sips -z 16 16     icon-1024.png --out icon.iconset/icon_16x16.png
   sips -z 32 32     icon-1024.png --out icon.iconset/icon_16x16@2x.png
   sips -z 32 32     icon-1024.png --out icon.iconset/icon_32x32.png
   sips -z 64 64     icon-1024.png --out icon.iconset/icon_32x32@2x.png
   sips -z 128 128   icon-1024.png --out icon.iconset/icon_128x128.png
   sips -z 256 256   icon-1024.png --out icon.iconset/icon_128x128@2x.png
   sips -z 256 256   icon-1024.png --out icon.iconset/icon_256x256.png
   sips -z 512 512   icon-1024.png --out icon.iconset/icon_256x256@2x.png
   sips -z 512 512   icon-1024.png --out icon.iconset/icon_512x512.png
   sips -z 1024 1024 icon-1024.png --out icon.iconset/icon_512x512@2x.png
   iconutil -c icns icon.iconset
   ```

3. **PNG files**: Use any image editor to resize to required dimensions

### Step 3: Replace Icons

Place all generated icons in `src-tauri/icons/` directory, replacing the existing Tauri default icons.

### Step 4: Verify Configuration

Your `src-tauri/tauri.conf.json` already has the correct configuration:

```json
{
  "bundle": {
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

### Step 5: Rebuild

```bash
npm run tauri build
```

Your custom icon will now appear in:
- ✅ Windows taskbar
- ✅ Windows title bar
- ✅ Windows Start menu
- ✅ macOS dock
- ✅ macOS menu bar
- ✅ Application shortcuts

---

## 2. Opening Photos Directly with Picasera ("Open With")

To allow users to right-click a photo and select "Open with Picasera", you need to register file associations.

### Step 1: Update tauri.conf.json

Add file associations to your bundle configuration:

```json
{
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [...],
    "fileAssociations": [
      {
        "ext": ["jpg", "jpeg"],
        "name": "JPEG Image",
        "description": "JPEG Image File",
        "role": "Viewer",
        "mimeType": "image/jpeg"
      },
      {
        "ext": ["png"],
        "name": "PNG Image",
        "description": "PNG Image File",
        "role": "Viewer",
        "mimeType": "image/png"
      },
      {
        "ext": ["webp"],
        "name": "WebP Image",
        "description": "WebP Image File",
        "role": "Viewer",
        "mimeType": "image/webp"
      },
      {
        "ext": ["heic"],
        "name": "HEIC Image",
        "description": "HEIC Image File",
        "role": "Viewer",
        "mimeType": "image/heic"
      },
      {
        "ext": ["avif"],
        "name": "AVIF Image",
        "description": "AVIF Image File",
        "role": "Viewer",
        "mimeType": "image/avif"
      },
      {
        "ext": ["tiff", "tif"],
        "name": "TIFF Image",
        "description": "TIFF Image File",
        "role": "Viewer",
        "mimeType": "image/tiff"
      },
      {
        "ext": ["bmp"],
        "name": "BMP Image",
        "description": "BMP Image File",
        "role": "Viewer",
        "mimeType": "image/bmp"
      },
      {
        "ext": ["gif"],
        "name": "GIF Image",
        "description": "GIF Image File",
        "role": "Viewer",
        "mimeType": "image/gif"
      }
    ]
  }
}
```

### Step 2: Handle File Opening in Rust

Update `src-tauri/src/lib.rs` to handle files passed as arguments:

```rust
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // ... existing plugins ...
        .setup(|app| {
            // Handle file opening from command line arguments
            let args: Vec<String> = std::env::args().collect();
            
            // Check if a file path was passed (skip first arg which is the executable)
            if args.len() > 1 {
                let file_path = &args[1];
                
                // Validate it's an image file
                if is_supported_image_file(file_path) {
                    // Emit event to frontend to open this file
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-file", file_path.clone());
                    }
                }
            }
            
            // ... existing setup code ...
            Ok(())
        })
        // ... rest of the builder ...
}

fn is_supported_image_file(path: &str) -> bool {
    let supported_extensions = ["jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif", "bmp", "gif"];
    
    if let Some(ext) = std::path::Path::new(path).extension() {
        if let Some(ext_str) = ext.to_str() {
            return supported_extensions.contains(&ext_str.to_lowercase().as_str());
        }
    }
    
    false
}
```

### Step 3: Handle File Opening in Frontend

Update your main App component to listen for the `open-file` event:

```typescript
// In src/App.tsx or src/components/GalleryView.tsx

useEffect(() => {
  const setupFileOpenListener = async () => {
    const { listen } = await import('@tauri-apps/api/event');
    
    // Listen for files opened via "Open With"
    const unlisten = await listen<string>('open-file', async (event) => {
      const filePath = event.payload;
      console.log('Opening file:', filePath);
      
      // Option 1: Index just this photo and open it
      try {
        const { invoke } = await import('@tauri-apps/api/core');
        const photo = await invoke<Photo>('index_single_photo_command', { 
          path: filePath 
        });
        
        // Add to photos array
        addPhoto(photo);
        
        // Open in fullscreen viewer
        setCurrentPhotoIndex(photos.length); // Last photo in array
      } catch (error) {
        console.error('Failed to open file:', error);
        alert(`Failed to open file: ${error}`);
      }
    });
    
    return unlisten;
  };
  
  setupFileOpenListener();
}, []);
```

### Step 4: Alternative - Open Parent Directory

If you want to open the entire parent directory when a file is opened:

```typescript
const unlisten = await listen<string>('open-file', async (event) => {
  const filePath = event.payload;
  
  // Get parent directory
  const parentDir = filePath.substring(0, filePath.lastIndexOf('\\') || filePath.lastIndexOf('/'));
  
  // Scan the parent directory
  const result = await scanDirectoryWithAlbums(parentDir);
  setPhotos(result.photos);
  
  // Find and open the specific photo
  const photoIndex = result.photos.findIndex(p => p.path === filePath);
  if (photoIndex !== -1) {
    setCurrentPhotoIndex(photoIndex);
  }
});
```

### Step 5: Rebuild and Install

```bash
npm run tauri build
```

After installation, the file associations will be registered automatically!

---

## Platform-Specific Notes

### Windows
- File associations are registered in the Windows Registry during installation
- Users can change the default app in "Open With" → "Choose another app"
- Your app will appear in the "Open With" context menu

### macOS
- File associations are registered in the app's Info.plist
- Users can change the default app in Finder → Get Info → "Open with"
- Your app will appear in the "Open With" submenu

### Linux
- File associations are registered via .desktop files
- Users can change the default app in their file manager settings
- Your app will appear in the "Open With" menu

---

## Testing

### Test Icon:
1. Build the app: `npm run tauri build`
2. Install the built app
3. Check taskbar/dock for your custom icon
4. Check Start menu/Applications folder

### Test File Associations:
1. Build and install the app
2. Right-click any supported image file
3. Select "Open With" → "Picasera"
4. Verify the app opens with that photo

---

## Troubleshooting

### Icon Not Showing:
- Clear icon cache (Windows: `ie4uinit.exe -show`, macOS: restart Dock)
- Ensure all icon files are present in `src-tauri/icons/`
- Rebuild the app completely

### File Associations Not Working:
- Reinstall the app (uninstall first)
- Check that `fileAssociations` is in `tauri.conf.json`
- Verify the `open-file` event listener is set up
- Check console for errors

### Icon Looks Blurry:
- Ensure you're using high-resolution source (1024x1024)
- Regenerate icons with `npm run tauri icon`
- Use PNG with transparency, not JPEG

---

## Quick Start Checklist

- [ ] Create 1024x1024px PNG icon
- [ ] Run `npm run tauri icon your-icon.png`
- [ ] Add `fileAssociations` to `tauri.conf.json`
- [ ] Add file opening handler in `lib.rs`
- [ ] Add event listener in frontend
- [ ] Rebuild: `npm run tauri build`
- [ ] Install and test

Your app will now have a custom icon and support "Open With" functionality! 🎉
