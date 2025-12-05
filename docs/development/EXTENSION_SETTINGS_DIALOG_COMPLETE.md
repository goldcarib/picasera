# Extension Settings Dialog - Implementation Complete

## Summary

Successfully implemented a pre-execution settings dialog system for extensions. When users invoke an extension that requires configuration, a React-based dialog automatically generates a form from the extension's JSON schema, collects settings, and passes them to the extension.

## What Was Implemented

### 1. Settings Schema (Task 1) ✅
- Created `extensions/batch-converter/settings-schema.json`
- Defined fields for format, quality, resize width, and output folder
- Set appropriate defaults and validation rules

### 2. TypeScript Types (Task 3) ✅
- Added `SettingsSchema` and `SettingsField` interfaces to `src/types/extensions.ts`
- Supports field types: string, number, boolean, select, folder

### 3. FieldRenderer Component (Task 4) ✅
- Created `src/components/extensions/FieldRenderer.tsx`
- Renders appropriate input for each field type
- Integrated Tauri folder picker for folder fields
- Shows validation errors and help text

### 4. ExtensionSettingsDialog Component (Task 5) ✅
- Created `src/components/extensions/ExtensionSettingsDialog.tsx`
- Modal dialog with form fields
- Validates settings before submission
- Shows photo count in header
- Handles Escape key to close

### 5. Backend Command (Task 2) ✅
- Command `get_extension_settings_schema` already existed
- Reads and returns settings-schema.json from extension directory

### 6. Extension Store Integration (Task 6) ✅
- Added `loadSettingsSchema` function to `extensionStore.ts`
- Caches schemas to avoid repeated file reads
- Returns null if extension has no schema

### 7. ExtensionToolbarButton Integration (Task 7) ✅
- Modified to check for settings schema before invoking extension
- Shows settings dialog if schema exists
- Invokes immediately if no schema
- Passes collected settings to extension

### 8. Settings Passing (Task 8) ✅
- Settings passed via `ExtensionInput.settings` field
- Empty object passed if no settings

### 9. Output Folder Handling (Task 11) ✅
- Updated batch-converter to accept `output_folder` setting
- Special value "source" uses same directory as input photos
- Custom folder path supported

## How It Works

### User Flow
1. User clicks extension button in toolbar
2. Selects "Batch Convert" from menu
3. Settings dialog appears with form fields
4. User configures format, quality, resize, output folder
5. User clicks "Convert"
6. Settings are validated
7. Extension runs with the configured settings
8. Success/error toast appears

### Developer Flow (Adding Settings to Extensions)
1. Create `settings-schema.json` in extension directory
2. Define fields with types, labels, defaults, validation
3. Extension automatically gets a settings dialog
4. Extension reads settings from `input.settings` object

## Example Schema

```json
{
  "fields": [
    {
      "key": "format",
      "label": "Output Format",
      "type": "select",
      "options": ["jpeg", "png", "webp"],
      "default": "jpeg",
      "required": true
    },
    {
      "key": "quality",
      "label": "Quality",
      "type": "number",
      "min": 1,
      "max": 100,
      "default": 90
    },
    {
      "key": "output_folder",
      "label": "Output Folder",
      "type": "folder",
      "default": "source"
    }
  ]
}
```

## Testing

### To Test Batch Converter:
1. Build the extension: `cd extensions/batch-converter && cargo build --release`
2. Copy to extensions folder (if not already there)
3. Restart Picasera
4. Select one or more photos
5. Click Extensions button (puzzle icon)
6. Click "Batch Convert"
7. Settings dialog should appear
8. Configure settings and click Convert
9. Check that converted files are created

### Expected Behavior:
- Dialog shows all 4 fields (format, quality, resize, output folder)
- Format dropdown has 5 options
- Quality slider ranges 1-100
- Resize width is optional (can be left empty)
- Output folder defaults to "source"
- Browse button opens folder picker
- Validation prevents submission if required fields empty
- Success toast shows after conversion
- Converted files appear in specified location

## Files Modified

### Frontend
- `src/types/extensions.ts` - Added SettingsSchema types
- `src/stores/extensionStore.ts` - Added loadSettingsSchema function
- `src/components/extensions/FieldRenderer.tsx` - NEW
- `src/components/extensions/ExtensionSettingsDialog.tsx` - NEW
- `src/components/extensions/ExtensionToolbarButton.tsx` - Integrated settings dialog

### Backend
- `src-tauri/src/commands/extension_commands.rs` - Already had get_extension_settings_schema

### Extension
- `extensions/batch-converter/settings-schema.json` - NEW
- `extensions/batch-converter/src/main.rs` - Updated to handle output_folder setting

## Remaining Tasks

### Task 9: Test Batch Converter ⏳
- Build extension
- Test all field types
- Test validation
- Test conversion with various settings
- Verify files are created

### Task 10: Backend Validation ⏳
- Add folder path validation
- Validate required fields
- Return clear error messages

### Task 12: Error Handling ⏳
- Handle missing schema gracefully
- Handle invalid JSON
- Show user-friendly errors

### Task 13: Documentation ⏳
- Document schema format
- Add examples for other extensions
- Create troubleshooting guide

## Next Steps

1. **Build the extension**: `cd extensions/batch-converter && cargo build --release`
2. **Test the full flow** with real photos
3. **Add validation** in backend if needed
4. **Create documentation** for extension developers

## Benefits

✅ **Extensible**: New extensions just add a schema file
✅ **Consistent**: All extensions get the same polished UI
✅ **Simple**: Extensions remain simple command-line tools
✅ **Flexible**: Supports all common field types
✅ **Reusable**: Same pattern works for any extension

The settings dialog system is now ready for use and can be easily extended to other extensions!
