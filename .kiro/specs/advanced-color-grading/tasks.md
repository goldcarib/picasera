# Implementation Plan

- [x] 1. Set up color grading infrastructure



  - Add image processing dependencies to Cargo.toml
  - Create color_grading module in Rust
  - Define ColorGradingParams struct
  - Create TypeScript interfaces
  - _Requirements: 1.1, 2.1, 3.1, 4.1_

- [x] 2. Implement HSL adjustment engine


  - Create HSL color space conversion functions
  - Implement per-channel HSL adjustments
  - Create `apply_hsl_adjustments` function
  - Test with various color ranges
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

- [ ]* 2.1 Write unit tests for HSL
  - Test RGB to HSL conversion
  - Test HSL adjustments
  - Test channel-specific adjustments
  - _Requirements: 1.1, 1.2_

- [x] 3. Implement curves engine


  - Create curve interpolation functions
  - Implement control point management
  - Create `apply_curves` function
  - Support RGB and individual color channels
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [ ]* 3.1 Write unit tests for curves
  - Test curve interpolation
  - Test control point addition/removal
  - Test curve reset
  - _Requirements: 2.1, 2.3, 2.5_

- [x] 4. Implement split toning engine


  - Create split toning algorithm
  - Implement highlight/shadow color application
  - Create balance control
  - Preserve luminance values
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [x] 5. Implement color wheels engine


  - Create color wheel adjustment algorithm
  - Implement shadows/midtones/highlights separation
  - Create smooth blending between tonal ranges
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [x] 6. Implement LUT support


  - Add 3D LUT parsing
  - Implement LUT application with trilinear interpolation
  - Support .cube LUT format
  - Implement intensity blending
  - _Requirements: 5.1, 5.2, 5.5_

- [ ]* 6.1 Write unit tests for LUT
  - Test LUT parsing
  - Test LUT application
  - Test intensity blending
  - _Requirements: 5.1, 5.2, 5.5_

- [x] 7. Create apply_color_grading command


  - Combine all adjustment engines
  - Apply adjustments in correct order
  - Save result as new file
  - Return new file path
  - _Requirements: 8.1, 8.2_

- [x] 8. Create HSLControls component



  - Create `HSLControls.tsx` component
  - Add sliders for each color channel
  - Add Hue, Saturation, Luminance controls
  - Show real-time preview
  - Add reset buttons
  - _Requirements: 1.1, 1.2_

- [x] 9. Create CurvesEditor component


  - Create `CurvesEditor.tsx` component
  - Implement interactive curve canvas
  - Add control point drag-and-drop
  - Support RGB and individual channels
  - Add curve reset
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [x] 10. Create SplitToning component


  - Create `SplitToning.tsx` component
  - Add color pickers for highlights/shadows
  - Add balance slider
  - Show real-time preview
  - _Requirements: 3.1, 3.2, 3.3, 3.4_

- [x] 11. Create ColorWheels component


  - Create `ColorWheels.tsx` component
  - Implement three color wheel interfaces
  - Add drag interaction for color shift
  - Show current shift values
  - Add reset buttons
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

- [x] 12. Create LUTBrowser component


  - Create `LUTBrowser.tsx` component
  - Display available LUT presets
  - Show thumbnail previews
  - Add intensity slider
  - Support LUT import
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [x] 13. Create ColorGradingPanel component


  - Create `ColorGradingPanel.tsx` main container
  - Add tabbed interface for tools
  - Integrate all tool components
  - Add real-time preview
  - Add apply/cancel buttons
  - _Requirements: All grading requirements_

- [x] 14. Implement before/after comparison



  - Add before/after toggle button
  - Implement hold-to-show-original
  - Add split view mode
  - Maintain zoom/pan in both views
  - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [x] 15. Implement preset system ✅


  - Create `save_preset` command
  - Create `load_preset` command
  - Create `get_presets` command
  - Store presets in JSON file
  - _Requirements: 7.1, 7.2, 7.3_

- [x] 16. Create preset UI ✅


  - Add preset browser to ColorGradingPanel
  - Show preset thumbnails
  - Add save preset dialog
  - Add delete preset confirmation
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [x] 17. Integrate with FullscreenViewer ✅


  - Add color grading button to viewer
  - Open ColorGradingPanel on click
  - Show real-time preview in viewer
  - Handle apply/cancel
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [x] 18. Optimize performance


  - Implement parallel processing with rayon
  - Use SIMD for pixel operations
  - Debounce preview updates (300ms)
  - Use lower resolution for preview
  - Test with large images
  - _Requirements: All_

- [ ]* 18.1 Write performance tests
  - Test processing speed
  - Test memory usage
  - Test with various image sizes
  - _Requirements: All_

- [x] 19. Add edit history tracking


  - Track all applied adjustments
  - Show edit history in UI
  - Allow reverting to original
  - Store edit metadata
  - _Requirements: 8.3, 8.4, 8.5_

- [x] 20. Final testing and polish



  - Test all color grading tools
  - Test preset save/load
  - Test before/after comparison
  - Test with various photo types
  - Verify non-destructive editing
  - Test performance targets
  - _Requirements: All_
