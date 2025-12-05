# Disabled AI Features - Not Ready for Production

## Summary

Disabled non-working AI features to improve user experience and reduce confusion. These features can be re-enabled once they're fully implemented and tested.

## Changes Made

### 1. FullscreenViewer - Removed Face Tagging Button ✅
**File:** `src/components/viewer/FullscreenViewer.tsx`

- Commented out the "Tag faces" button (Users icon)
- Removed "T - Tag faces" from keyboard shortcuts help
- Kept the underlying functionality intact for future use

**What users see:**
- No face tagging button in photo viewer toolbar
- Keyboard shortcut 'T' no longer mentioned in help

### 2. GalleryView - Removed Person Filter ✅
**File:** `src/components/GalleryView.tsx`

- Commented out the PersonFilter component
- Removed unused import
- Filter logic remains in place but UI is hidden

**What users see:**
- No "Filter By Person" button in the filter bar
- Person filter chips won't appear

### 3. Settings - Removed AI Features Tab ✅
**File:** `src/components/Settings.tsx`

- Commented out the "AI Features" tab from the tab list
- Commented out the AIFeaturesTab component rendering
- Removed unused imports (Palette icon, AIFeaturesTab)

**What users see:**
- No "AI Features" tab in Settings
- Settings tabs now go: General → Display → Performance → Indexing → Extensions → About

### 4. Indexing Tab - Removed Location Section ✅
**File:** `src/components/settings/IndexingTab.tsx`

- Commented out the LocationIndexingSection component
- Color indexing section remains visible and functional

**What users see:**
- Only "Color Extraction" section in Indexing tab
- No location/country extraction options

## Features Still Disabled in Code (Not Removed)

These features remain in the codebase but are hidden from users:

1. **Face Detection & Tagging**
   - Backend: Face detection worker, face database
   - Frontend: FaceTagging component, PersonFilter component
   - Status: Code exists but UI is hidden

2. **Location Extraction**
   - Backend: Reverse geocoding, country extraction
   - Frontend: LocationFilter (still visible), LocationIndexingSection (hidden)
   - Status: LocationFilter button still shows but indexing UI is hidden

3. **Object Detection**
   - Backend: Object detection worker
   - Frontend: ObjectOverlay, ManualObjectTagging
   - Status: Still accessible in viewer (O key) - consider disabling if not working

4. **Activity Tagging**
   - Backend: Activity suggestions
   - Frontend: ActivitySuggestions, ActivityFilter
   - Status: Still accessible in viewer (A key) - consider disabling if not working

## Working Features (Not Disabled)

These features remain fully functional:

✅ **Color Extraction & Filtering** - Works, visible in Indexing tab
✅ **Location Filtering** - Filter button still visible (uses existing country data)
✅ **Activity Filtering** - Filter button still visible (uses existing activity data)
✅ **Aspect Ratio Filtering** - Works
✅ **Date Filtering** - Works
✅ **Album Management** - Works

## To Re-Enable Features

When these features are ready, simply:

1. Uncomment the relevant sections in the files listed above
2. Re-add the imports
3. Test thoroughly before deploying

## Additional Recommendations

Consider also disabling if not working:

1. **Object Detection Button** in FullscreenViewer (O key)
   - Line ~1083: Object detection button
   - Line ~1386: "O - Object detection" in keyboard hints

2. **Activity Suggestions Button** in FullscreenViewer (A key)
   - Line ~1095: Activity suggestions button
   - Line ~1387: "A - Activity suggestions" in keyboard hints

3. **Activity Filter** in GalleryView
   - Similar to PersonFilter, could be hidden if not working

Let me know if you want me to disable these as well!

## Files Modified

1. ✅ `src/components/viewer/FullscreenViewer.tsx`
2. ✅ `src/components/GalleryView.tsx`
3. ✅ `src/components/Settings.tsx`
4. ✅ `src/components/settings/IndexingTab.tsx`

## Testing Checklist

- [ ] Open photo viewer - no face tagging button
- [ ] Check filter bar - no person filter button
- [ ] Open Settings - no AI Features tab
- [ ] Open Settings → Indexing - only Color Extraction section visible
- [ ] Verify color filtering still works
- [ ] Verify location filter button still shows (uses existing data)
- [ ] Verify activity filter button still shows (uses existing data)
