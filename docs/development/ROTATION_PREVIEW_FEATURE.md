# Rotation Preview Feature

## Overview

Improved the rotation feature in the fullscreen viewer to provide immediate visual feedback and a preview-before-save workflow.

## Changes Made

### Previous Behavior
- Clicking rotate button immediately created a new rotated file
- No visual feedback in the viewer
- Alert popup showed the new filename
- User had to navigate to find the rotated image
- Confusing UX with no preview

### New Behavior
- Clicking rotate button rotates the image visually (CSS transform)
- Each click rotates 90° clockwise (0° → 90° → 180° → 270° → 0°)
- **Save** and **Cancel** buttons appear when image is rotated
- Only creates the new file when user clicks **Save**
- **Cancel** reverts to original orientation
- Smooth rotation animation with CSS transitions

## Implementation Details

### State Management
- Added `rotationAngle` state (0, 90, 180, or 270 degrees)
- Resets to 0 when photo changes
- Persists while viewing the same photo

### Visual Rotation
- Applied CSS `rotate()` transform to the image element
- Works in both fit-to-screen and zoomed modes
- Smooth 0.3s transition animation

### UI Controls
- **Rotate button**: Increments rotation by 90°, highlights when rotated
- **Save button**: Appears when rotated, creates new file with rotation applied
- **Cancel button**: Appears when rotated, resets to 0° without saving

### Backend Integration
- `handleSaveRotation()` calls the existing `rotateImage()` Rust command
- Passes the accumulated rotation angle (90, 180, or 270)
- Adds the new image to the library
- Shows success alert with filename

## User Experience

1. User clicks rotate button → image rotates 90° visually
2. User can click again to rotate more (up to 270°)
3. User sees Save/Cancel buttons appear
4. User clicks **Save** → new rotated file is created and added to library
5. User clicks **Cancel** → rotation resets, no file created

## Benefits

- **Immediate feedback**: See the rotation happen instantly
- **Preview before save**: Ensure correct orientation before creating file
- **Multiple rotations**: Can rotate 180° or 270° in one operation
- **Non-destructive**: Original file never modified
- **Intuitive UX**: Matches user expectations from other photo apps
