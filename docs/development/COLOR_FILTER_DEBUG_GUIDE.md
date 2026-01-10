# Color Filter Debug Guide

## Issue Analysis

The color filtering system appears to be correctly implemented, but may not be working due to missing color data. Here's how to debug:

## Code Flow Summary

1. **Frontend**: `ColorFilter.tsx` component provides UI for color selection
2. **Filtering Logic**: `useFilteredPhotos.ts` hook filters photos by color using `matchesColor()` function
3. **Backend**: Color data is stored in `photo_colors` table and loaded via `get_photos()` method
4. **Color Extraction**: Colors are extracted via `reindex_colors` command and stored in database

## Debugging Steps

### Step 1: Check if Photos Have Color Data

Open the browser console and run this in the GalleryView:

```javascript
// Check how many photos have color data
const photosWithColors = photos.filter(p => p.dominant_colors && p.dominant_colors.length > 0);
console.log(`Photos with colors: ${photosWithColors.length} / ${photos.length}`);

// Show sample colors from first few photos
photosWithColors.slice(0, 5).forEach((p, i) => {
  console.log(`Photo ${i + 1}:`, p.dominant_colors.map(c => `RGB(${c.r},${c.g},${c.b})`));
});
```

### Step 2: Check Color Extraction Status

In the Settings > Color Filtering section, check:
- How many photos have color data extracted
- If color extraction is running or completed

### Step 3: Manual Color Extraction

If photos don't have color data:
1. Go to Settings > Color Filtering
2. Click "Extract Colors Now" 
3. Wait for extraction to complete
4. Try color filtering again

### Step 4: Test Color Filtering Logic

In browser console, test the filtering logic:

```javascript
// Test color matching with sample data
const testPhoto = {
  dominant_colors: [
    { r: 255, g: 0, b: 0 },    // Red
    { r: 0, g: 255, b: 0 },    // Green  
    { r: 0, g: 0, b: 255 }     // Blue
  ]
};

const targetRed = { r: 250, g: 10, b: 10 };
const threshold = 70;

// This should return true if logic works
console.log('Should match red:', matchesColorTest(testPhoto.dominant_colors, targetRed, threshold));
```

### Step 5: Check Database Directly

If you have database access, check:

```sql
-- Count photos with color data
SELECT COUNT(DISTINCT photo_path) FROM photo_colors;

-- Sample color data
SELECT photo_path, r, g, b FROM photo_colors LIMIT 10;

-- Photos without color data
SELECT COUNT(*) FROM photos 
WHERE path NOT IN (SELECT DISTINCT photo_path FROM photo_colors);
```

## Common Issues & Solutions

### Issue 1: No Color Data Extracted
**Symptoms**: `hasColorData` is false, color filter shows extraction message
**Solution**: Run color extraction in Settings > Color Filtering

### Issue 2: Color Extraction Failed
**Symptoms**: Extraction runs but no colors are saved
**Solution**: Check console for errors, ensure photos are accessible

### Issue 3: Filtering Logic Error
**Symptoms**: Photos have colors but filtering doesn't work
**Solution**: Check browser console for filtering debug logs when applying color filter

### Issue 4: UI State Issues
**Symptoms**: Color filter appears to work but photos don't update
**Solution**: Check if `useFilteredPhotos` hook is being called with correct parameters

## Debug Logging

The `useFilteredPhotos` hook includes debug logging when color filter is active. Check browser console for:

```
🎨 Color Filter Active:
  Target: RGB(255, 0, 0)
  Threshold: 70% (max distance: 105.0)
  Photos with color data: 150 / 200
  Sample colors from first 3 photos:
    Photo 1: RGB(255,255,255), RGB(200,200,200)
    Photo 2: RGB(100,150,200), RGB(50,75,100)
  ✓ Matches found: 25
```

## Quick Fix Commands

If color extraction is the issue, you can trigger it via browser console:

```javascript
// Start color extraction
const { startColorExtraction } = useTauri();
startColorExtraction();

// Check extraction status
const { getColorExtractionStatus } = useTauri();
getColorExtractionStatus().then(status => console.log(status));
```

## Expected Behavior

When working correctly:
1. Color filter button shows color dot when active
2. Clicking color swatches immediately filters photos
3. Threshold slider adjusts results in real-time
4. Console shows debug logs with match counts
5. Photo grid updates to show only matching photos

If any of these steps fail, the issue is likely in that specific component.