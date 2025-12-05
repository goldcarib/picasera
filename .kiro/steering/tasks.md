# Picasero MVP Implementation Tasks

This document outlines the implementation roadmap for building the Picasero MVP. Tasks are organized in logical phases to enable incremental development and early validation of core functionality.

## Phase 1: Project Setup and Foundation

### 1.1 Initialize Tauri Project
- [X] Create new Tauri project with React + TypeScript template
- [X] Configure `tauri.conf.json` with security allowlist (fs, dialog, path)
- [X] Set up Content Security Policy (CSP)
- [X] Configure app metadata (name, version, identifier)
- [X] Test basic Tauri window launches successfully

### 1.2 Set Up Development Environment
- [X] Install and configure Tailwind CSS
- [X] Set up TypeScript strict mode
- [X] Configure ESLint and Prettier
- [X] Add Zustand for state management
- [X] Install lucide-react for icons
- [X] Verify hot reload works for both frontend and backend

### 1.3 Create Core Type Definitions
- [X] Define `Photo` interface in TypeScript (`src/types/index.ts`)
- [X] Define `Album` interface in TypeScript
- [X] Create matching Rust structs in `src-tauri/src/models.rs`
- [X] Add serde derives for serialization
- [X] Verify types compile in both languages

### 1.4 Set Up Project Structure
- [X] Create frontend directory structure (`components/`, `hooks/`, `stores/`, `types/`)
- [X] Create backend directory structure (`commands/`, `indexer/`, `cache/`)
- [X] Add placeholder files with basic exports
- [X] Document structure in README

## Phase 2: Photo Indexing (Core Feature)

### 2.1 Implement Directory Scanner (Rust)
- [X] Create `indexer/scanner.rs` module
- [X] Implement recursive directory walking with `walkdir`
- [X] Add file extension validation (jpg, png, webp, heic, avif, tiff)
- [X] Implement path canonicalization and validation
- [X] Add error handling for permission denied, invalid paths
- [X] Write unit tests for scanner logic

### 2.2 Implement Metadata Extraction (Rust)
- [X] Create `indexer/metadata.rs` module
- [X] Extract basic file metadata (path, size, modified date)
- [X] Read image dimensions using `image` crate
- [X] Parse EXIF data for date created, camera info
- [X] Handle missing or invalid metadata gracefully
- [X] Write unit tests for metadata extraction

### 2.3 Create Scan Directory Command
- [X] Implement `scan_directory` Tauri command in `commands/photo_commands.rs`
- [X] Validate input path before scanning
- [X] Call scanner and metadata extractor
- [X] Return `Vec<Photo>` to frontend
- [X] Add progress reporting via Tauri events (optional for MVP)
- [X] Test command from frontend

### 2.4 Implement Index Persistence (Rust)
- [X] Create `database.rs` module with SQLite connection
- [X] Implement database schema with photos, albums, and metadata tables
- [X] Implement `save_index()` to write to SQLite database
- [X] Implement `load_index()` to read from SQLite database
- [X] Enable WAL mode for better concurrency
- [X] Handle corrupted database files gracefully
- [X] **Note**: Uses SQLite (picasera.db), not JSON, for better performance with large libraries

### 2.5 Create Index Management Commands
- [X] Implement `load_photos` Tauri command (from SQLite)
- [X] Implement `save_photos` Tauri command (to SQLite)
- [X] Add `get_database_path` command for debugging
- [X] Test persistence across app restarts
- [X] **Note**: All photo data stored in SQLite database, not JSON files

## Phase 3: Frontend State and Data Flow

### 3.1 Create Zustand Store
- [X] Implement `appStore.ts` with photo state
- [X] Add actions: `setPhotos`, `selectPhoto`, `setLoading`
- [X] Add filter state: `yearFilter`, `monthFilter`
- [X] Add view mode state: `grid` vs `fullscreen`
- [X] Keep store flat and avoid derived state

### 3.2 Create Tauri Hook
- [X] Implement `useTauri.ts` hook
- [X] Wrap `scan_directory` command with error handling
- [X] Wrap `load_index` and `save_index` commands
- [X] Add centralized error logging
- [X] Return typed results

### 3.3 Implement Initial Setup Flow
- [X] Create `SetupScreen.tsx` component for first launch
- [X] Add folder selection dialog using Tauri dialog API
- [X] Trigger directory scan on folder selection
- [X] Show loading indicator during scan
- [X] Save index after successful scan
- [X] Transition to gallery view when complete

## Phase 4: Photo Gallery Grid

### 4.1 Create Basic Gallery Grid Component
- [X] Implement `GalleryGrid.tsx` with basic grid layout
- [X] Use Tailwind grid utilities for responsive columns
- [X] Render photo thumbnails from store
- [X] Add loading state display
- [X] Add empty state when no photos

### 4.2 Implement Photo Thumbnail Component
- [X] Create `PhotoThumbnail.tsx` component
- [X] Display image with `loading="lazy"`
- [X] Add hover effects (opacity transition)
- [X] Make clickable to open full-screen viewer
- [X] Memoize component with `React.memo()`

### 4.3 Add Virtual Scrolling
- [X] Install `react-window` or `react-virtualized`
- [X] Implement `VirtualGalleryGrid.tsx`
- [X] Calculate dynamic column count based on window width
- [ ] Render only visible items
- [ ] Test performance with 10,000+ photos

### 4.4 Implement Masonry Layout (Optional Enhancement)
- [X] Install `react-responsive-masonry`
- [X] Create `MasonryGalleryGrid.tsx` component
- [X] Configure column breakpoints
- [X] Add toggle between grid and masonry layouts
- [ ] Test with photos of varying aspect ratios

## Phase 5: Full-Screen Photo Viewer

### 5.1 Create Full-Screen Viewer Component
- [X] Implement `FullscreenViewer.tsx` component
- [X] Display selected photo at full resolution
- [X] Add dark overlay background
- [X] Position image centered on screen
- [X] Handle image loading states

### 5.2 Add Keyboard Navigation
- [X] Implement arrow key navigation (previous/next photo)
- [X] Add ESC key to close viewer
- [X] Add keyboard event listeners
- [X] Update selected photo in store
- [X] Clean up event listeners on unmount

### 5.3 Add Navigation Controls
- [X] Add previous/next buttons with icons
- [X] Add close button (X icon)
- [X] Show current position (e.g., "5 of 120")
- [X] Disable previous/next at boundaries
- [X] Add smooth transitions between photos

### 5.4 Optimize Image Loading
- [X] Preload next/previous images
- [X] Show loading spinner while image loads
- [X] Handle image load errors gracefully
- [X] Add image zoom controls (optional for MVP)

## Phase 6: Date Filtering ✅

### 6.1 Extract Date Information
- [X] Parse date from EXIF or file metadata in Rust
- [X] Add `year` and `month` fields to `Photo` struct
- [X] Update metadata extraction to populate date fields
- [X] Handle photos without date information

### 6.2 Create Filter UI Components
- [X] Create `FilterBar.tsx` component
- [X] Add year dropdown (populate from available years)
- [X] Add month dropdown (populate from available months)
- [X] Add "Clear Filters" button
- [X] Style with Tailwind

### 6.3 Implement Filter Logic
- [X] Add filter actions to Zustand store
- [X] Create `useFilteredPhotos` hook
- [X] Filter photos by year and month using `useMemo`
- [X] Update gallery to use filtered photos
- [X] Debounce filter changes (300ms)

### 6.4 Display Filter Status
- [X] Show active filters in UI
- [X] Display filtered photo count
- [X] Add visual indicator when filters are active
- [X] Persist filter state in store

## Phase 7: Virtual Albums ✅

### 7.1 Implement Album Data Model (Rust)
- [X] Define `Album` struct in `models.rs`
- [X] Add fields: `id`, `name`, `photo_paths`, `created_at`
- [X] Implement album persistence (separate JSON file)
- [X] Create `AlbumRepository` for CRUD operations

### 7.2 Create Album Management Commands
- [X] Implement `create_album` Tauri command
- [X] Implement `get_albums` command
- [X] Implement `add_photo_to_album` command
- [X] Implement `remove_photo_from_album` command
- [X] Implement `delete_album` command
- [X] Add input validation for album names

### 7.3 Create Album UI Components
- [X] Create `AlbumList.tsx` component
- [X] Create `AlbumManager.tsx` for create/delete operations
- [X] Add album creation dialog
- [X] Display list of albums with photo counts
- [X] Add album selection to filter photos

### 7.4 Implement Drag-and-Drop
- [X] Add drag handlers to `PhotoThumbnail`
- [X] Add drop zones to album items
- [X] Implement drag-and-drop logic
- [X] Show visual feedback during drag
- [X] Call `add_photo_to_album` on drop

### 7.5 Album Photo View
- [X] Filter gallery by selected album
- [X] Show album name in header
- [X] Add "Back to All Photos" button
- [X] Update URL or state to reflect album view

## Phase 8: Thumbnail Caching ✅

### 8.1 Implement Thumbnail Cache (Rust)
- [X] Create `cache/thumbnail_cache.rs` module
- [X] Implement cache directory setup in app data
- [X] Generate cache keys (hash of path + mtime)
- [X] Implement `get_or_generate` method
- [X] Add thumbnail generation using `image` crate
- [X] Set max thumbnail dimensions (e.g., 400x400)

### 8.2 Create Thumbnail Command
- [X] Implement `get_thumbnail` Tauri command
- [X] Check cache before generating
- [X] Generate and cache if missing
- [X] Return thumbnail path to frontend
- [X] Add error handling for corrupt images

### 8.3 Integrate Thumbnails in Frontend
- [X] Update `PhotoThumbnail` to request thumbnails
- [X] Use Tauri asset protocol for thumbnail URLs
- [X] Add fallback to original image if thumbnail fails
- [X] Test performance improvement

### 8.4 Implement Cache Management
- [X] Add cache size tracking
- [ ] Implement LRU eviction when cache exceeds limit
- [X] Add `clear_cache` command for user control
- [ ] Show cache size in settings (needs Settings UI)

## Phase 9: EXIF Viewer ✅

### 9.1 Enhance EXIF Parsing (Rust)
- [X] Expand EXIF extraction in metadata module
- [X] Extract camera make/model
- [X] Extract exposure settings (ISO, aperture, shutter speed)
- [X] Extract GPS coordinates if available
- [X] Add EXIF data to `Photo` struct

### 9.2 Create EXIF Panel Component
- [X] Create `ExifPanel.tsx` component
- [X] Display camera information
- [X] Display exposure settings
- [X] Display GPS coordinates with map link (optional)
- [X] Format data for readability

### 9.3 Integrate EXIF Panel in Viewer
- [X] Add EXIF panel toggle button in full-screen viewer
- [X] Show/hide panel with animation
- [X] Position panel as overlay or sidebar
- [X] Handle photos without EXIF data

## Phase 10: Basic Image Editing ⚠️ (Backend Complete, UI Partial)

### 10.1 Implement Rotation (Rust)
- [X] Create `edit_photo` command in Rust
- [X] Implement 90° rotation using `image` crate
- [X] Save rotated image as new file (preserve original)
- [X] Generate new filename (e.g., `photo_edited.jpg`)
- [X] Return new photo path to frontend

### 10.2 Implement Crop (Rust)
- [X] Add crop operation to edit command
- [X] Accept crop coordinates from frontend
- [X] Validate crop bounds
- [X] Save cropped image as new file
- [X] Update index with new photo (automatic)

### 10.3 Create Edit UI Components
- [X] Create `EditToolbar.tsx` component
- [X] Add rotation button in viewer (basic implementation)
- [X] Add crop tool with selection rectangle
- [ ] Add save/cancel buttons
- [ ] Show edit mode in viewer

### 10.4 Implement Basic Filters
- [X] Add brightness/contrast adjustments (backend)
- [X] Add saturation adjustment (backend)
- [X] Create filter preview UI
- [X] Apply filters on save UI
- [X] Add preset filters (B&W, Sepia, etc.) UI

## Phase 11: App Polish and UX ⚠️ (Partially Complete)

### 11.1 Create App Layout
- [X] Implement main `App.tsx` layout
- [X] Add header with app name and controls
- [X] Add sidebar for albums and filters
- [X] Add main content area for gallery
- [X] Make layout responsive

### 11.2 Add Loading States
- [X] Create `LoadingSpinner.tsx` component (inline implementation)
- [X] Show spinner during directory scan
- [ ] Show skeleton loaders for thumbnails
- [X] Add progress bar for long operations (ThumbnailProgressBar)
- [X] Disable UI during operations

### 11.3 Implement Error Handling UI
- [X] Create `ErrorBoundary` component
- [X] Create `ErrorMessage.tsx` component
- [X] Display user-friendly error messages (basic implementation)
- [X] Add retry buttons where appropriate
- [X] Log errors to console in dev mode

### 11.4 Add Empty States
- [X] Create empty state for no photos
- [X] Add "Scan Directory" call-to-action
- [X] Create empty state for no albums
- [X] Add helpful instructions for first-time users

### 11.5 Implement Settings/Preferences
- [X] Create `Settings.tsx` component (accessible via gear icon or menu)
- [X] Add option to change photo directory (currently in header as "Change Folder")
- [X] Add option to clear cache
- [X] Add option to re-scan directory (incremental scan without changing folder)
- [X] Persist settings to disk
- [X] Add settings for thumbnail size, slideshow speed, etc.

## Phase 12: Performance Optimization & Advanced Features

### 12.1 Optimize Directory Scanning
- [X] Implement parallel scanning with `rayon`
- [X] Add scan progress reporting
- [X] Implement incremental scanning (detect new/deleted files)
- [X] Cache metadata to avoid re-extraction
- [X] Profile and optimize bottlenecks

### 12.2 Optimize Frontend Rendering
- [X] Audit component re-renders with React DevTools
- [X] Add `React.memo()` to expensive components
- [X] Optimize Zustand selectors
- [X] Implement debouncing for filters and search
- [X] Lazy load components with `React.lazy()`

### 12.3 Memory Management
- [X] Implement thumbnail cache size limits
- [X] Add image unloading for off-screen photos
- [X] Monitor memory usage during testing
- [X] Optimize large photo handling
- [ ] Test with 10,000+ photo library

### 12.4 Search Functionality ✅
- [X] Implement search index in Rust backend (client-side search)
- [X] Add filename search capability
- [X] Add date-based search
- [X] Add EXIF metadata search (camera model, settings, etc.)
- [X] Create `SearchBar.tsx` component
- [X] Implement search results filtering
- [X] Add search history/suggestions (basic suggestions implemented)
- [X] Optimize search performance for large libraries (debounced, client-side)
- [X] Fix bug causing viewer to close immediately (needs investigation)

### 12.5 Slideshow Mode ✅
- [X] Integrate slideshow into FullscreenViewer (better approach than separate component)
- [X] Implement auto-advance timer (configurable interval)
- [X] Add play/pause button in viewer header
- [X] Add slideshow speed settings (Slow/Normal/Fast) in footer
- [X] Support keyboard controls (S/Space to toggle, arrows to navigate)
- [X] Auto-stop at end of photo list
- [X] Disable during edit operations (crop/filter)

### 12.6 Batch Operations ✅ (Core Features Complete)
- [X] Implement multi-select mode in gallery
- [X] Add batch delete functionality
- [X] Add batch move to album
- [ ] Add batch export to directory (future enhancement)
- [X] Create batch operations toolbar
- [X] Add confirmation dialogs for destructive operations
- [X] Show progress for batch operations (via loading state)
- [ ] Add undo capability for batch operations (future enhancement)
- [X] **Integration complete**: Toolbar connected to GalleryView
- [X] Keyboard shortcuts (Ctrl+A, Escape, Delete)
- [X] Multi-select toggle button in header
- [X] Selection state management with Zustand

### 12.7 Advanced Editing ✅ (Core Features Complete)
- [X] Extend edit commands with filter support
- [X] Implement brightness/contrast adjustments
- [X] Implement saturation/hue adjustments
- [ ] Add sharpness/blur filters (future enhancement)
- [X] Add preset filters (B&W, Sepia, Vintage, etc.)
- [X] Create advanced edit panel UI
- [X] Add before/after preview (real-time preview implemented)
- [ ] Support adjustment layers/history (future enhancement)

### 12.8 Duplicate Photo Detection ✅
- [X] Implement perceptual hashing in Rust
- [X] Create duplicate detection algorithm
- [X] Add `find_duplicates` Tauri command
- [X] Create duplicate review UI
- [X] Show side-by-side comparison
- [X] Allow user to select which duplicates to keep/delete
- [X] Add similarity threshold settings
- [X] Optimize for performance with large libraries

### 12.9 RAW Format Support ✅
- [X] Add RAW format detection (.cr2, .nef, .arw, .dng, etc.)
- [X] Integrate RAW processing library (`rawloader`)
- [X] Generate thumbnails from RAW files
- [X] Create `raw_processor.rs` module with full RAW support
- [X] Support all major camera RAW formats (Canon, Nikon, Sony, etc.)
- [X] Implement RAW thumbnail generation with proper scaling
- [X] Add format name detection for UI display
- [ ] Extract EXIF from RAW files (future enhancement)
- [ ] Add RAW to JPEG conversion for editing (future enhancement)
- [ ] Display RAW format badge in UI (future enhancement)
- [ ] Test with various camera RAW formats (requires manual testing)

## Phase 12.10: UI Polish & Refinements ✅

### 12.10.1 Color Scheme Consistency ✅
- [x] Apply neutral color scheme to entire app (remove all bright blues)
- [x] Update all primary action buttons to sophisticated white/cream
- [x] Update all secondary buttons to translucent white
- [x] Ensure consistent hover states throughout
- [x] Update filter buttons (Color, Location) to icon-only style with indicator dots

### 12.10.2 Album Management UX
- [x] Reduce visual weight of "New Album" button
- [x] Redesign album delete interaction (avoid trash icon misclicks)
- [x] Consider inline edit/delete on hover or context menu

### 12.10.3 Typography
- [x] Implement premium font (Inter, Geist, or SF Pro)
- [x] Update font-family in Tailwind config
- [x] Apply consistently across all components



### 12.10.4 Auto-hiding Header in Viewer
- [x] Implement auto-hide for viewer header
- [x] Add smooth slide-down animation on hover
- [x] Ensure 100% photo viewing experience
- [x] Keep essential controls accessible

### 12.10.5 Filmstrip Navigation ✅
- [x] Create filmstrip component showing prev/next photos
- [x] Add horizontal scroll at bottom of viewer
- [x] Replace keyboard hints with filmstrip
- [x] Highlight current photo in filmstrip
- [x] Auto-scroll to keep current photo centered
- [x] Show photo position indicator on hover/current
- [x] Optimize rendering with visible range (±10 photos)

### 12.10.6 Help/Tips Icon
- [x] Move keyboard shortcuts to help icon/tooltip
- [x] Add "?" icon in viewer header
- [x] Show tips on hover or click

### 12.10.7 Thumbnail-to-Fullscreen Animation
- [x] Implement shared element transition
- [x] Animate from thumbnail position to fullscreen
- [x] Add smooth scale and position animation
- [x] Consider using Framer Motion or CSS transforms

## Phase 13: Testing and Quality Assurance

### 13.1 Write Rust Unit Tests
- [ ] Test file extension validation
- [ ] Test path canonicalization
- [ ] Test metadata extraction
- [ ] Test album CRUD operations
- [ ] Test thumbnail generation
- [ ] Achieve >80% code coverage

### 13.2 Write Frontend Unit Tests
- [ ] Test Zustand store actions
- [ ] Test custom hooks
- [ ] Test utility functions
- [ ] Test component rendering
- [ ] Use React Testing Library

### 13.3 Integration Testing
- [ ] Test full scan-to-display flow
- [ ] Test album creation and management
- [ ] Test filter application
- [ ] Test full-screen viewer navigation
- [ ] Test edit and save workflow

### 13.4 Manual Testing
- [ ] Test on Windows
- [ ] Test on macOS
- [ ] Test on Linux
- [ ] Test with various image formats
- [ ] Test with large libraries (10,000+ photos)
- [ ] Test error scenarios (permissions, corrupt files)

## Phase 14: Build and Distribution

### 14.1 Configure Build Settings
- [ ] Set up production build configuration
- [ ] Configure app icons for all platforms
- [ ] Set up code signing (macOS, Windows)
- [ ] Configure auto-updater (optional for MVP)
- [ ] Optimize bundle size

### 14.2 Create Distribution Packages
- [ ] Build Windows installer (.msi)
- [ ] Build macOS app bundle (.dmg)
- [ ] Build Linux packages (.deb, .AppImage)
- [ ] Test installers on clean systems
- [ ] Generate checksums for downloads

### 14.3 Documentation
- [ ] Write user guide (README.md)
- [ ] Document installation instructions
- [ ] Create troubleshooting guide
- [ ] Document keyboard shortcuts
- [ ] Add screenshots to documentation

### 14.4 Release Preparation
- [ ] Create GitHub release
- [ ] Write release notes
- [ ] Upload distribution packages
- [ ] Create demo video or GIF
- [ ] Announce release

## Success Criteria

The MVP is complete when:

- ✅ Users can scan a directory and view photos in a grid
- ✅ Users can click photos to view full-screen
- ✅ Users can navigate photos with keyboard
- ✅ Users can filter photos by date (year/month)
- ✅ Users can create virtual albums
- ✅ Users can drag photos into albums
- ✅ Users can perform basic edits (rotate, crop)
- ✅ App handles 10,000+ photos smoothly (60fps scrolling)
- ✅ App starts in under 2 seconds with cached index
- ✅ All data persists across app restarts
- ✅ App works on Windows, macOS, and Linux

## Phase 15: Advanced Filtering & Layout Options

### 15.1 Color-Based Filtering ✅ (COMPLETE)
- [X] Implement dominant color extraction in Rust
  - [X] Use color quantization algorithm (32-value buckets per channel)
  - [X] Extract top 5 dominant colors per photo during indexing
  - [X] Store color data as RGB values in Photo struct
  - [X] Integrated into metadata extraction (automatic for new scans)
- [X] Implement color matching algorithm
  - [X] Calculate color distance using Euclidean distance in RGB space
  - [X] Filter photos by nearest matching color
  - [X] Configurable similarity threshold (0-100 scale)
- [X] Backend Tauri commands implemented
  - [X] `extract_photo_colors` - Extract colors for single photo
  - [X] `reindex_colors` - Re-index existing photos (with progress events)
  - [X] `filter_photos_by_color` - Filter photos by color similarity
  - [X] `get_color_statistics` - Get color distribution statistics
- [X] Create color re-indexing UI
  - [X] Add "Extract Colors" button in Settings
  - [X] Show progress bar during re-indexing
  - [X] Display completion message with count
  - [X] Listen to `color-reindex-progress` events
- [X] Create color palette UI component (ColorFilter.tsx)
  - [X] Display 25 predefined color swatches covering full spectrum
  - [X] Organized by color family (reds, oranges, yellows, greens, cyans, blues, purples, pinks, browns, grays, beiges)
  - [X] Show color similarity threshold slider (10-100%)
  - [X] Visual feedback for selected color
  - [X] Dropdown palette interface with smooth UX
- [X] Add color filter to FilterBar
  - [X] Integrate with existing year/month/album filters
  - [X] Show color palette icon button
  - [X] Clear color filter button
  - [X] Update filtered photo count in real-time
- [X] Integrate color filtering with Zustand store
  - [X] Add `colorFilter` and `colorThreshold` state
  - [X] Update `useFilteredPhotos` hook to include color filtering
  - [X] Persist color filter state
  - [X] Client-side filtering with memoization for performance
- [ ] Optional: Color statistics visualization (Future Enhancement)
  - [ ] Show color distribution in Settings/Analytics
  - [ ] Display top 20 colors with counts
  - [ ] Click to filter by color

### 15.2 Country/Location-Based Filtering ✅ (COMPLETE)
- [X] Enhance GPS coordinate parsing
  - [X] Extract country from GPS coordinates using reverse geocoding
  - [X] Integrate lightweight geocoding library (reverse_geocoder crate)
  - [X] Cache country lookups to avoid repeated API calls
  - [X] Handle photos without GPS data gracefully
- [X] Add country field to Photo struct
  - [X] Store country name and ISO code
  - [X] Update metadata extraction to populate country
  - [X] Re-index existing photos to add country data
- [X] Create location filter UI
  - [X] Add country dropdown to FilterBar (LocationFilter component)
  - [X] Populate from available countries in library
  - [X] Search functionality for countries
  - [X] Show photo count per country
- [X] Backend implementation complete
  - [X] location_extractor.rs with offline reverse geocoding
  - [X] location_commands.rs with reindex and statistics commands
  - [X] LocationCache for performance optimization
- [X] Frontend integration complete
  - [X] LocationFilter component with search
  - [X] LocationIndexingSection in Settings
  - [X] Store integration (countryFilter state)
  - [X] useFilteredPhotos updated for country filtering
- [ ] Consider city/region filtering (future enhancement)
  - Extract city/state from GPS coordinates
  - Add hierarchical location filtering (country > state > city)
  - Display on map view (requires map integration)

### 15.3 Gallery Layout Toggle ✅ (COMPLETE)
- [X] Add layout preference to AppSettings
  - [X] Store default layout (grid vs masonry)
  - [X] Persist layout choice across sessions
  - [X] Add to Settings UI
  - [X] **Default changed to "grid" for better performance** (masonry limited to 500 photos)
- [X] Create layout toggle button
  - [X] Add icon button to gallery header (Grid/Masonry icons)
  - [X] Show current layout state
  - [X] Smooth transition between layouts
  - [X] Position near view controls (next to Settings button)
- [X] Implement layout switching logic
  - [X] Update Zustand store with layout state
  - [X] Conditionally render GalleryGrid or MasonryGalleryGrid
  - [X] Preserve scroll position during layout switch
  - [X] Animate layout transitions
- [X] Optimize masonry performance
  - [X] Ensure virtual scrolling works with masonry
  - [X] Test with 10,000+ photos
  - [X] Profile and optimize re-layout calculations
  - [X] **Performance limit: Masonry restricted to 500 photos, auto-switches to grid for larger libraries**
- [X] Add layout-specific settings
  - [X] Grid: column count, gap size
  - [X] Masonry: column count, gap size
  - [X] Thumbnail size affects both layouts
- [X] **Justified Layout Implementation** (Google Photos style)
  - [X] Add aspect_ratio field to Photo model (Rust + TypeScript)
  - [X] Calculate aspect_ratio during metadata extraction
  - [X] Create JustifiedGalleryGrid component
  - [X] Implement horizontal row packing algorithm
  - [X] Maintain aspect ratios while filling rows
  - [X] Support multi-select and context menu
  - [X] Integrate with gallery layout toggle

### 15.4 Enhanced Filter Combinations
- [ ] Support multiple filter types simultaneously
  - Date + Color + Country + Album
  - Show active filter chips
  - Allow removing individual filters
- [ ] Add filter presets
  - "Recent photos" (last 30 days)
  - "Vacation photos" (specific countries)
  - "Portrait photos" (specific aspect ratios)
  - User-defined custom presets
- [ ] Implement filter search/suggestions
  - Type-ahead for country names
  - Recent filter history
  - Popular filter combinations

## Future Enhancements (Post-MVP)

### Planned Features with Specifications

The following features have complete specifications (requirements, design, and tasks) ready for implementation:

1. **Camera/Lens Filtering** - `.kiro/specs/camera-lens-filtering/`
   - Filter photos by camera make/model and lens
   - Gear usage statistics
   - Extends existing EXIF parsing

2. **Timeline View** - `.kiro/specs/timeline-view/`
   - Chronological photo browsing with date groupings
   - Quick date navigation and floating date indicator
   - Virtual scrolling for performance

3. **Multiple Photo Libraries** - `.kiro/specs/multiple-libraries/`
   - Create and manage separate photo collections
   - Independent settings per library
   - Import/export and move photos between libraries

4. **Advanced Color Grading** - `.kiro/specs/advanced-color-grading/`
   - HSL adjustments, curves, split toning
   - Color wheels and LUT support
   - Preset system with non-destructive editing

5. **Face Detection and Tagging** - `.kiro/specs/face-detection/`
   - Automatic face detection using computer vision
   - Manual tagging and face clustering
   - People-based filtering and person profiles

6. **Cloud Backup Integration** - `.kiro/specs/cloud-backup/`
   - Multi-provider support (AWS S3, Google Drive, Dropbox)
   - Encrypted incremental backups
   - Restore capabilities with metadata preservation

### Other Future Enhancements

- Keyboard shortcuts customization
- Import from camera/SD card
- Advanced geo-location search with interactive map view
- Photo sharing and export presets
- Smart albums based on AI/ML analysis
- Aspect ratio filtering (portrait, landscape, square)
