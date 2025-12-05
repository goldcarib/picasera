# Batch Converter - Quick Start Guide

## ✅ Installation Complete!

The Batch Converter extension is now installed and ready to use.

## 🚀 How to Use

### Step 1: Open Picasera
- Launch or restart Picasera if it's already running

### Step 2: Load Photos
- Import a folder with photos
- Or use your existing photo library

### Step 3: Select Photos
- Click on one or more photos to select them
- Or use multi-select mode (Select button in toolbar)

### Step 4: Open Extensions Menu
- Click the **Extensions button** (puzzle icon 🧩) in the toolbar
- It's located near the Settings button

### Step 5: Choose Batch Convert
- Click **"Batch Convert"** from the extensions menu

### Step 6: Configure Settings
A dialog will appear with these options:

**Output Format** (Required)
- Choose: JPEG, PNG, WebP, TIFF, or BMP
- Default: JPEG

**Quality** (1-100)
- Only applies to JPEG format
- Higher = better quality, larger file size
- Default: 90

**Resize Width** (Optional)
- Leave empty to keep original size
- Enter width in pixels (e.g., 1920)
- Height is calculated automatically to maintain aspect ratio

**Output Folder**
- Default: "source" (same folder as originals)
- Click "Browse" to choose a different folder
- Converted files will be saved here

### Step 7: Convert
- Click **"Convert"** button
- Wait for processing (toast notification will appear)
- Check output folder for converted files

## 📁 Output Files

Converted files are named:
```
original_filename_converted.jpg
```

For example:
- `photo.jpg` → `photo_converted.jpg`
- `IMG_1234.png` → `IMG_1234_converted.png`

## 💡 Tips

- **Batch Processing**: Select multiple photos to convert them all at once
- **Quality vs Size**: Use quality 85-95 for good balance
- **Resize for Web**: Use 1920px width for web-optimized images
- **Format Choice**:
  - JPEG: Best for photos, smaller files
  - PNG: Lossless, supports transparency
  - WebP: Modern format, good compression
  - TIFF: Professional, large files
  - BMP: Uncompressed, very large files

## 🎯 Example Workflows

### Web Optimization
1. Select photos
2. Format: JPEG
3. Quality: 85
4. Resize: 1920
5. Output: Choose web assets folder

### Format Conversion
1. Select PNG photos
2. Format: JPEG
3. Quality: 90
4. Resize: (leave empty)
5. Output: source

### Thumbnail Generation
1. Select photos
2. Format: JPEG
3. Quality: 80
4. Resize: 400
5. Output: Choose thumbnails folder

## ⚠️ Important Notes

- **Original files are never modified** - conversions create new files
- **Existing files are overwritten** - if `filename_converted.jpg` exists, it will be replaced
- **Large batches take time** - converting 100+ photos may take a few minutes
- **Disk space required** - ensure you have enough space for converted files

## 🐛 Troubleshooting

**Extension doesn't appear**
- Restart Picasera
- Check that extension is enabled in Settings

**Settings dialog doesn't show**
- Check browser console (F12) for errors
- Verify settings-schema.json is in extension folder

**Conversion fails**
- Ensure photos are valid image files
- Check output folder is writable
- Look for error message in toast notification

**Files not created**
- Verify output folder path
- Check file permissions
- Ensure enough disk space

## 📊 Performance

Typical conversion times (per photo):
- Format conversion only: < 1 second
- With resize: 1-2 seconds
- Large files (>10MB): 2-5 seconds

## 🔄 Next Steps

Try these other extensions:
- **Photo Collage**: Create grid layouts from multiple photos
- **Duplicate Finder**: Find similar photos in your library

## 📝 Feedback

If you encounter issues or have suggestions, check the console output for detailed error messages.

---

**Enjoy batch converting your photos! 📸**
