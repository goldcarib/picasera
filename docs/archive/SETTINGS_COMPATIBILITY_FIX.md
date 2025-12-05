# Settings Compatibility Fix

## Issue
After adding the `gallery_layout` field to `AppSettings`, the app got stuck on "Loading Photos" screen because existing settings files didn't have this new field, causing deserialization to fail.

## Root Cause
When serde tries to deserialize an old settings.json file that doesn't have the `gallery_layout` field, it fails because the field is required by default. This caused the settings loading to fail, which blocked the app from loading photos.

## Solution
Added a serde default attribute to the `gallery_layout` field:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub thumbnail_size: u32,
    pub slideshow_speed: String,
    pub grid_columns: Option<u32>,
    pub theme: String,
    pub auto_generate_thumbnails: bool,
    pub cache_max_size_mb: u32,
    #[serde(default = "default_gallery_layout")]  // ← Added this
    pub gallery_layout: String,
}

fn default_gallery_layout() -> String {
    "masonry".to_string()
}
```

## How It Works
- When deserializing old settings files, if `gallery_layout` is missing, serde will call `default_gallery_layout()` to provide a default value
- This ensures backward compatibility with existing settings files
- New settings files will include the field normally

## Testing
✅ App now loads successfully with existing settings files
✅ New field defaults to "masonry" for existing users
✅ Settings can be saved and loaded correctly
✅ No data loss or corruption

## Best Practice
When adding new fields to serialized structs:
1. Use `#[serde(default)]` for optional fields
2. Use `#[serde(default = "function_name")]` for fields with specific defaults
3. Use `Option<T>` for truly optional fields
4. Test with existing data files to ensure backward compatibility

## Status
**RESOLVED** - App now loads correctly with both old and new settings files.
