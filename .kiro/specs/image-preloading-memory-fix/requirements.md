# Image Preloading Memory Management Fix Requirements

## Status: SYSTEM DISABLED ⚠️

**Current State:** The advanced image loading system has been completely disabled due to critical memory issues. The system was consuming 1.6GB+ memory and causing application freezes. The app now uses the standard SQLite thumbnail cache system which provides excellent performance (<1ms database lookups vs 4+ seconds filesystem scanning).

## Introduction

This specification originally addressed a critical memory management bug in the advanced image loading system where the preloader attempted to generate previews for all images in the library instead of limiting preloading to adjacent images around the current position. However, due to the severity of memory issues and system instability, the entire advanced loading system has been disabled.

## Current System Architecture

The application now uses a simplified, proven architecture:

1. **SQLite Thumbnail Cache**: Fast database lookups for thumbnail availability
2. **Batch Thumbnail Checking**: Efficient batched requests to avoid IPC overload  
3. **Standard Image Loading**: Uses Tauri's `convertFileSrc` with lazy loading
4. **Memory Management**: Basic memory tracking without advanced preloading
5. **Fallback System**: Graceful degradation when thumbnails fail to load

## Glossary

- **Image_Preloader**: Background service that loads adjacent images before user requests them
- **Preload_Range**: The number of images to preload on each side of the current image (±N)
- **Adjacent_Images**: Images within the preload range of the currently viewed image
- **Memory_Pressure**: System state when available memory is running low
- **Preload_Queue**: Priority-ordered queue of images waiting to be preloaded

## Requirements

### Requirement 1: Limited Preload Scope

**User Story:** As a user with a large photo library, I want the app to only preload a few adjacent images, so that it doesn't consume excessive memory or cause performance issues.

#### Acceptance Criteria

1. WHEN preloading adjacent images THEN the Image_Preloader SHALL only process images within the configured preload range (default ±2 images)
2. WHEN the current image index is N THEN the Image_Preloader SHALL only preload images from index (N-range) to (N+range)
3. WHEN the library contains 10,000+ images THEN the Image_Preloader SHALL never attempt to preload more than (2 × range + 1) images
4. WHEN calculating preload boundaries THEN the Image_Preloader SHALL handle edge cases at the beginning and end of the photo list
5. WHEN the preload range is configured THEN the Image_Preloader SHALL respect the maximum range limit to prevent excessive memory usage

### Requirement 2: Efficient Range Calculation

**User Story:** As a developer, I want the preload range calculation to be efficient and correct, so that the system performs well with any library size.

#### Acceptance Criteria

1. WHEN calculating the preload range THEN the Image_Preloader SHALL use array slicing to limit the photo paths passed to the preloader
2. WHEN the current index is near the beginning of the list THEN the Image_Preloader SHALL adjust the start index to 0 without negative indices
3. WHEN the current index is near the end of the list THEN the Image_Preloader SHALL adjust the end index to the list length without overflow
4. WHEN passing paths to the preloader THEN the Image_Preloader SHALL only pass the subset of paths within the calculated range
5. WHEN the range calculation is performed THEN the Image_Preloader SHALL complete in O(1) time complexity regardless of library size

### Requirement 3: Memory Usage Monitoring

**User Story:** As a user, I want the app to monitor its memory usage and adjust preloading behavior accordingly, so that it doesn't cause system instability.

#### Acceptance Criteria

1. WHEN memory usage exceeds 80% of the configured limit THEN the Image_Preloader SHALL reduce the preload range by half
2. WHEN memory usage exceeds 90% of the configured limit THEN the Image_Preloader SHALL reduce the preload range to minimum (±1 image)
3. WHEN memory usage returns to normal levels THEN the Image_Preloader SHALL gradually restore the original preload range
4. WHEN system memory is critically low THEN the Image_Preloader SHALL pause all preloading operations
5. WHEN monitoring memory usage THEN the Image_Preloader SHALL check memory levels before starting new preload tasks

### Requirement 4: Preload Queue Management

**User Story:** As a user navigating through photos, I want the preloader to efficiently manage its task queue, so that navigation remains smooth and responsive.

#### Acceptance Criteria

1. WHEN navigating to a new image THEN the Image_Preloader SHALL cancel preload tasks for images outside the new range
2. WHEN adding new preload tasks THEN the Image_Preloader SHALL remove duplicate tasks for the same image path
3. WHEN the preload queue becomes large THEN the Image_Preloader SHALL prioritize tasks based on distance from current image
4. WHEN preload tasks fail THEN the Image_Preloader SHALL not retry indefinitely and SHALL remove failed tasks from the queue
5. WHEN clearing the preload queue THEN the Image_Preloader SHALL properly clean up all pending and active tasks

### Requirement 5: Configuration and Debugging

**User Story:** As a developer debugging preloading issues, I want detailed logging and configuration options, so that I can identify and fix performance problems.

#### Acceptance Criteria

1. WHEN preloading is active THEN the Image_Preloader SHALL log the actual range of images being processed
2. WHEN preload tasks are created THEN the Image_Preloader SHALL log the number of tasks added to the queue
3. WHEN memory limits are reached THEN the Image_Preloader SHALL log the adaptive range adjustments
4. WHEN preloading fails THEN the Image_Preloader SHALL log detailed error information including the image path and failure reason
5. WHEN debugging is enabled THEN the Image_Preloader SHALL provide detailed statistics about queue size, active tasks, and memory usage