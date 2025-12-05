# Viewer UI Consistency Fixes

## Changes Made

### 1. Removed Object Detection and Activity Tags Buttons
**File**: `src/components/viewer/FullscreenViewer.tsx`

Removed two toolbar buttons from the fullscreen viewer:
- Object Detection Tags button (with grid icon)
- Activity Tags button (with lightbulb icon)

These buttons were cluttering the toolbar and the features are not core to the viewing experience.

### 2. Fixed Color Grading Panel Height
**File**: `src/components/color-grading/ColorGradingPanel.tsx`

Changed the Color Grading panel from full-screen overlay to a floating panel similar to the Adjust Filters panel:

**Before**:
- Used `fixed inset-0 flex` layout taking up entire screen
- Split screen with photo on left, controls on right
- Controls panel was full height with `border-l` (left border only)

**After**:
- Uses `absolute right-4 top-20 bottom-20` positioning
- Floating panel with `w-[420px]` width
- Has `border` (all sides) and `rounded-xl` for consistent styling
- Uses `bg-black/40` background (40% opacity) matching FilterPanel
- Matches the FilterPanel design pattern exactly
- More readable and doesn't dominate the screen
- Comparison overlay now positioned separately with lower z-index

### 3. Fixed Filmstrip Z-Index to Appear Above Photo
**Files**: `src/components/viewer/FullscreenViewer.tsx`, `src/components/viewer/Filmstrip.tsx`

Fixed the filmstrip to appear visually in front of the photo:

**Before**:
- Filmstrip had hardcoded `z-30` which was below the photo's `z-index: 51`
- Appeared visually behind the photo

**After**:
- Filmstrip now uses `VIEWER_Z_INDEX.CROP_CONTROLS` (z-index: 53)
- Properly imports z-index constants for consistency
- Appears visually above the photo as intended
- Better visual hierarchy and easier to access

### 4. Changed Default Zoom Level to 75%
**File**: `src/components/viewer/FullscreenViewer.tsx`

Changed the default zoom level when opening photos:

**Before**:
- Photos opened at 100% zoom (level: 1.0)
- Fit to screen mode also used 100%

**After**:
- Photos now open at 75% zoom (level: 0.75)
- Fit to screen mode (Ctrl+0) uses 75%
- Actual size mode (Ctrl+1) still uses 100%
- Double-click still zooms to 100% actual size
- Provides better overview of the photo on initial view

## Visual Impact

These changes improve the viewer UI consistency:
1. Cleaner toolbar with fewer buttons
2. Color grading panel matches the design pattern of other adjustment panels
3. Filmstrip is more prominent and accessible above the photo
4. Photos open at a more comfortable 75% zoom level for better overview

## Testing

All changes compile without TypeScript errors. The viewer should now have:
- A cleaner, less cluttered toolbar
- A more readable color grading panel that doesn't take over the entire screen
- Better filmstrip positioning for easier photo navigation
