# Design Document

## Overview

This design addresses the critical z-index layering bug in the fullscreen viewer where crop and color grading overlays completely obscure the photo being edited. The solution establishes a clear z-index hierarchy and restructures overlay components to ensure the photo remains visible during all editing operations.

## Architecture

### Current Problem

The current implementation has conflicting z-index values:
- Main viewer container: `z-50`
- Photo image: `z-2` (relative)
- Crop overlay: `z-50` (absolute, covers entire viewport)
- Color grading panel: `z-50` (fixed, covers entire viewport)
- Processing overlay: `z-50`

This causes overlays to sit at the same level as the container, obscuring the photo with their backdrop layers.

### Proposed Solution

Establish a clear z-index hierarchy using semantic constants:

```typescript
const Z_INDEX = {
  VIEWER_BASE: 50,           // Base viewer container
  PHOTO: 51,                 // Photo image (above base)
  CROP_SELECTION: 52,        // Crop selection rectangle
  CROP_CONTROLS: 53,         // Crop buttons and handles
  EDIT_PANEL: 54,            // Side panels (color grading, filters)
  MODAL_BACKDROP: 55,        // Modal backdrops (dims background)
  MODAL_CONTENT: 56,         // Modal content (EXIF, dialogs)
  PROCESSING_OVERLAY: 57,    // Processing spinner overlay
  CONTEXT_MENU: 60,          // Context menus (highest)
};
```

## Components and Interfaces

### 1. FullscreenViewer Component

**Changes:**
- Define z-index constants at the top of the file
- Update main container to use `Z_INDEX.VIEWER_BASE`
- Update photo image to use `Z_INDEX.PHOTO`
- Remove backdrop layers from edit mode overlays
- Position edit panels to the side rather than covering the photo

### 2. CropOverlay Component

**Current Structure:**
```tsx
<div className="absolute inset-0 z-50">
  <div className="absolute inset-0 bg-black/40 backdrop-blur-sm" />
  {/* Crop selection */}
</div>
```

**Proposed Structure:**
```tsx
<div className="absolute inset-0" style={{ zIndex: Z_INDEX.CROP_SELECTION }}>
  {/* NO backdrop - photo should remain fully visible */}
  <div className="absolute border-2 border-white">
    {/* Crop selection rectangle */}
  </div>
  <div style={{ zIndex: Z_INDEX.CROP_CONTROLS }}>
    {/* Crop buttons */}
  </div>
</div>
```

**Key Changes:**
- Remove the `bg-black/40 backdrop-blur-sm` backdrop entirely
- Use semantic z-index constant
- Keep crop selection and controls above photo but without dimming

### 3. ColorGradingPanel Component

**Current Structure:**
```tsx
<div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-sm">
  <div className="w-full max-w-6xl h-[90vh] bg-gray-900/95">
    {/* Panel content */}
  </div>
</div>
```

**Proposed Structure:**
```tsx
<div className="fixed inset-0" style={{ zIndex: Z_INDEX.EDIT_PANEL }}>
  {/* Split layout: photo on left, panel on right */}
  <div className="flex h-full">
    {/* Photo preview area - NO backdrop */}
    <div className="flex-1 flex items-center justify-center bg-black">
      {/* Photo visible here */}
    </div>
    
    {/* Panel on the right */}
    <div className="w-96 bg-gray-900/95 overflow-y-auto">
      {/* Color grading controls */}
    </div>
  </div>
</div>
```

**Key Changes:**
- Remove full-screen backdrop
- Use split layout: photo preview on left, controls on right
- Photo remains fully visible for real-time preview
- Panel uses semantic z-index constant

### 4. FilterPanel Component

**Similar Changes:**
- Remove backdrop overlay
- Position panel to the side (right side)
- Keep photo visible for real-time filter preview
- Use semantic z-index constant

## Data Models

### Z-Index Constants

```typescript
// src/components/viewer/zIndexConstants.ts
export const VIEWER_Z_INDEX = {
  VIEWER_BASE: 50,
  PHOTO: 51,
  CROP_SELECTION: 52,
  CROP_CONTROLS: 53,
  EDIT_PANEL: 54,
  MODAL_BACKDROP: 55,
  MODAL_CONTENT: 56,
  PROCESSING_OVERLAY: 57,
  CONTEXT_MENU: 60,
} as const;

export type ViewerZIndex = typeof VIEWER_Z_INDEX[keyof typeof VIEWER_Z_INDEX];
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Photo visibility during crop mode

*For any* photo being edited in crop mode, the photo SHALL remain fully visible (opacity 1.0) beneath the crop selection overlay.

**Validates: Requirements 1.1, 1.2, 1.3**

### Property 2: Photo visibility during color grading

*For any* photo being edited in color grading mode, the photo SHALL be visible in a preview area with real-time adjustments applied.

**Validates: Requirements 2.1, 2.2, 2.3**

### Property 3: Z-index hierarchy consistency

*For any* combination of active overlays, the z-index values SHALL follow the defined hierarchy where photo (51) < crop (52-53) < edit panels (54) < modals (55-56) < processing (57) < context menu (60).

**Validates: Requirements 3.1, 3.2, 3.3**

### Property 4: Backdrop positioning

*For any* backdrop element, it SHALL NOT cover the photo editing area when in an active editing mode (crop, filter, color grading).

**Validates: Requirements 1.4, 2.4, 3.4**

## Error Handling

### Invalid Z-Index Values

- If a component attempts to use a z-index outside the defined hierarchy, log a warning in development mode
- Provide clear error messages indicating which component violated the hierarchy

### Layout Conflicts

- If edit panels cannot fit alongside the photo (very small screens), gracefully degrade to overlay mode with reduced backdrop opacity
- Provide minimum width requirements for split-layout editing modes

## Testing Strategy

### Unit Tests

1. **Z-Index Constant Tests**
   - Verify all constants are defined and in correct order
   - Verify no duplicate values in the hierarchy

2. **Component Rendering Tests**
   - Verify CropOverlay renders without backdrop
   - Verify ColorGradingPanel uses split layout
   - Verify FilterPanel positions correctly

### Manual Testing

1. **Crop Mode Testing**
   - Activate crop mode and verify photo is fully visible
   - Drag crop handles and verify photo remains visible
   - Test on various photo sizes and aspect ratios

2. **Color Grading Testing**
   - Activate color grading and verify photo preview is visible
   - Adjust sliders and verify real-time preview works
   - Test panel scrolling doesn't affect photo visibility

3. **Mode Switching Testing**
   - Switch between crop, filter, and color grading modes
   - Verify no visual glitches or z-index conflicts
   - Test with EXIF panel, context menu, and other overlays

4. **Responsive Testing**
   - Test on various window sizes
   - Verify graceful degradation on small screens
   - Test fullscreen mode transitions

### Visual Regression Testing

- Capture screenshots of each editing mode
- Compare against baseline to detect unintended visual changes
- Verify photo visibility in all modes

## Implementation Notes

### Migration Strategy

1. Create z-index constants file
2. Update FullscreenViewer to use constants
3. Update CropOverlay (remove backdrop)
4. Update ColorGradingPanel (split layout)
5. Update FilterPanel (side panel)
6. Test each change incrementally

### Performance Considerations

- Split layout for color grading may require rendering photo twice (once in main viewer, once in panel)
- Consider using CSS transforms for efficient rendering
- Ensure real-time preview doesn't cause performance issues

### Accessibility

- Ensure keyboard navigation works in all editing modes
- Provide clear focus indicators for crop handles and controls
- Maintain ARIA labels for all interactive elements

## Alternative Approaches Considered

### Approach 1: Lower Z-Index for Backdrops

**Pros:** Minimal code changes
**Cons:** Backdrops would still dim the photo, reducing visibility

### Approach 2: Transparent Backdrops

**Pros:** Simple fix
**Cons:** Doesn't solve the fundamental layout issue; photo still partially obscured

### Approach 3: Modal-Style Editing (Chosen)

**Pros:** 
- Photo remains fully visible
- Clear separation between photo and controls
- Industry standard (Lightroom, Photoshop)

**Cons:** 
- Requires more significant refactoring
- May need responsive handling for small screens

## Future Enhancements

1. **Responsive Editing Modes**
   - Detect screen size and adapt layout
   - Provide collapsible panels for small screens

2. **Picture-in-Picture Preview**
   - Show small preview of original photo during editing
   - Allow before/after comparison

3. **Customizable Panel Positions**
   - Allow users to position edit panels left or right
   - Remember user preferences

4. **Keyboard Shortcuts for Z-Index Debugging**
   - Dev mode shortcut to visualize z-index layers
   - Highlight z-index conflicts in development
