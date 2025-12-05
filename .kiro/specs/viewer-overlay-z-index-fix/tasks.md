# Implementation Plan

- [x] 1. Create z-index constants file ✅
  - Create `src/components/viewer/zIndexConstants.ts`
  - Define `VIEWER_Z_INDEX` constant object with semantic names
  - Export type for TypeScript type safety
  - _Requirements: 4.1, 4.2, 4.3_
  - **Status**: Complete - File created with full hierarchy and documentation



- [x] 2. Update FullscreenViewer z-index values ✅
  - Import z-index constants
  - Update main container to use `VIEWER_Z_INDEX.VIEWER_BASE`
  - Update photo image inline style to use `VIEWER_Z_INDEX.PHOTO`
  - Update processing overlay to use `VIEWER_Z_INDEX.PROCESSING_OVERLAY`
  - Update context menu to use `VIEWER_Z_INDEX.CONTEXT_MENU`
  - _Requirements: 3.1, 3.2, 4.1_
  - **Status**: Complete - All z-index values already using constants

- [x] 3. Fix CropOverlay component ✅
  - Remove the backdrop div (`bg-black/40 backdrop-blur-sm`)
  - Update container z-index to use `VIEWER_Z_INDEX.CROP_SELECTION`
  - Update control buttons z-index to use `VIEWER_Z_INDEX.CROP_CONTROLS`
  - Ensure crop selection rectangle is visible without backdrop
  - Test that photo remains fully visible during crop
  - _Requirements: 1.1, 1.2, 1.3, 1.4_
  - **Status**: Complete - Already using constants, no backdrop, photo fully visible

- [x] 4. Refactor ColorGradingPanel to split layout ✅
  - Remove full-screen backdrop overlay
  - Implement split layout: photo preview (left) + controls (right)
  - Update container z-index to use `VIEWER_Z_INDEX.EDIT_PANEL`
  - Ensure photo preview area shows the photo without dimming
  - Position control panel on the right side (fixed width 420px)
  - Make panel scrollable if content exceeds viewport height
  - Test real-time preview visibility
  - _Requirements: 2.1, 2.2, 2.3, 2.4_
  - **Status**: Complete - Refactored to side panel layout, photo visible on left


- [x] 5. Refactor FilterPanel to side panel layout ✅
  - Remove backdrop overlay that covers the photo
  - Position panel on the right side of the screen
  - Update z-index to use `VIEWER_Z_INDEX.EDIT_PANEL`
  - Ensure photo remains visible for real-time filter preview
  - Keep filter controls accessible and scrollable
  - _Requirements: 2.1, 2.2, 2.3, 2.4_
  - **Status**: Complete - Already positioned as side panel with no backdrop

- [x] 6. Update modal backdrops ✅
  - Update EXIF panel backdrop to use `VIEWER_Z_INDEX.MODAL_BACKDROP`
  - Update EXIF panel content to use `VIEWER_Z_INDEX.MODAL_CONTENT`
  - Update keyboard hints backdrop to use `VIEWER_Z_INDEX.MODAL_BACKDROP`
  - Update activity panel backdrop to use `VIEWER_Z_INDEX.MODAL_BACKDROP`
  - Ensure backdrops only dim non-editing areas
  - _Requirements: 3.1, 3.2, 3.3_
  - **Status**: Complete - All modals already using correct z-index constants

- [ ] 7. Test and verify all editing modes
  - Test crop mode: verify photo is fully visible
  - Test color grading mode: verify split layout and photo preview
  - Test filter mode: verify side panel and photo visibility
  - Test mode switching: verify no z-index conflicts
  - Test with other overlays (EXIF, context menu): verify proper layering
  - Test on different screen sizes
  - _Requirements: 1.1, 1.2, 1.3, 2.1, 2.2, 2.3, 3.1, 3.2, 3.3_
  - **Status**: Ready for testing - All components updated

- [x] 8. Add documentation comments ✅
  - Add JSDoc comments to z-index constants explaining the hierarchy
  - Add inline comments in FullscreenViewer explaining layering strategy
  - Document any special cases or exceptions
  - _Requirements: 4.3, 4.4_
  - **Status**: Complete - Comprehensive documentation in zIndexConstants.ts
