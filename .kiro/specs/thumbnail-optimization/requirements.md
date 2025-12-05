# Requirements Document

## Introduction

This specification defines the requirements for optimizing the photo thumbnail system in Picasero to handle large photo libraries (10,000+ photos) with smooth 60fps scrolling performance. The current implementation loads full-resolution images directly, causing performance degradation with large libraries. This feature will implement an efficient thumbnail caching and loading system.

## Glossary

- **Thumbnail**: A reduced-resolution version of a photo optimized for grid display (typically 400x400px maximum)
- **Thumbnail Cache**: A persistent storage system for generated thumbnails on disk
- **Gallery Grid**: The main photo browsing interface displaying photos in a responsive grid layout
- **Photo Library**: The collection of photos indexed by the application
- **Lazy Loading**: A technique where images are loaded only when they enter or approach the viewport
- **Virtual Scrolling**: A rendering technique that only renders visible items in a scrollable list

## Requirements

### Requirement 1

**User Story:** As a user with a large photo library, I want the gallery grid to scroll smoothly at 60fps, so that I can browse my photos without lag or stuttering.

#### Acceptance Criteria

1. WHEN the user scrolls through the gallery grid THEN the system SHALL maintain 60fps frame rate with 10,000+ photos loaded
2. WHEN thumbnails are displayed in the grid THEN the system SHALL use cached thumbnail images instead of full-resolution originals
3. WHEN a thumbnail is not in cache THEN the system SHALL generate it asynchronously without blocking the UI thread
4. WHEN the gallery grid renders THEN the system SHALL only load thumbnails for visible and near-visible photos
5. WHILE the user scrolls rapidly THEN the system SHALL prioritize loading thumbnails in the current viewport over off-screen thumbnails

### Requirement 2

**User Story:** As a user, I want thumbnails to load quickly when I open the gallery, so that I can start browsing my photos immediately.

#### Acceptance Criteria

1. WHEN the user opens a previously scanned photo library THEN the system SHALL load cached thumbnails from disk
2. WHEN cached thumbnails exist THEN the system SHALL display them within 100ms per thumbnail
3. WHEN the application starts with a cached index THEN the system SHALL display the first screen of thumbnails within 500ms
4. WHEN thumbnails are being generated THEN the system SHALL show a loading indicator in each thumbnail placeholder
5. WHEN a thumbnail fails to load THEN the system SHALL display an error state and log the failure

### Requirement 3

**User Story:** As a user, I want the application to automatically manage thumbnail cache size, so that it doesn't consume excessive disk space.

#### Acceptance Criteria

1. WHEN thumbnails are generated THEN the system SHALL store them in the application's cache directory
2. WHEN the cache size exceeds 1GB THEN the system SHALL implement LRU (Least Recently Used) eviction
3. WHEN a photo file is modified THEN the system SHALL invalidate and regenerate its thumbnail
4. WHEN a photo is deleted from the library THEN the system SHALL remove its thumbnail from cache
5. WHERE the user requests cache management THEN the system SHALL provide a command to clear all cached thumbnails

### Requirement 4

**User Story:** As a user, I want thumbnails to maintain good visual quality, so that I can identify photos easily in the grid view.

#### Acceptance Criteria

1. WHEN the system generates a thumbnail THEN the system SHALL maintain aspect ratio of the original photo
2. WHEN the system generates a thumbnail THEN the system SHALL use high-quality resampling algorithms
3. WHEN the system generates a thumbnail THEN the system SHALL set maximum dimensions to 400x400 pixels
4. WHEN the system generates a thumbnail THEN the system SHALL preserve color accuracy from the original
5. WHEN the system generates a thumbnail THEN the system SHALL save it in WebP format for optimal size/quality balance

### Requirement 5

**User Story:** As a user, I want thumbnail generation to happen in the background with smart prioritization, so that I can continue using the application while thumbnails are being created and see the most important photos first.

#### Acceptance Criteria

1. WHEN the system scans a directory THEN the system SHALL generate thumbnails for the first 30 photos immediately during the scan
2. WHEN the first 30 thumbnails are generated THEN the system SHALL make them available before the application opens the gallery view
3. WHEN the system generates thumbnails THEN the system SHALL use background threads to avoid blocking the UI
4. WHEN processing remaining photos after the first 30 THEN the system SHALL process them in chunks of 5 photos with pauses between chunks
5. WHEN thumbnail generation is in progress THEN the system SHALL emit progress events to update the UI
6. WHEN the user navigates away from the gallery THEN the system SHALL continue thumbnail generation in the background
7. WHEN thumbnail generation encounters an error THEN the system SHALL log the error and continue processing remaining thumbnails
8. WHEN processing thumbnails in the background THEN the system SHALL prioritize photos in display order (as they appear in the gallery)

### Requirement 6

**User Story:** As a developer, I want the thumbnail system to integrate seamlessly with the existing codebase, so that it requires minimal changes to current components.

#### Acceptance Criteria

1. WHEN the thumbnail system is implemented THEN the PhotoThumbnail component SHALL request thumbnails via the useTauri hook
2. WHEN the thumbnail system is implemented THEN the system SHALL use the existing Tauri command pattern for frontend-backend communication
3. WHEN the thumbnail system is implemented THEN the system SHALL reuse the existing ThumbnailCache Rust module
4. WHEN the thumbnail system is implemented THEN the system SHALL use the Tauri asset protocol for serving thumbnail files
5. WHEN the thumbnail system is implemented THEN the system SHALL maintain type safety between Rust and TypeScript interfaces

### Requirement 7

**User Story:** As a user, I want the application to handle thumbnail generation failures gracefully, so that one corrupt image doesn't break the entire gallery.

#### Acceptance Criteria

1. IF a photo file is corrupt or unreadable THEN the system SHALL display an error placeholder for that thumbnail
2. IF thumbnail generation fails THEN the system SHALL log the error with the photo path for debugging
3. IF thumbnail generation fails THEN the system SHALL continue processing other photos without interruption
4. WHEN a thumbnail fails to load THEN the system SHALL allow the user to click through to attempt viewing the full-resolution image
5. WHEN multiple thumbnails fail THEN the system SHALL not display repeated error notifications to the user

### Requirement 8

**User Story:** As a user, I want the system to use embedded thumbnails from my photos when available, so that thumbnail generation is faster and I can see my photos sooner.

#### Acceptance Criteria

1. WHEN generating a thumbnail for a photo THEN the system SHALL first check if the photo contains an embedded thumbnail in its EXIF data
2. WHEN an embedded thumbnail is found THEN the system SHALL extract it and use it instead of generating from the full-resolution image
3. WHEN an embedded thumbnail is extracted THEN the system SHALL store it in the local thumbnail cache for future use
4. WHEN an embedded thumbnail is too small or low quality THEN the system SHALL fall back to generating from the full-resolution image
5. WHEN a photo format typically contains embedded thumbnails (JPEG, RAW formats) THEN the system SHALL prioritize extraction over generation
6. WHEN an embedded thumbnail extraction fails THEN the system SHALL fall back to standard thumbnail generation without blocking the process

### Requirement 9

**User Story:** As a user, I want the thumbnail cache to be reliable and self-healing, so that I don't experience missing thumbnails due to cache corruption.

#### Acceptance Criteria

1. WHEN the application starts THEN the system SHALL validate cache metadata against actual thumbnail files
2. WHEN cache metadata contains entries for non-existent files THEN the system SHALL remove orphaned metadata entries
3. WHEN a cached thumbnail file has zero bytes THEN the system SHALL delete the invalid file and remove its metadata entry
4. WHEN the system detects cache corruption THEN the system SHALL log the number of entries repaired
5. WHEN requesting a cached thumbnail THEN the system SHALL verify the file exists and has valid size before returning the path
6. IF a cached thumbnail is invalid THEN the system SHALL regenerate it automatically without user intervention
7. WHEN cache repair completes THEN the system SHALL persist the corrected metadata to disk

### Requirement 10

**User Story:** As a user, I want the background thumbnail generation to be low-priority and chunked, so that it doesn't impact my ability to use the application smoothly.

#### Acceptance Criteria

1. WHEN processing thumbnails in the background THEN the system SHALL run in a separate thread or asynchronous task
2. WHEN processing thumbnails in the background THEN the system SHALL process photos in chunks of 5 at a time
3. WHEN completing a chunk of thumbnails THEN the system SHALL pause for 500 milliseconds before processing the next chunk
4. WHEN the background process is running THEN the system SHALL not block or slow down the main UI thread
5. WHEN the user interacts with the gallery THEN the system SHALL maintain 60fps performance regardless of background thumbnail generation
6. WHEN the background process is running THEN the system SHALL allow the user to close the application and resume processing on next launch
7. WHEN processing thumbnails THEN the system SHALL skip photos that already have cached thumbnails to avoid redundant work
