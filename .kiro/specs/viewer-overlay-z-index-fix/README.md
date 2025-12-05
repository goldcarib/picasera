# Viewer Overlay Z-Index Fix

## Problem

When users activate crop mode or advanced color grading in the fullscreen viewer, the photo becomes completely obscured by dark overlays, making it impossible to see what they're editing.

## Root Cause

Conflicting z-index values where overlays (z-50) sit at the same level as the viewer container (z-50), causing their backdrop layers to cover the photo (z-2).

## Solution

1. **Establish clear z-index hierarchy** using semantic constants
2. **Remove backdrop overlays** from editing modes (crop, color grading, filters)
3. **Refactor ColorGradingPanel** to use split layout (photo left, controls right)
4. **Position FilterPanel** as a side panel instead of full-screen overlay
5. **Update all components** to use the new z-index constants

## Z-Index Hierarchy

```
50 - Viewer base container
51 - Photo image
52 - Crop selection
53 - Crop controls
54 - Edit panels (color grading, filters)
55 - Modal backdrops
56 - Modal content (EXIF, dialogs)
57 - Processing overlay
60 - Context menus
```

## Implementation Status

- [x] Requirements defined
- [x] Design completed
- [x] Tasks created
- [ ] Implementation pending

## Files to Modify

- `src/components/viewer/FullscreenViewer.tsx`
- `src/components/viewer/CropOverlay.tsx`
- `src/components/color-grading/ColorGradingPanel.tsx`
- `src/components/viewer/FilterPanel.tsx`

## Files to Create

- `src/components/viewer/zIndexConstants.ts`

## Testing Checklist

- [ ] Crop mode: photo fully visible
- [ ] Color grading: split layout with photo preview
- [ ] Filter mode: side panel with photo visible
- [ ] Mode switching: no z-index conflicts
- [ ] Other overlays: proper layering maintained
- [ ] Responsive: works on various screen sizes

## Next Steps

To start implementation, open `tasks.md` and click "Start task" on task 1.
