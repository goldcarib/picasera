---
inclusion: always
---

# Product Overview

Picasero is a fast, local-first desktop photo library application for organizing and viewing large collections (10,000+ files). Think modern Picasa replacement: lightweight, performant, multi-platform, and focused on local control.

## Core Principles

- **Performance First**: Optimize for speed with large libraries. Use virtual scrolling, lazy loading, and efficient indexing.
- **Local-Only**: All data stays on the user's machine. No cloud dependencies or external services.
- **Non-Destructive**: Never modify original photo files. Virtual albums are metadata-only references.
- **Minimal UI**: Clean, distraction-free interface focused on photos, not features.
- **Cross-Platform**: Must work on Windows, macOS, and Linux.

## Supported Image Formats

### Standard Formats
JPG, JPEG, PNG, WebP, HEIC, AVIF, TIFF, BMP, GIF, ICO, HDR, TGA

### RAW Formats (15+ manufacturers)
Canon (CR2, CR3), Nikon (NEF, NRW), Sony (ARW, SRF, SR2), Adobe DNG, Fujifilm (RAF), Olympus (ORF), Panasonic (RW2), Pentax (PEF, PTX), Hasselblad (3FR), Phase One (IIQ), Kodak (K25, KDC), Minolta (MRW), Leica (RAW, RWL), Sigma (X3F), and more

## Feature Scope

### MUST IMPLEMENT

1. **Initial Setup & Indexing**
   - Folder selection dialog on first launch
   - Recursive scan of selected directories
   - Extract: file path, date created, dimensions, EXIF data
   - Progress indicator during indexing
   - Store index in local flat file (JSON or SQLite)

2. **Photo Grid Viewer**
   - Infinite-scrolling masonry layout
   - Thumbnail generation and caching
   - Virtual scrolling for performance with 10,000+ items
   - Click to open full-screen viewer

3. **Full-Screen Viewer**
   - High-resolution image display
   - Keyboard navigation (arrow keys, ESC to close)
   - Smooth transitions between images

4. **Virtual Albums**
   - Create/rename/delete albums
   - Drag-and-drop photos into albums
   - Albums are collections of references, not copies
   - Persist album definitions locally

5. **Date Filtering**
   - Filter by year and/or month
   - Fast filtering without re-scanning filesystem
   - Clear filter option to show all photos

6. **Basic Image Editing**
   - Crop, rotate (90° increments)
   - Basic color correction (brightness, contrast, saturation)
   - Simple filters
   - Save edits as new files (preserve originals)

7. **EXIF Viewer**
   - Display camera model, settings, date/time
   - Show GPS coordinates if available
   - Accessible from full-screen viewer

8. **Data Persistence**
   - Fast startup by loading cached index
   - Incremental re-scan option to detect new/deleted files
   - Save user preferences and window state

### DO NOT IMPLEMENT (Out of Scope)

- Cloud sync or sharing features
- Face detection or recognition
- Geo-location search or map views
- Video file support
- Advanced editing (layers, masks, etc.)
- Social features or comments
- Import/export to external services

## User Stories

1. **First Launch**: User selects photo directory → app scans and indexes → grid view appears
2. **Browse**: User scrolls through masonry grid → clicks photo → full-screen viewer opens
3. **Organize**: User creates "Vacation 2024" album → drags photos into it → album saved
4. **Filter**: User selects "2023" and "December" → grid shows only matching photos
5. **Restart**: User closes and reopens app → previous state restored instantly

## Performance Targets

- Index 10,000 photos in under 60 seconds
- Grid scrolling at 60fps
- Full-screen image load in under 200ms
- App startup in under 2 seconds with cached index

## Architecture Guidance

- Use worker threads for filesystem scanning to avoid blocking UI
- Implement thumbnail cache with LRU eviction
- Consider SQLite for index if JSON becomes too slow
- Use virtual list/grid component for rendering efficiency
- Debounce filter operations to maintain responsiveness
