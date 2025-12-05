# Batch Converter Extension - Installation Instructions

## ✅ Build Complete

The batch-converter extension has been successfully built!

## 📦 Installation Steps

### Option 1: Automatic Installation (Recommended)

Run this command from the project root:

```powershell
.\extensions\install-batch-converter.bat
```

### Option 2: Manual Installation

1. **Create the extension directory:**
```powershell
mkdir "$env:LOCALAPPDATA\picasera\extensions\com.picasera.batch-converter" -Force
```

2. **Copy the executable:**
```powershell
copy "extensions\batch-converter\target\release\batch-converter.exe" "$env:LOCALAPPDATA\picasera\extensions\com.picasera.batch-converter\"
```

3. **Copy the manifest:**
```powershell
copy "extensions\batch-converter\manifest.json" "$env:LOCALAPPDATA\picasera\extensions\com.picasera.batch-converter\"
```

4. **Copy the settings schema:**
```powershell
copy "extensions\batch-converter\settings-schema.json" "$env:LOCALAPPDATA\picasera\extensions\com.picasera.batch-converter\"
```

## 📍 Installation Location

The extension will be installed to:
```
C:\Users\marcs\AppData\Local\picasera\extensions\com.picasera.batch-converter\
```

## 🧪 Testing the Extension

1. **Restart Picasera** (if it's running)

2. **Load some photos** into your library

3. **Select one or more photos**

4. **Click the Extensions button** (puzzle icon) in the toolbar

5. **Click "Batch Convert"** from the menu

6. **Settings dialog should appear** with:
   - Output Format dropdown (JPEG, PNG, WebP, TIFF, BMP)
   - Quality slider (1-100)
   - Resize Width (optional)
   - Output Folder with Browse button

7. **Configure settings and click "Convert"**

8. **Check for converted files** in the output location

## 🎯 Expected Results

- Settings dialog appears when you click "Batch Convert"
- All fields render correctly
- Validation works (required fields, min/max values)
- Browse button opens folder picker
- Conversion creates new files with "_converted" suffix
- Success toast appears after conversion
- Files are created in the specified output folder

## 🐛 Troubleshooting

### Extension doesn't appear in menu
- Check that files are in the correct location
- Restart Picasera
- Check console for errors (F12 in dev mode)

### Settings dialog doesn't appear
- Check that `settings-schema.json` is in the extension folder
- Check browser console for errors
- Verify JSON is valid

### Conversion fails
- Check that input photos are valid image files
- Check that output folder exists and is writable
- Check extension console output (stderr)

### Files not created
- Verify output folder path is correct
- Check file permissions
- Look for error messages in toast notification

## 📝 Notes

- Converted files are saved with "_converted" suffix
- Original files are never modified
- Default output folder is "source" (same as original)
- Quality setting only applies to JPEG format
- Resize maintains aspect ratio (height calculated automatically)

## 🔄 Rebuilding After Changes

If you modify the extension code:

```powershell
cd extensions\batch-converter
cargo build --release
cd ..\..
.\extensions\install-batch-converter.bat
```

Then restart Picasera to load the updated extension.
