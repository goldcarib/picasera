# Design Document

## Overview

Advanced color grading extends the basic editing features with professional-grade tools including HSL adjustments, curves, split toning, color wheels, and LUT support. All edits are non-destructive, saving as new files while preserving originals.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  ColorGrading    │  │  CurvesEditor                ││
│  │  Panel           │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  HSLControls     │  │  ColorWheels                 ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  SplitToning     │  │  LUTBrowser                  ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                  Rust Backend                            │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Image Processor │  │  LUT Processor               ││
│  │  (image crate)   │  │  (3D LUT)                    ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Color Grading   │  │  Preset Manager              ││
│  │  Engine          │  │  (save/load)                 ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: Color Grading Commands

```rust
#[derive(Serialize, Deserialize)]
pub struct ColorGradingParams {
    pub hsl: HSLAdjustments,
    pub curves: CurveAdjustments,
    pub split_toning: SplitToningParams,
    pub color_wheels: ColorWheelParams,
    pub lut_path: Option<String>,
    pub lut_intensity: f32,
}

#[tauri::command]
async fn apply_color_grading(
    photo_path: String,
    params: ColorGradingParams
) -> Result<String, String>

#[tauri::command]
fn save_preset(name: String, params: ColorGradingParams) -> Result<(), String>

#[tauri::command]
fn load_preset(name: String) -> Result<ColorGradingParams, String>

#[tauri::command]
fn apply_lut(photo_path: String, lut_path: String, intensity: f32) -> Result<String, String>
```

### Frontend: ColorGradingPanel Component

Main container for all color grading tools:
- Tabbed interface (HSL, Curves, Split Toning, Color Wheels, LUTs)
- Real-time preview
- Before/after comparison
- Preset browser
- Save/load presets

### Frontend: Individual Tool Components

**HSLControls:** Sliders for Hue, Saturation, Luminance per color channel
**CurvesEditor:** Interactive curve editor with control points
**SplitToning:** Color pickers for highlights/shadows with balance slider
**ColorWheels:** Three color wheels for shadows/midtones/highlights
**LUTBrowser:** Grid of LUT presets with thumbnails

## Data Models

### Color Grading Parameters

```typescript
interface ColorGradingParams {
    hsl: {
        red: { h: number; s: number; l: number };
        orange: { h: number; s: number; l: number };
        yellow: { h: number; s: number; l: number };
        green: { h: number; s: number; l: number };
        cyan: { h: number; s: number; l: number };
        blue: { h: number; s: number; l: number };
        purple: { h: number; s: number; l: number };
        magenta: { h: number; s: number; l: number };
    };
    curves: {
        rgb: Point[];
        red: Point[];
        green: Point[];
        blue: Point[];
    };
    splitToning: {
        highlights: { hue: number; saturation: number };
        shadows: { hue: number; saturation: number };
        balance: number;
    };
    colorWheels: {
        shadows: { x: number; y: number };
        midtones: { x: number; y: number };
        highlights: { x: number; y: number };
    };
    lut: {
        path: string | null;
        intensity: number;
    };
}
```

## Correctness Properties

### Property 1: Non-destructive editing
*For any* photo and color grading operation, the original photo file should remain unchanged.
**Validates: Requirements 8.1, 8.2**

### Property 2: Preset consistency
*For any* saved preset, loading and applying it should produce the same adjustments.
**Validates: Requirements 7.1, 7.2, 7.3**

### Property 3: LUT intensity range
*For any* LUT application with intensity I, the result should be a blend between original (I=0) and full LUT (I=100).
**Validates: Requirements 5.5**

### Property 4: Curve monotonicity
*For any* curve adjustment, output values should increase monotonically with input values (no inversions).
**Validates: Requirements 2.1, 2.2, 2.3**

## Error Handling

- Invalid curve points: Clamp to valid range
- LUT file not found: Show error, disable LUT
- Preset load failure: Show error, keep current settings
- Processing failure: Show error, preserve original

## Testing Strategy

### Unit Tests
- Test HSL adjustment calculations
- Test curve interpolation
- Test split toning blending
- Test LUT application
- Test preset save/load

### Integration Tests
- Test full color grading workflow
- Test before/after comparison
- Test preset application
- Test performance with large images

## Implementation Details

### HSL Adjustment Algorithm

For each pixel:
1. Convert RGB to HSL
2. Identify dominant color channel
3. Apply channel-specific HSL adjustments
4. Convert back to RGB

### Curves Implementation

Use cubic spline interpolation between control points:
- Minimum 2 points (start and end)
- Maximum 16 points
- Smooth interpolation
- Clamp output to [0, 255]

### Split Toning Algorithm

1. Calculate luminance for each pixel
2. Determine if pixel is highlight or shadow
3. Apply corresponding color shift
4. Blend based on balance parameter

### LUT Application

Use 3D LUT (Look-Up Table):
- 33x33x33 cube for standard LUTs
- Trilinear interpolation
- Blend with original based on intensity

### Performance Optimizations

1. Process in parallel using rayon
2. Use SIMD for pixel operations
3. Cache intermediate results
4. Debounce preview updates
5. Use lower resolution for real-time preview

## Future Enhancements

1. Selective color grading (masks)
2. Gradient maps
3. Color harmony suggestions
4. AI-powered auto-grading
5. Video LUT export
