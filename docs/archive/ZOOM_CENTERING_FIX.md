# Zoom Centering Fix

## Problem
When zooming out in the fullscreen viewer, images would end up in weird positions (typically upper-left corner) instead of staying centered on screen. This made the zoom-out experience disorienting and unprofessional.

## Root Cause
The zoom implementation was applying pan offsets even when zoomed out (zoom level < 1.0). The transform was:
```typescript
transform: `scale(${zoomState.level}) translate(${panState.offsetX / zoomState.level}px, ${panState.offsetY / zoomState.level}px)`
```

When zoomed out, these translate values would move the image off-center, causing it to appear in the corner or partially off-screen.

## Solution
Implemented automatic pan reset when zooming out to or below 100% (zoom level <= 1.0). This ensures the image always stays centered when at or below actual size.

## Changes Made

### 1. handleZoomOut - Reset Pan When Zooming Out
```typescript
const handleZoomOut = () => {
  const newLevel = Math.max(zoomState.level - ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.minZoom);
  if (newLevel !== zoomState.level) {
    setZoomState(prev => ({ ...prev, fitToScreen: false }));
    animateZoom(zoomState.level, newLevel);
    
    // Reset pan when zooming out to keep image centered
    if (newLevel <= 1.0) {
      setPanState({
        offsetX: 0,
        offsetY: 0,
        dragging: false,
        dragStartX: 0,
        dragStartY: 0,
      });
    }
  }
};
```

### 2. handleZoomIn - Reset Pan When Crossing 100% Threshold
```typescript
const handleZoomIn = () => {
  const newLevel = Math.min(zoomState.level + ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.maxZoom);
  if (newLevel !== zoomState.level) {
    setZoomState(prev => ({ ...prev, fitToScreen: false }));
    animateZoom(zoomState.level, newLevel);
    
    // If zooming from <= 1.0 to > 1.0, keep pan centered
    if (zoomState.level <= 1.0 && newLevel > 1.0) {
      setPanState({
        offsetX: 0,
        offsetY: 0,
        dragging: false,
        dragStartX: 0,
        dragStartY: 0,
      });
    }
  }
};
```

### 3. handleWheel - Smart Pan Reset for Mouse Wheel Zoom
```typescript
// Reset pan when zooming out to keep image centered
if (newLevel <= 1.0) {
  setPanState({
    offsetX: 0,
    offsetY: 0,
    dragging: false,
    dragStartX: 0,
    dragStartY: 0,
  });
} else {
  // Adjust pan to keep cursor position stable when zooming in
  const zoomRatio = newLevel / zoomState.level;
  setPanState(prev => ({
    ...prev,
    offsetX: cursorX - (cursorX - prev.offsetX) * zoomRatio,
    offsetY: cursorY - (cursorY - prev.offsetY) * zoomRatio,
  }));
}
```

### 4. handleMouseDown - Prevent Dragging When Zoomed Out
```typescript
const handleMouseDown = (e: React.MouseEvent) => {
  // Only allow dragging when not in fit-to-screen mode and zoomed in
  if (zoomState.fitToScreen || zoomState.level <= 1.0) return;
  
  e.preventDefault();
  setPanState(prev => ({
    ...prev,
    dragging: true,
    dragStartX: e.clientX - prev.offsetX,
    dragStartY: e.clientY - prev.offsetY,
  }));
};
```

### 5. Cursor Style - Show Appropriate Cursor
```typescript
style={{ 
  cursor: faceTaggingMode 
    ? 'default' 
    : (zoomState.fitToScreen || zoomState.level <= 1.0 
      ? 'default' 
      : panState.dragging 
        ? 'grabbing' 
        : 'grab'
    ) 
}}
```

## Behavior Changes

### Before
- ❌ Zooming out would leave image in random positions
- ❌ Image could end up partially off-screen
- ❌ Dragging was possible even when zoomed out (causing further misalignment)
- ❌ Cursor showed "grab" even when dragging wasn't useful

### After
- ✅ Zooming out always centers the image
- ✅ Image stays fully visible and centered at zoom levels <= 100%
- ✅ Dragging is disabled when zoomed out (zoom <= 100%)
- ✅ Cursor shows "default" when dragging isn't available
- ✅ Smooth transition when crossing the 100% zoom threshold

## User Experience

### Zoom Out Behavior
1. User zooms out using `-` key, zoom button, or mouse wheel
2. When zoom level reaches 100% or below, pan offsets are automatically reset to (0, 0)
3. Image smoothly centers itself on screen
4. Dragging is disabled (cursor changes to default)

### Zoom In Behavior
1. User zooms in from <= 100% to > 100%
2. Pan offsets are reset to (0, 0) when crossing the threshold
3. Image starts centered, ready for panning
4. Dragging becomes available (cursor changes to grab)

### Mouse Wheel Zoom
1. When zooming out to <= 100%, pan is reset (image centers)
2. When zooming in above 100%, pan adjusts to keep cursor position stable
3. Smooth, predictable behavior in both directions

## Technical Details

### Zoom Levels
- **Fit to Screen:** Special mode, image scales to fit viewport
- **< 1.0 (Zoomed Out):** Image smaller than actual size, always centered
- **= 1.0 (Actual Size):** Image at 100%, centered
- **> 1.0 (Zoomed In):** Image larger than actual size, panning enabled

### Pan Reset Conditions
Pan offsets are reset to (0, 0) when:
1. Zooming out to zoom level <= 1.0
2. Zooming in from <= 1.0 to > 1.0 (crossing threshold)
3. Switching to fit-to-screen mode
4. Changing photos

### Transform Origin
The transform always uses `transformOrigin: 'center'`, which means:
- Scale operations happen from the center
- When pan offsets are (0, 0), image is perfectly centered
- This is why resetting pan to (0, 0) centers the image

## Edge Cases Handled

1. **Rapid Zoom Changes:** Pan resets happen immediately, no lag
2. **Mouse Wheel Zoom:** Different behavior for zoom in vs zoom out
3. **Keyboard Shortcuts:** Works with `+`, `-`, `0`, `1` keys
4. **Double-Click Zoom:** Existing behavior preserved
5. **Photo Navigation:** Pan resets when changing photos (existing behavior)

## Testing Recommendations

1. **Zoom Out Test:**
   - Zoom in to 200%
   - Pan the image around
   - Zoom out to 50%
   - ✅ Image should center itself

2. **Zoom In Test:**
   - Start at 75% zoom
   - Zoom in to 125%
   - ✅ Image should start centered at 125%

3. **Mouse Wheel Test:**
   - Use mouse wheel to zoom in and out
   - ✅ Image should stay centered when zoomed out
   - ✅ Cursor position should be stable when zooming in

4. **Dragging Test:**
   - Try to drag when zoomed out
   - ✅ Dragging should be disabled
   - ✅ Cursor should show "default" not "grab"

5. **Threshold Test:**
   - Zoom from 75% to 125% in one step
   - ✅ Should smoothly transition through 100% with centering

## Files Modified

1. `src/components/viewer/FullscreenViewer.tsx`
   - Updated `handleZoomOut()` to reset pan when zoom <= 1.0
   - Updated `handleZoomIn()` to reset pan when crossing 1.0 threshold
   - Updated `handleWheel()` to conditionally reset or adjust pan
   - Updated `handleMouseDown()` to prevent dragging when zoom <= 1.0
   - Updated cursor style to show appropriate cursor based on zoom level

## Future Enhancements (Optional)

1. **Smooth Pan Animation:** Animate pan reset instead of instant jump
2. **Zoom Constraints:** Prevent zooming out beyond image boundaries
3. **Smart Centering:** Center on face/subject when zooming out
4. **Zoom Memory:** Remember zoom level per photo
5. **Gesture Support:** Touch gestures for zoom/pan on touch devices
