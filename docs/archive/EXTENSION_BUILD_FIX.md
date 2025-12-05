# Extension Build Fix

## Issues Found

### 1. Missing Dependencies in duplicate-finder
**Error**: `use of unresolved module or unlinked crate 'serde_json'`

**Fix**: Added missing dependencies to `Cargo.toml`:
```toml
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### 2. Image API Compatibility
**Error**: `the trait 'Image' is not implemented for 'image::DynamicImage'`

**Fix**: Convert `DynamicImage` to `ImageBuffer` before hashing:
```rust
// Before (broken)
Ok(hasher.hash_image(&img))

// After (fixed)
let img_buffer = img.to_rgba8();
Ok(hasher.hash_image(&img_buffer))
```

## Fixed Files

1. ✅ `extensions/duplicate-finder/Cargo.toml` - Added serde_json dependency
2. ✅ `extensions/duplicate-finder/src/main.rs` - Fixed image hashing API

## Try Building Again

```cmd
cd extensions
build-extensions.bat
```

Should now compile successfully!

## What Was Wrong

The `img_hash` crate expects an `ImageBuffer` (which implements the `Image` trait), but we were passing a `DynamicImage`. The fix converts the dynamic image to an RGBA8 buffer before hashing.

The `serde_json` dependency was missing because it's used to serialize the duplicate groups into JSON output.

## All Extensions Should Now Build

- ✅ Batch Converter
- ✅ Photo Collage  
- ✅ Duplicate Finder (now fixed)

Run the build script again and all three should compile!
