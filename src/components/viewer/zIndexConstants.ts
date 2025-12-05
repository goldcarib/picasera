/**
 * Z-Index hierarchy for the fullscreen viewer and its overlays.
 * 
 * This hierarchy ensures proper layering of UI elements:
 * - Photo must be visible during all editing operations
 * - Edit controls appear above the photo
 * - Modals and dialogs appear above edit controls
 * - Context menus appear at the highest level
 * 
 * DO NOT modify these values without updating all dependent components.
 */
export const VIEWER_Z_INDEX = {
  /** Base viewer container */
  VIEWER_BASE: 50,
  
  /** Photo image - must be above base to remain visible */
  PHOTO: 51,
  
  /** Crop selection rectangle */
  CROP_SELECTION: 52,
  
  /** Crop control buttons and handles */
  CROP_CONTROLS: 53,
  
  /** Edit panels (color grading, filters) - positioned to side */
  EDIT_PANEL: 54,
  
  /** Modal backdrops that dim background content */
  MODAL_BACKDROP: 55,
  
  /** Modal content (EXIF panel, dialogs, keyboard hints) */
  MODAL_CONTENT: 56,
  
  /** Processing overlay with spinner */
  PROCESSING_OVERLAY: 57,
  
  /** Context menus - highest priority */
  CONTEXT_MENU: 60,
} as const;

export type ViewerZIndex = typeof VIEWER_Z_INDEX[keyof typeof VIEWER_Z_INDEX];
