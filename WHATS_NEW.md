# What's New - Extension Toolbar & Album Hierarchy

## 🎉 New Features

### Extension Toolbar in Viewer
Access your extensions directly from the fullscreen photo viewer! Look for the Puzzle icon (🧩) in the header toolbar.

**How to use**:
1. Open any photo in fullscreen
2. Click the Puzzle icon in the header
3. Select an extension action
4. Watch the magic happen!


## 🎨 Visual Improvements

### Loading States
- **Spinner on button**: Shows when extension is processing
- **Spinner in menu**: Shows which extension is running
- **Disabled state**: All actions disabled during processing

### Success/Error Notifications
- **Success toast**: "Batch Converter completed successfully (3 photos)"
- **Error toast**: "Photo Collage failed: Invalid image format"
- **Auto-dismiss**: Toasts disappear after 3 seconds

### Helpful Tooltips
- **No photos selected**: When you need to select photos first
- **Requires multiple photos**: For batch operations
- **Processing...**: When extension is running
- **Another extension is processing**: When you need to wait

---

## 🚀 How It Works

### Extension Toolbar

**In Gallery**:
1. Select photos (or none for some extensions)
2. Click Puzzle icon
3. Choose extension action
4. Get instant feedback

**In Viewer**:
1. Open photo in fullscreen
2. Click Puzzle icon
3. Choose extension action
4. Extension processes current photo


## 💡 Tips & Tricks

### Extension Toolbar
- **Wait for completion**: Only one extension can run at a time
- **Check tooltips**: Hover over disabled items to see why
- **Read error messages**: They tell you exactly what went wrong
- **Menu stays open on error**: So you can try again


## 🐛 Known Limitations

### Extension Toolbar
- One extension at a time (no queue)
- No progress bar for individual photos
- No cancellation once started
- Manual retry on errors

## 🔍 Troubleshooting

### Extension Button Not Visible
**Cause**: No extensions installed or enabled
**Fix**: Check Settings > Extensions

### Extensions Not Listed
**Cause**: Wrong hook type in manifest
**Fix**: Ensure manifest has `"type": "toolbar"`

### Albums Not Updating
**Cause**: Scan didn't complete
**Fix**: Wait for scan to finish

---

## 📊 Visual Guide

### Extension Button States
```
Idle:       🧩 (gray, clickable)
Open:       🧩 (white, menu visible)
Processing: ⏳ (spinning, disabled)
```

### Toast Notifications
```
✅ Success: Green checkmark, 3s duration
❌ Error:   Red X, 3s duration, detailed message
ℹ️ Info:    Blue i, 3s duration
```

---

## 🎯 Quick Actions

### Test Extension Toolbar
1. Open fullscreen viewer
2. Look for Puzzle icon in header
3. Click to open menu
4. Try an extension action

### Test Album Hierarchy
1. Scan folder with subfolders
2. Check sidebar for tree structure
3. Click chevrons to expand/collapse
4. Verify indentation shows depth

---

## 📝 Feedback

### What to Report
- Extensions not appearing
- Incorrect disabled states
- Error messages unclear
- Albums not hierarchical
- Performance issues

### Where to Look
- Browser console for errors
- Toast messages for feedback
- Tooltips for disabled reasons
- Console logs for debugging

---

## 🔗 More Information

- **Full Documentation**: `EXTENSION_TOOLBAR_AND_ALBUM_HIERARCHY_FIXES.md`
- **Testing Guide**: `QUICK_TEST_GUIDE.md`
- **Phase 5 Details**: `EXTENSION_TOOLBAR_PHASE_5_COMPLETE.md`
- **Session Summary**: `SESSION_SUMMARY_COMPLETE.md`

---

**Version**: 0.3.1
**Date**: 2026
**Status**: Ready for Testing ✅
