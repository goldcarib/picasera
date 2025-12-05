# Extension System - Quick Reference

## Quick Start

### Build and Install Extensions (Windows)

```cmd
cd extensions
build-extensions.bat
install-extensions.bat
```

Then restart Picasera.

### Build and Install Extensions (macOS/Linux)

```bash
cd extensions
chmod +x build-extensions.sh install-extensions.sh
./build-extensions.sh
./install-extensions.sh
```

Then restart Picasera.

## Extension Locations

| Environment | Location |
|-------------|----------|
| **Development** | `extensions/{extension-name}/` |
| **Windows Runtime** | `%APPDATA%\picasera\extensions\com.picasera.{id}\` |
| **macOS Runtime** | `~/Library/Application Support/picasera/extensions/com.picasera.{id}/` |
| **Linux Runtime** | `~/.local/share/picasera/extensions/com.picasera.{id}/` |

## Available Extensions

### 1. Batch Converter
- **ID**: `com.picasera.batch-converter`
- **Purpose**: Convert photos to different formats with resize and quality options
- **UI Hooks**: Toolbar button, Tools menu, Context menu
- **Selection**: Multiple photos

### 2. Photo Collage
- **ID**: `com.picasera.photo-collage`
- **Purpose**: Create printable photo collages with various grid layouts
- **UI Hooks**: Toolbar button, Tools menu, Context menu
- **Selection**: Multiple photos

### 3. Duplicate Finder
- **ID**: `com.picasera.duplicate-finder`
- **Purpose**: Find near-duplicate photos using perceptual hashing
- **UI Hooks**: Toolbar button, Tools menu
- **Selection**: None (scans entire library)

## Common Commands

### Build All Extensions
```cmd
cd extensions
build-extensions.bat          # Windows
./build-extensions.sh         # macOS/Linux
```

### Install Extensions
```cmd
install-extensions.bat        # Windows
./install-extensions.sh       # macOS/Linux
```

### Build Single Extension
```cmd
cd extensions/batch-converter
cargo build --release
```

### Clean Build
```cmd
cd extensions/batch-converter
cargo clean
cargo build --release
```

## File Structure

### Extension Directory (Development)
```
extensions/
├── batch-converter/
│   ├── src/
│   │   └── main.rs
│   ├── Cargo.toml
│   ├── manifest.json
│   └── settings-schema.json
├── photo-collage/
│   └── ...
├── duplicate-finder/
│   └── ...
├── build-extensions.bat
├── build-extensions.sh
├── install-extensions.bat
└── install-extensions.sh
```

### Extension Directory (Runtime)
```
%APPDATA%/picasera/extensions/
├── com.picasera.batch-converter/
│   ├── manifest.json
│   ├── batch-converter.exe
│   └── settings-schema.json
├── com.picasera.photo-collage/
│   └── ...
└── com.picasera.duplicate-finder/
    └── ...
```

## Manifest.json Structure

```json
{
  "id": "com.picasera.extension-name",
  "name": "Extension Name",
  "version": "1.0.0",
  "description": "What the extension does",
  "author": "Your Name",
  "entry_point": "extension-name.exe",
  "min_app_version": "0.1.0",
  "permissions": [
    "read_photos",
    "create_photos"
  ],
  "ui_hooks": [
    {
      "type": "toolbar",
      "label": "Button Label",
      "icon": "🔄",
      "selection": "multiple"
    }
  ],
  "settings_schema": "settings-schema.json",
  "is_builtin": true
}
```

## UI Hook Types

| Type | Description | Location |
|------|-------------|----------|
| `toolbar` | Button in main toolbar | Top of app |
| `menu` | Item in Tools menu | Menu bar |
| `context_menu` | Right-click menu item | Photo context menu |
| `settings_panel` | Settings page | Settings dialog |

## Selection Types

| Type | Description |
|------|-------------|
| `none` | No photos need to be selected |
| `single` | Exactly one photo must be selected |
| `multiple` | One or more photos must be selected |

## Permissions

| Permission | Description |
|------------|-------------|
| `read_photos` | Read photo files |
| `write_photos` | Modify existing photos |
| `create_photos` | Create new photo files |
| `delete_photos` | Delete photo files |
| `read_metadata` | Read photo metadata |
| `write_metadata` | Modify photo metadata |
| `network_access` | Access network |
| `file_system_access:{path}` | Access specific file system path |

## Extension Input/Output Protocol

### Input (from Picasera to Extension)
```json
{
  "photos": [
    {
      "path": "C:\\Photos\\image.jpg",
      "metadata": {
        "width": 1920,
        "height": 1080,
        "date_created": 1234567890
      }
    }
  ],
  "settings": {
    "format": "png",
    "quality": 90
  }
}
```

### Output (from Extension to Picasera)
```json
{
  "success": true,
  "message": "Converted 5 photos",
  "created_files": [
    "C:\\Photos\\output\\image1.png",
    "C:\\Photos\\output\\image2.png"
  ],
  "errors": []
}
```

## Troubleshooting

### Extensions Not Appearing

1. Check if extensions are installed:
   ```cmd
   dir %APPDATA%\picasera\extensions
   ```

2. Run installation script:
   ```cmd
   cd extensions
   install-extensions.bat
   ```

3. Restart Picasera

### Build Errors

1. Check Rust is installed:
   ```cmd
   rustc --version
   cargo --version
   ```

2. Clean and rebuild:
   ```cmd
   cd extensions/extension-name
   cargo clean
   cargo build --release
   ```

### Extension Crashes

1. Test extension manually:
   ```cmd
   cd %APPDATA%\picasera\extensions\com.picasera.extension-name
   extension-name.exe
   ```

2. Check input JSON format

3. Review extension logs

## Development Workflow

### Creating a New Extension

1. Copy the template:
   ```cmd
   cd extensions
   cp -r EXTENSION_TEMPLATE my-extension
   ```

2. Update `manifest.json`:
   - Change `id`, `name`, `description`
   - Set `entry_point` to `my-extension.exe`
   - Configure `ui_hooks` and `permissions`

3. Implement in `src/main.rs`

4. Build and test:
   ```cmd
   cd my-extension
   cargo build --release
   cd ..
   install-extensions.bat
   ```

### Testing Changes

1. Make code changes
2. Rebuild: `cargo build --release`
3. Reinstall: `install-extensions.bat`
4. Restart Picasera
5. Test functionality

## Best Practices

1. **Always validate input**: Check that photo paths exist and are readable
2. **Handle errors gracefully**: Return meaningful error messages
3. **Use progress updates**: For long operations, emit progress events
4. **Clean up resources**: Close files, free memory
5. **Test with edge cases**: Empty selections, invalid paths, large files
6. **Document settings**: Provide clear descriptions in settings-schema.json

## Resources

- Extension Architecture: `EXTENSION_ARCHITECTURE_EXPLAINED.md`
- Build Instructions: `EXTENSION_BUILD_INSTRUCTIONS.md`
- Installation Guide: `EXTENSION_NOT_APPEARING_DIAGNOSIS.md`
- Batch Converter Guide: `BATCH_CONVERTER_QUICK_START.md`
