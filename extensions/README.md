# Picasera Extension Development Guide

## Overview

Picasera extensions are standalone executables that communicate with the main application via JSON-RPC over stdin/stdout. This allows extensions to be written in any language, though Rust is recommended for performance and safety.

## Quick Start

### 1. Create a New Extension

Copy the `EXTENSION_TEMPLATE` directory:

```bash
cp -r EXTENSION_TEMPLATE my-extension
cd my-extension
```

### 2. Update manifest.json

Edit `manifest.json` with your extension details:

```json
{
  "id": "com.yourname.my-extension",
  "name": "My Extension",
  "version": "1.0.0",
  "description": "What your extension does",
  "author": "Your Name",
  "entry_point": "my-extension",
  "min_app_version": "0.1.0",
  "permissions": ["read_photos"],
  "ui_hooks": [...]
}
```

### 3. Implement Your Extension

Edit `src/main.rs`:

```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        // Your logic here
        for photo in &input.photos {
            // Process each photo
        }
        
        Ok(success("Done!"))
    });
}
```

### 4. Build

```bash
cargo build --release
```

### 5. Install

Copy your extension to the extensions directory:

```bash
# macOS/Linux
cp -r . ~/.local/share/picasera/extensions/com.yourname.my-extension/

# Windows
copy . %APPDATA%\picasera\extensions\com.yourname.my-extension\
```

## Extension API

### Input Structure

```rust
pub struct ExtensionInput {
    pub photos: Vec<PhotoInfo>,
    pub settings: serde_json::Value,
    pub output_dir: Option<String>,
}

pub struct PhotoInfo {
    pub path: String,
    pub metadata: PhotoMetadata,
}
```

### Output Structure

```rust
pub struct ExtensionOutput {
    pub success: bool,
    pub message: Option<String>,
    pub created_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub data: Option<serde_json::Value>,
}
```

### Helper Functions

```rust
// Success with message
success("Operation complete")

// Error
error("Something went wrong")

// With created files
with_created_files("Created 5 files", vec![...])

// With modified files
with_modified_files("Modified 3 files", vec![...])
```

## Permissions

Available permissions:

- `read_photos` - Read photo files
- `write_photos` - Modify existing photos
- `read_metadata` - Read EXIF data
- `write_metadata` - Modify EXIF data
- `create_photos` - Create new photo files
- `delete_photos` - Delete photos
- `network_access` - Access the internet
- `file_system_access:/path` - Access specific directory

## UI Hooks

### Menu Hook

```json
{
  "type": "menu",
  "location": "tools",
  "label": "My Extension...",
  "selection": "multiple"
}
```

### Context Menu Hook

```json
{
  "type": "context_menu",
  "label": "Process with My Extension",
  "selection": "single"
}
```

### Toolbar Hook

```json
{
  "type": "toolbar",
  "label": "My Ext",
  "icon": "🔧",
  "selection": "none"
}
```

Selection types:
- `none` - No selection required
- `single` - Exactly one photo must be selected
- `multiple` - One or more photos must be selected

## Settings Schema

Create `settings-schema.json` for user-configurable settings:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "properties": {
    "quality": {
      "type": "integer",
      "title": "Quality",
      "description": "Output quality (1-100)",
      "default": 90,
      "minimum": 1,
      "maximum": 100
    }
  }
}
```

Access settings in your extension:

```rust
let quality = input.settings
    .get("quality")
    .and_then(|v| v.as_u64())
    .unwrap_or(90);
```

## JSON-RPC Protocol

Extensions communicate via JSON-RPC 2.0:

### Request (from Picasera)

```json
{
  "jsonrpc": "2.0",
  "method": "execute",
  "params": {
    "photos": [...],
    "settings": {...},
    "output_dir": "/path/to/output"
  },
  "id": 1
}
```

### Response (from extension)

```json
{
  "jsonrpc": "2.0",
  "result": {
    "success": true,
    "message": "Processing complete",
    "created_files": [],
    "modified_files": [],
    "data": null
  },
  "id": 1
}
```

## Best Practices

1. **Error Handling**: Always handle errors gracefully and return meaningful messages
2. **Progress Logging**: Use `eprintln!()` for progress updates (goes to stderr)
3. **Performance**: Process photos in parallel when possible
4. **Memory**: Be mindful of memory usage with large photo sets
5. **Testing**: Test with various photo formats and sizes
6. **Documentation**: Document your extension's behavior and requirements

## Examples

See the built-in extensions for examples:
- `duplicate-finder` - Perceptual hashing and similarity detection
- `batch-converter` - Format conversion and resizing
- `photo-collage` - Grid layout and composition

## Debugging

Run your extension manually for testing:

```bash
echo '{"jsonrpc":"2.0","method":"execute","params":{"photos":[],"settings":{}},"id":1}' | ./target/release/my-extension
```

## Distribution

To distribute your extension:

1. Build for target platforms (Windows, macOS, Linux)
2. Create a zip file with:
   - Compiled binary
   - manifest.json
   - settings-schema.json (if applicable)
   - README.md
3. Users extract to their extensions directory

## Support

For questions and issues:
- GitHub: https://github.com/picasera/picasera
- Documentation: https://picasera.dev/extensions
