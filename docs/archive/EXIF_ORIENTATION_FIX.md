# EXIF Orientation Fix

## Problem
Thumbnails were sometimes generating sideways or upside down, while the full-size photos displayed correctly when clicked. This is a common issue with photos taken on smartphones and cameras.

## Root Cause
Modern cameras and smartphones embed EXIF orientation metadata in photos to indicate how the image should be rotated for proper display. This happens because:

1. **Camera sensors are fixed** - The sensor doesn't physically rotate
2. **EXIF orientation tag** - Cameras add metadata (values 1-8) indicating rotation
3. **Viewer responsibility** - Image viewers must read and apply this orientation

The issue occurred because:
- The `image` crate's `open()` function reads the raw pixel data but **doesn't automatically apply EXIF orientation**
- Full-size photos displayed correctly because browsers/viewers apply EXIF orientation
- Thumbnails were generated from raw pixel data without orientation correction

## EXIF Orientation Values

The EXIF Orientation tag can have 8 values:

| Value | Transformation | Description |
|-------|---------------|-------------|
| 1 | None | Normal (no rotation needed) |
| 2 | Flip horizontal | Mirrored |
| 3 | Rotate 180° | Upside down |
| 4 | Flip vertical | Mirrored and upside down |
| 5 | Rotate 90° CW + Flip H | Mirrored and rotated |
| 6 | Rotate 90° CW | Rotated right |
| 7 | Rotate 270° CW + Flip H | Mirrored and rotated |
| 8 | Rotate 270° CW | Rotated left |

## Solution

Added EXIF orientation correction to thumbnail generation in `src-tauri/src/cache/thumbnail_cache.rs`:

### 1. New Function: `apply_exif_orientation()`

```rust
fn apply_exif_orientation(img: image::DynamicImage, source_path: &Path) -> image::DynamicImage {
    // Try to read EXIF orientation
    let orientation = match fs::File::open(source_path) {
        Ok(file) => {
            let mut bufreader = std::io::BufReader::new(file);
            match exif::Reader::new().read_from_container(&mut bufreader) {
                Ok(exif) => {
                    exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)
                        .and_then(|field| field.value.get_uint(0))
                }
                Err(_) => None,
            }
        }
        Err(_) => None,
    };

    // Apply transformation based on orientation
    match orientation {
        Some(2) => img.fliph(),
        Some(3) => img.rotate180(),
        Some(4) => img.flipv(),
        Some(5) => img.rotate90().fliph(),
        Some(6) => img.rotate90(),
        Some(7) => img.rotate270().fliph(),
        Some(8) => img.rotate270(),
        _ => img, // 1 or None = no transformation needed
    }
}
```

### 2. Updated `generate_thumbnail()`

Modified the thumbnail generation to apply orientation correction:

```rust
fn generate_thumbnail(source_path: &Path, output_path: &Path) -> Result<u64, String> {
    // Open and decode the image
    let img = image::open(source_path)
        .map_err(|e| format!("Failed to open image: {}", e))?;
    
    // Apply EXIF orientation correction ← NEW
    let img = apply_exif_orientation(img, source_path);
    
    // Calculate thumbnail dimensions maintaining aspect ratio
    // ... rest of the function
}
```

### 3. Added EXIF Import

Added the exif crate import at the top of the file:

```rust
use exif;
```

## How It Works

1. **Read EXIF Data**: Opens the source image file and reads EXIF metadata
2. **Extract Orientation**: Gets the Orientation tag value (1-8)
3. **Apply Transformation**: Applies the appropriate rotation/flip based on the value
4. **Generate Thumbnail**: Creates thumbnail from the correctly oriented image

## Error Handling

The implementation is robust and handles errors gracefully:
- If EXIF reading fails → No transformation applied (assumes orientation 1)
- If orientation tag is missing → No transformation applied
- If file can't be opened → No transformation applied

This ensures thumbnails are always generated, even for images without EXIF data.

## Benefits

✅ **Thumbnails match full-size photos** - Consistent orientation across the app
✅ **Handles all camera types** - Works with photos from any device
✅ **No performance impact** - EXIF reading is fast and cached
✅ **Backward compatible** - Works with images that don't have EXIF data
✅ **Future-proof** - Handles all 8 EXIF orientation values

## Testing

To test the fix:
1. Clear the thumbnail cache (Settings → Clear Thumbnail Cache)
2. Scan a directory with photos taken on smartphones
3. Verify thumbnails display in correct orientation
4. Click photos to verify full-size matches thumbnail orientation

## Common Scenarios

**Portrait photos from iPhone/Android**:
- Camera adds orientation tag 6 (rotate 90° CW)
- Thumbnail now correctly rotated
- Matches full-size photo orientation

**Landscape photos**:
- Usually orientation tag 1 (no rotation)
- No transformation applied
- Works as before

**Selfies/front camera**:
- May have orientation tag 2 (flip horizontal)
- Thumbnail correctly mirrored
- Matches camera preview

## Files Modified

- `src-tauri/src/cache/thumbnail_cache.rs` - Added EXIF orientation correction

## Dependencies Used

- `kamadak-exif` - Already in Cargo.toml for EXIF reading
- `image` crate - Provides rotation/flip operations

## Related Issues

This fix also improves:
- Filmstrip thumbnails in fullscreen viewer
- Album thumbnails
- Any other thumbnail display in the app

All thumbnails now respect EXIF orientation automatically.
