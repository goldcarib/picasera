# How to Implement the Batch Converter Extension

## Architecture Overview

Extensions are **standalone Rust programs** that communicate with Picasera via JSON-RPC over stdin/stdout.

```
┌─────────────────────────────────────────────────────────┐
│                      Picasera App                        │
│  ┌────────────────────────────────────────────────────┐ │
│  │         Extension Manager (Rust)                   │ │
│  │  - Spawns extension process                        │ │
│  │  - Sends input via stdin (JSON)                    │ │
│  │  - Receives output via stdout (JSON)               │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
                          ↕ JSON-RPC
┌─────────────────────────────────────────────────────────┐
│              batch-converter.exe (Rust)                  │
│  ┌────────────────────────────────────────────────────┐ │
│  │  1. Read input from stdin                          │ │
│  │  2. Process photos (convert formats)               │ │
│  │  3. Write output to stdout                         │ │
│  │  4. Exit                                            │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

## Directory Structure

```
extensions/batch-converter/
├── Cargo.toml              # Rust project config
├── manifest.json           # Extension metadata
├── settings-schema.json    # Settings UI schema (optional)
├── src/
│   └── main.rs            # Main Rust code
├── target/
│   └── release/
│       └── batch-converter.exe  # Compiled executable
└── batch-converter.exe    # Copy of executable (for distribution)
```

## Step-by-Step Implementation

### Step 1: Create Rust Project

```bash
cd extensions/batch-converter
cargo init --name batch-converter
```

### Step 2: Add Dependencies

Edit `Cargo.toml`:

```toml
[package]
name = "batch-converter"
version = "1.0.0"
edition = "2021"

[dependencies]
# Extension API (handles JSON-RPC communication)
picasera-extension-api = { path = "../../picasera-extension-api" }

# Image processing
image = "0.24"

# JSON serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### Step 3: Implement Main Logic

Create `src/main.rs`:

```rust
use picasera_extension_api::*;
use image::{ImageFormat, DynamicImage};
use std::path::{Path, PathBuf};

fn main() {
    // This helper function handles all JSON-RPC communication
    run_extension(|input| {
        // Get settings from user
        let output_format = input
            .settings
            .get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("jpeg");
        
        let quality = input
            .settings
            .get("quality")
            .and_then(|v| v.as_u64())
            .unwrap_or(90) as u8;
        
        let resize_width = input
            .settings
            .get("resize_width")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
        
        eprintln!("Converting {} photos to {}", input.photos.len(), output_format);
        eprintln!("Quality: {}%", quality);
        
        let mut created_files = Vec::new();
        let mut errors = Vec::new();
        
        // Process each photo
        for photo in &input.photos {
            match convert_photo(
                &photo.path,
                output_format,
                quality,
                resize_width,
            ) {
                Ok(output_path) => {
                    eprintln!("✓ Converted: {}", photo.path);
                    created_files.push(output_path);
                }
                Err(e) => {
                    eprintln!("✗ Failed: {} - {}", photo.path, e);
                    errors.push(format!("{}: {}", photo.path, e));
                }
            }
        }
        
        // Return results
        let success = errors.is_empty();
        let message = if success {
            format!("Successfully converted {} photos", created_files.len())
        } else {
            format!(
                "Converted {} photos, {} failed",
                created_files.len(),
                errors.len()
            )
        };
        
        Ok(ExtensionOutput {
            success,
            message: Some(message),
            created_files,
            modified_files: vec![],
            data: if errors.is_empty() {
                None
            } else {
                Some(serde_json::json!({ "errors": errors }))
            },
        })
    });
}

fn convert_photo(
    input_path: &str,
    output_format: &str,
    quality: u8,
    resize_width: Option<u32>,
) -> Result<String, String> {
    // Load image
    let img = image::open(input_path)
        .map_err(|e| format!("Failed to open: {}", e))?;
    
    // Resize if requested
    let img = if let Some(width) = resize_width {
        let aspect_ratio = img.height() as f32 / img.width() as f32;
        let height = (width as f32 * aspect_ratio) as u32;
        img.resize(width, height, image::imageops::FilterType::Lanczos3)
    } else {
        img
    };
    
    // Determine output path
    let input_path = Path::new(input_path);
    let output_path = input_path
        .with_extension(output_format)
        .to_string_lossy()
        .to_string();
    
    // Save with format-specific options
    match output_format {
        "jpeg" | "jpg" => {
            save_jpeg(&img, &output_path, quality)?;
        }
        "png" => {
            img.save(&output_path)
                .map_err(|e| format!("Failed to save PNG: {}", e))?;
        }
        "webp" => {
            save_webp(&img, &output_path, quality)?;
        }
        _ => {
            return Err(format!("Unsupported format: {}", output_format));
        }
    }
    
    Ok(output_path)
}

fn save_jpeg(img: &DynamicImage, path: &str, quality: u8) -> Result<(), String> {
    use image::codecs::jpeg::JpegEncoder;
    use std::fs::File;
    
    let file = File::create(path)
        .map_err(|e| format!("Failed to create file: {}", e))?;
    
    let mut encoder = JpegEncoder::new_with_quality(file, quality);
    encoder
        .encode(
            img.as_bytes(),
            img.width(),
            img.height(),
            img.color(),
        )
        .map_err(|e| format!("Failed to encode JPEG: {}", e))?;
    
    Ok(())
}

fn save_webp(img: &DynamicImage, path: &str, quality: u8) -> Result<(), String> {
    // WebP encoding requires additional dependencies
    // For now, fall back to PNG
    img.save(path)
        .map_err(|e| format!("Failed to save WebP: {}", e))
}
```

### Step 4: Build the Extension

```bash
cd extensions/batch-converter
cargo build --release
```

This creates: `target/release/batch-converter.exe` (Windows) or `target/release/batch-converter` (Unix)

### Step 5: Copy Executable

```bash
# Windows
copy target\release\batch-converter.exe .

# Unix
cp target/release/batch-converter .
chmod +x batch-converter
```

### Step 6: Update Manifest

Edit `manifest.json`:

```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "version": "1.0.0",
  "description": "Convert photos to different formats with resize and quality options",
  "author": "Picasera Team",
  "entry_point": "batch-converter.exe",  // or "batch-converter" on Unix
  "min_app_version": "0.1.0",
  "permissions": [
    "read_photos",
    "create_photos"
  ],
  "ui_hooks": [
    {
      "type": "context_menu",
      "label": "Convert Selected...",
      "selection": "multiple"
    }
  ],
  "settings_schema": "settings-schema.json",
  "is_builtin": true
}
```

### Step 7: Create Settings Schema (Optional)

Create `settings-schema.json`:

```json
{
  "type": "object",
  "properties": {
    "format": {
      "type": "string",
      "title": "Output Format",
      "enum": ["jpeg", "png", "webp"],
      "default": "jpeg"
    },
    "quality": {
      "type": "integer",
      "title": "Quality (%)",
      "minimum": 1,
      "maximum": 100,
      "default": 90
    },
    "resize_width": {
      "type": "integer",
      "title": "Resize Width (optional)",
      "minimum": 100,
      "maximum": 10000
    }
  }
}
```

### Step 8: Install Extension

```bash
# Windows
xcopy /E /I . "%APPDATA%\picasera\extensions\com.picasera.batch-converter"

# macOS
cp -r . ~/Library/Application\ Support/picasera/extensions/com.picasera.batch-converter

# Linux
cp -r . ~/.local/share/picasera/extensions/com.picasera.batch-converter
```

### Step 9: Test

1. Restart Picasera (or click "Scan for New")
2. Settings → Extensions → Enable "Batch Converter"
3. Select photos → Right-click → "Convert Selected..."
4. Extension runs and converts photos!

## What the .bat File Does

The `.bat` file is **NOT** used when you have a proper Rust executable. It's only a placeholder.

**Current (placeholder)**:
```
manifest.json → entry_point: "batch-converter.bat" → Shows "not implemented"
```

**After implementation**:
```
manifest.json → entry_point: "batch-converter.exe" → Runs Rust program
```

Update the manifest to point to the `.exe`:

```json
"entry_point": "batch-converter.exe"  // Windows
"entry_point": "batch-converter"      // Unix
```

## Communication Protocol

The extension communicates via JSON-RPC:

### Input (from Picasera via stdin):

```json
{
  "photos": [
    {
      "path": "C:\\Photos\\IMG_001.jpg",
      "metadata": {
        "width": 4000,
        "height": 3000,
        "date_created": 1234567890
      }
    }
  ],
  "settings": {
    "format": "png",
    "quality": 95,
    "resize_width": 1920
  }
}
```

### Output (to Picasera via stdout):

```json
{
  "success": true,
  "message": "Successfully converted 5 photos",
  "created_files": [
    "C:\\Photos\\IMG_001.png",
    "C:\\Photos\\IMG_002.png"
  ],
  "modified_files": [],
  "data": null
}
```

The `picasera-extension-api` crate handles all this automatically!

## Extension API Helper

The `run_extension()` function does all the heavy lifting:

```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        // input: ExtensionInput (parsed from stdin)
        // - input.photos: Vec<PhotoInput>
        // - input.settings: serde_json::Value
        
        // Your logic here...
        
        // Return: Result<ExtensionOutput, String>
        Ok(ExtensionOutput {
            success: true,
            message: Some("Done!".to_string()),
            created_files: vec![],
            modified_files: vec![],
            data: None,
        })
    });
}
```

## Testing Standalone

You can test the extension without Picasera:

```bash
# Create test input
echo '{"photos":[{"path":"test.jpg","metadata":{"width":100,"height":100}}],"settings":{"format":"png"}}' | target/release/batch-converter.exe
```

Should output JSON result.

## Common Patterns

### Progress Reporting

```rust
eprintln!("Processing photo {} of {}", i + 1, total);
```

(stderr is logged, stdout is for JSON output)

### Error Handling

```rust
for photo in &input.photos {
    match process_photo(&photo.path) {
        Ok(result) => created_files.push(result),
        Err(e) => errors.push(format!("{}: {}", photo.path, e)),
    }
}
```

### Settings with Defaults

```rust
let quality = input
    .settings
    .get("quality")
    .and_then(|v| v.as_u64())
    .unwrap_or(90) as u8;
```

## Summary

1. **Rust code goes in**: `extensions/batch-converter/src/main.rs`
2. **Build creates**: `target/release/batch-converter.exe`
3. **Manifest points to**: `"entry_point": "batch-converter.exe"`
4. **Picasera spawns**: The .exe process
5. **Communication**: JSON via stdin/stdout
6. **API handles**: All the JSON-RPC complexity

The `.bat` file is **only a placeholder** until you build the real Rust executable!
