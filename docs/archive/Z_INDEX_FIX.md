# Z-Index Fix for Info Icon

## Issue
The Info icon button in the FullscreenViewer header was not clickable, likely due to z-index stacking context issues.

## Root Cause
The z-index hierarchy was not properly configured:
- Header had `z-10`
- ExifPanel had no explicit z-index
- Keyboard hints tooltip had no explicit z-index
- This created stacking context issues where elements could overlap and block interactions

## Solution
Updated z-index values to create a proper stacking hierarchy:

### Z-Index Hierarchy (from lowest to highest)
1. **Header**: `z-20` - Contains navigation and tool buttons
2. **ExifPanel**: `z-30` - Slides in from right side
3. **Keyboard hints tooltip**: `z-30` - Appears at bottom center
4. **Filmstrip**: `z-30` - Appears at bottom
5. **FilterPanel**: `z-50` - Edit mode overlay
6. **CropOverlay**: `z-50` - Edit mode overlay
7. **Processing overlay**: `z-50` - Blocks all interaction during processing

## Changes Made

### src/components/viewer/FullscreenViewer.tsx
- Updated header from `z-10` to `z-20`
- Added `z-30` to keyboard hints tooltip

### src/components/viewer/ExifPanel.tsx
- Added `z-30` to both the empty state and normal state divs
- Ensures ExifPanel appears above header but below edit overlays

## Testing
- Info button should now be clickable
- ExifPanel should slide in properly without blocking header buttons
- Keyboard hints should appear above all other UI elements except edit overlays
- All interactive elements should remain accessible

## Notes
The z-index values follow a logical hierarchy:
- Base UI (header, filmstrip): 20-30
- Panels and tooltips: 30
- Edit modes and blocking overlays: 50

This ensures proper layering while maintaining accessibility of all interactive elements.
