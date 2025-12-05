# Extension Architecture - Simple Explanation

## The Big Picture

Extensions are **separate programs** that Picasera runs when you click on them.

```
┌─────────────────────────────────────────────────────────────┐
│                    Picasera (Main App)                       │
│                                                              │
│  User clicks "Convert Selected..." in context menu          │
│         ↓                                                    │
│  Extension Manager spawns batch-converter.exe               │
│         ↓                                                    │
│  Sends photo list via stdin (JSON)                          │
│         ↓                                                    │
│  Waits for result...                                        │
└─────────────────────────────────────────────────────────────┘
                          ↓ stdin (JSON)
┌─────────────────────────────────────────────────────────────┐
│              batch-converter.exe (Separate Process)          │
│                                                              │
│  1. Reads JSON from stdin                                   │
│  2. Converts photos (your Rust code)                        │
│  3. Writes result JSON to stdout                            │
│  4. Exits                                                    │
└─────────────────────────────────────────────────────────────┘
                          ↑ stdout (JSON)
┌─────────────────────────────────────────────────────────────┐
│                    Picasera (Main App)                       │
│                                                              │
│  Receives result from stdout                                │
│         ↓                                                    │
│  Shows success message to user                              │
│         ↓                                                    │
│  Refreshes photo list if needed                             │
└─────────────────────────────────────────────────────────────┘
```

## File Structure Explained

### What You Have Now (Placeholder):

```
extensions/batch-converter/
├── manifest.json           ← Tells Picasera about the extension
├── batch-converter.bat     ← Placeholder that shows "not implemented"
└── settings-schema.json    ← Defines settings UI (optional)
```

**Problem**: The `.bat` file just shows a message, doesn't actually convert photos.

### What You Need (Real Implementation):

```
extensions/batch-converter/
├── manifest.json           ← Tells Picasera about the extension
├── Cargo.toml             ← Rust project config (NEW)
├── src/
│   └── main.rs            ← Your Rust code (NEW)
├── target/
│   └── release/
│       └── batch-converter.exe  ← Compiled program (NEW)
├── batch-converter.exe    ← Copy for distribution (NEW)
└── settings-schema.json   ← Defines settings UI (optional)
```

**Solution**: The `.exe` file is a real program that converts photos.

## Where Does Each Part Go?

### 1. Rust Code → `src/main.rs`

This is where you write the actual conversion logic:

```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        // YOUR CODE HERE
        // - Read input.photos (list of photos to convert)
        // - Read input.settings (user preferences)
        // - Convert each photo
        // - Return results
        
        Ok(ExtensionOutput {
            success: true,
            message: Some("Converted 5 photos!".to_string()),
            created_files: vec!["photo1.png", "photo2.png"],
            modified_files: vec![],
            data: None,
        })
    });
}
```

### 2. Dependencies → `Cargo.toml`

Tells Rust what libraries you need:

```toml
[dependencies]
picasera-extension-api = { path = "../../picasera-extension-api" }
image = "0.24"  # For image processing
serde_json = "1.0"  # For JSON
```

### 3. Metadata → `manifest.json`

Tells Picasera about your extension:

```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "entry_point": "batch-converter.exe",  ← Points to your program
  "permissions": ["read_photos", "create_photos"],
  "ui_hooks": [{
    "type": "context_menu",
    "label": "Convert Selected..."
  }]
}
```

### 4. Compiled Program → `batch-converter.exe`

Created by running `cargo build --release`:
- This is the actual program that runs
- Contains all your Rust code compiled to machine code
- This is what Picasera executes

## The .bat File Confusion

### Current Setup (Placeholder):

```
manifest.json says: "entry_point": "batch-converter.bat"
                              ↓
                    batch-converter.bat runs
                              ↓
                    Shows "not implemented" message
```

### After You Build Rust Code:

```
manifest.json says: "entry_point": "batch-converter.exe"
                              ↓
                    batch-converter.exe runs
                              ↓
                    Actually converts photos!
```

**The .bat file is temporary!** Once you build the Rust program, you:
1. Delete (or ignore) the `.bat` file
2. Update manifest to point to `.exe`
3. The real program runs instead

## Step-by-Step: From Placeholder to Real Extension

### Step 1: Create Rust Project

```bash
cd extensions/batch-converter
cargo init --name batch-converter
```

Creates:
- `Cargo.toml`
- `src/main.rs`

### Step 2: Write Code

Edit `src/main.rs` with your conversion logic (see HOW_TO_IMPLEMENT_BATCH_CONVERTER.md)

### Step 3: Build

```bash
cargo build --release
```

Creates: `target/release/batch-converter.exe`

### Step 4: Copy Executable

```bash
copy target\release\batch-converter.exe .
```

Now you have: `batch-converter.exe` in the extension folder

### Step 5: Update Manifest

Change:
```json
"entry_point": "batch-converter.bat"
```

To:
```json
"entry_point": "batch-converter.exe"
```

### Step 6: Install & Test

```bash
xcopy /E /I . "%APPDATA%\picasera\extensions\com.picasera.batch-converter"
```

Restart Picasera → Extension now works!

## What Happens When User Clicks Extension?

### 1. User Action
```
User selects 3 photos
User right-clicks
User clicks "Convert Selected..."
```

### 2. Picasera Prepares Input
```json
{
  "photos": [
    {"path": "C:\\Photos\\IMG_001.jpg", "metadata": {...}},
    {"path": "C:\\Photos\\IMG_002.jpg", "metadata": {...}},
    {"path": "C:\\Photos\\IMG_003.jpg", "metadata": {...}}
  ],
  "settings": {
    "format": "png",
    "quality": 95
  }
}
```

### 3. Picasera Spawns Process
```
cmd> batch-converter.exe
(Picasera writes JSON to stdin)
```

### 4. Your Extension Runs
```rust
fn main() {
    run_extension(|input| {
        // input.photos has 3 photos
        // input.settings.format = "png"
        
        for photo in input.photos {
            convert_to_png(&photo.path, 95);
        }
        
        Ok(ExtensionOutput {
            success: true,
            message: Some("Converted 3 photos to PNG"),
            created_files: vec![
                "C:\\Photos\\IMG_001.png",
                "C:\\Photos\\IMG_002.png",
                "C:\\Photos\\IMG_003.png"
            ],
            ...
        })
    });
}
```

### 5. Extension Returns Result
```json
{
  "success": true,
  "message": "Converted 3 photos to PNG",
  "created_files": ["IMG_001.png", "IMG_002.png", "IMG_003.png"]
}
```

### 6. Picasera Shows Result
```
✓ Success!
Converted 3 photos to PNG
```

## Key Concepts

### 1. Extensions are Separate Programs
- Not part of Picasera's code
- Run in their own process
- Can be written in any language (but Rust is easiest)

### 2. Communication via JSON
- Input: Picasera → Extension (stdin)
- Output: Extension → Picasera (stdout)
- API handles all the complexity

### 3. The API Does the Hard Work
```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        // API already parsed JSON for you
        // Just write your logic
        // API will serialize output back to JSON
    });
}
```

### 4. Build Once, Run Many Times
- Write code once
- Compile to `.exe`
- Users run the `.exe` (via Picasera)
- No need to rebuild unless you change code

## Common Questions

### Q: Do I need to know JSON?
**A**: No! The API handles it. You just work with Rust structs.

### Q: Can I use other languages?
**A**: Yes, but you'd need to handle JSON-RPC yourself. Rust is easiest because we provide the API.

### Q: Where does the .exe run?
**A**: In a separate process, isolated from Picasera. If it crashes, Picasera keeps running.

### Q: How do I debug?
**A**: Use `eprintln!()` for logging (goes to stderr, visible in console).

### Q: Can I show UI?
**A**: Not directly. Extensions are command-line programs. UI is handled by Picasera based on your settings schema.

### Q: What if conversion takes a long time?
**A**: That's fine! Picasera waits for the extension to finish. You can report progress via `eprintln!()`.

## Summary

**Simple Answer**:
1. Rust code goes in `src/main.rs`
2. Build creates `batch-converter.exe`
3. Manifest points to the `.exe`
4. Picasera runs the `.exe` when user clicks
5. Your code converts photos
6. Results go back to Picasera

**The .bat file is just a placeholder until you build the real thing!**
