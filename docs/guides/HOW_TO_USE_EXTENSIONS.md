# How to Use Extensions - Quick Guide

## 🚀 Quick Start

### Step 1: Enable an Extension
1. Open **Settings** (gear icon)
2. Click **Extensions** tab
3. Click on an extension (e.g., "Batch Converter")
4. Click the **Enable** button (turns green when enabled)

### Step 2: Use the Extension

Once enabled, extensions appear in **3 places**:

## 📍 Where to Find Extensions

### 1. Tools Menu (Main Menu Bar)
- Look for a **Tools** menu in your main menu bar
- Enabled extensions appear here
- Example: "Batch Converter..." will be listed

**How to use:**
1. Click **Tools** in menu bar
2. Click **"Batch Converter..."**
3. Extension runs on your photos

### 2. Context Menu (Right-Click)
- Right-click on selected photos in the gallery
- Extensions appear at the bottom of the context menu

**How to use:**
1. Select one or more photos
2. Right-click on a selected photo
3. Look for extension options at the bottom
4. Click "Convert Selected..." or similar

### 3. Toolbar (Quick Access Buttons)
- Some extensions add buttons to the main toolbar
- Look for new buttons with icons

**How to use:**
1. Select photos (if required)
2. Click the extension button in toolbar
3. Extension executes

## 📦 Built-in Extensions

### Batch Converter
**What it does:** Converts photos to different formats (JPEG, PNG, WebP, TIFF)

**How to access:**
- **Tools Menu**: Tools → "Batch Convert..."
- **Context Menu**: Select photos → Right-click → "Convert Selected..."

**How to use:**
1. Enable in Settings → Extensions
2. Select photos you want to convert
3. Right-click → "Convert Selected..."
4. Choose format and settings
5. Extension creates converted copies

**Permissions needed:**
- Read Photos (to access originals)
- Create Photos (to save converted files)

---

### Duplicate Finder
**What it does:** Finds near-duplicate photos using perceptual hashing

**How to access:**
- **Tools Menu**: Tools → "Find Duplicates..."

**How to use:**
1. Enable in Settings → Extensions
2. Go to Tools → "Find Duplicates..."
3. Extension scans all photos
4. Shows groups of similar photos
5. You can delete duplicates

**Settings:**
- Similarity threshold (0-100%)
- Higher = more strict matching
- Lower = finds more potential duplicates

**Permissions needed:**
- Read Photos
- Read Metadata

---

### Photo Collage
**What it does:** Creates photo collages with grid layouts (2x2, 3x3, etc.)

**How to access:**
- **Tools Menu**: Tools → "Create Collage..."
- **Context Menu**: Select photos → Right-click → "Create Collage from Selected..."

**How to use:**
1. Enable in Settings → Extensions
2. Select 4-9 photos
3. Right-click → "Create Collage from Selected..."
4. Choose layout (2x2, 3x3)
5. Extension creates high-res collage

**Permissions needed:**
- Read Photos
- Create Photos

## ⚙️ Extension Settings

Some extensions have configurable settings:

1. Go to Settings → Extensions
2. Click on an extension
3. Scroll down to "Settings" section
4. Edit JSON settings
5. Click "Save Settings"

**Example settings:**
```json
{
  "quality": 90,
  "format": "jpeg",
  "resize": false
}
```

## 🔍 Troubleshooting

### Extension Not Appearing in Menus
**Problem:** Enabled extension doesn't show in Tools menu

**Solutions:**
1. Make sure extension is **Enabled** (green button)
2. Restart the application
3. Check if extension requires photo selection
4. Look in the correct location (Tools menu vs Context menu)

### Extension Takes Long to Load
**Problem:** Extensions tab loads slowly

**Why:** Extensions are discovered and validated on first load

**Solutions:**
- Wait a few seconds on first open
- Subsequent opens will be faster
- Extensions are cached after first load

### "Please Select Photos First"
**Problem:** Extension shows this error

**Why:** Extension requires photo selection

**Solution:**
1. Select one or more photos in gallery
2. Then run the extension
3. Check extension details for selection requirements:
   - "none" = no selection needed
   - "single" = exactly 1 photo
   - "multiple" = 1 or more photos

### Extension Fails to Execute
**Problem:** Extension shows error message

**Solutions:**
1. Check permissions are approved
2. Verify photos are accessible
3. Check extension logs (stderr)
4. Try with fewer photos
5. Restart application

## 💡 Tips

### Performance
- Disable unused extensions
- Process photos in smaller batches
- Monitor resource usage

### Organization
- Keep only needed extensions enabled
- Check extension descriptions before enabling
- Review permissions carefully

### Security
- Only enable extensions you trust
- Review high-risk permissions (🔴 red)
- Built-in extensions are safe

## 🎯 Common Workflows

### Convert Multiple Photos
1. Select photos in gallery
2. Right-click → "Convert Selected..."
3. Choose format and quality
4. Wait for completion
5. Find converted files in output folder

### Find and Remove Duplicates
1. Tools → "Find Duplicates..."
2. Wait for scan to complete
3. Review duplicate groups
4. Select duplicates to delete
5. Confirm deletion

### Create Photo Collage
1. Select 4-9 photos
2. Right-click → "Create Collage from Selected..."
3. Choose grid layout
4. Wait for generation
5. Collage saved to output folder

## 📝 Summary

**To use Batch Converter:**
1. Settings → Extensions → Enable "Batch Converter"
2. Select photos in gallery
3. Right-click → "Convert Selected..."
4. Done!

**Key Points:**
- Extensions must be **enabled** first
- Look in **Tools menu** or **right-click context menu**
- Some require **photo selection**
- Check **permissions** before enabling
- **Built-in extensions** are safe and ready to use

---

**Need more help?** Check the full user guide in `EXTENSION_SYSTEM_USER_GUIDE.md`
