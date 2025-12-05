# Requirements Document

## Introduction

This specification defines a background color extraction system for Picasero that automatically extracts dominant colors from photos after the initial scan completes. The current implementation requires manual color extraction via a Settings button, which results in a broken color filter experience until users discover and trigger this feature. This enhancement will make color filtering work automatically while maintaining fast initial scan performance.

## Glossary

- **Color Extraction**: The process of analyzing an image to identify its dominant colors using color quantization algorithms
- **Background Processing**: Asynchronous task execution that does not block the main application UI or user interactions
- **Dominant Colors**: The 5 most prevalent colors in an image, stored as RGB values
- **Photo Scanner**: The system component that recursively scans directories to discover and index image files
- **Color Filter**: The UI feature that allows users to filter photos by color similarity
- **Parallel Processing**: Concurrent execution of tasks across multiple CPU cores using thread pools

## Requirements

### Requirement 1: Fast Initial Photo Scanning

**User Story:** As a user, I want the initial photo scan to complete quickly, so that I can start browsing my photos without long wait times.

#### Acceptance Criteria

1. WHEN the system scans a directory THEN the scanner SHALL use parallel processing to extract metadata from multiple photos concurrently
2. WHEN processing photos in parallel THEN the system SHALL utilize available CPU cores efficiently without overwhelming system resources
3. WHEN the initial scan completes THEN the system SHALL NOT perform color extraction during this phase
4. WHEN scanning 1000 photos THEN the system SHALL complete metadata extraction in under 5 seconds on modern hardware
5. WHEN the scan completes THEN the system SHALL display photos in the gallery immediately

### Requirement 2: Automatic Background Color Extraction

**User Story:** As a user, I want colors to be extracted automatically after scanning, so that the color filter feature works without manual intervention.

#### Acceptance Criteria

1. WHEN the initial photo scan completes THEN the system SHALL automatically start background color extraction for all photos without color data
2. WHEN background color extraction runs THEN the system SHALL NOT block the UI or prevent user interactions
3. WHEN extracting colors THEN the system SHALL process photos that lack color data in the database
4. WHEN color extraction completes for a photo THEN the system SHALL immediately save the color data to the database
5. WHEN the application restarts THEN the system SHALL resume color extraction for any photos that still lack color data

### Requirement 3: Progress Indication and Status

**User Story:** As a user, I want to see the progress of color extraction, so that I understand when the color filter will become fully functional.

#### Acceptance Criteria

1. WHEN background color extraction is running THEN the system SHALL emit progress events containing completed count and total count
2. WHEN the UI receives progress events THEN the system SHALL display the extraction status in the filter bar
3. WHEN color extraction is in progress THEN the system SHALL show a visual indicator with current progress
4. WHEN color extraction completes THEN the system SHALL emit a completion event to the frontend
5. WHEN all colors are extracted THEN the system SHALL remove the progress indicator from the UI

### Requirement 4: Color Filter Availability

**User Story:** As a user, I want the color filter to be available as soon as color extraction completes, so that I can filter my photos by color.

#### Acceptance Criteria

1. WHEN color extraction is in progress THEN the system SHALL disable the color filter UI with a tooltip explaining the status
2. WHEN color extraction completes THEN the system SHALL enable the color filter UI automatically
3. WHEN a user attempts to use the color filter before extraction completes THEN the system SHALL display a message indicating extraction is in progress
4. WHEN querying photos by color THEN the system SHALL use cached color data from the database
5. WHEN filtering by color THEN the system SHALL return results in under 100 milliseconds for libraries with 10,000+ photos

### Requirement 5: Database Color Caching

**User Story:** As a developer, I want color data cached in the database, so that color filtering is fast and doesn't require re-extraction.

#### Acceptance Criteria

1. WHEN color extraction completes for a photo THEN the system SHALL store the 5 dominant colors in the photo_colors table
2. WHEN storing color data THEN the system SHALL save RGB values and position for each dominant color
3. WHEN a photo is re-scanned THEN the system SHALL preserve existing color data if the file modification time is unchanged
4. WHEN querying color data THEN the system SHALL retrieve colors from the database in under 1 millisecond per photo
5. WHEN the database contains color data THEN the system SHALL NOT re-extract colors for those photos

### Requirement 6: Resource Management

**User Story:** As a user, I want background color extraction to use system resources efficiently, so that it doesn't impact my ability to use the application or other programs.

#### Acceptance Criteria

1. WHEN background color extraction runs THEN the system SHALL process photos with a small delay between each to prevent CPU saturation
2. WHEN the user is actively viewing photos THEN the system SHALL continue color extraction without impacting UI responsiveness
3. WHEN system resources are constrained THEN the system SHALL throttle color extraction to maintain application performance
4. WHEN the application closes THEN the system SHALL gracefully stop color extraction and save progress
5. WHEN color extraction resumes THEN the system SHALL skip photos that already have color data in the database

### Requirement 7: Error Handling and Recovery

**User Story:** As a user, I want color extraction to handle errors gracefully, so that a few problematic photos don't prevent the entire process from completing.

#### Acceptance Criteria

1. WHEN color extraction fails for a photo THEN the system SHALL log the error and continue processing remaining photos
2. WHEN a photo file is corrupted or unreadable THEN the system SHALL skip that photo without crashing
3. WHEN database writes fail THEN the system SHALL retry the operation up to 3 times before skipping
4. WHEN color extraction encounters repeated errors THEN the system SHALL emit an error event to the frontend
5. WHEN the user views error details THEN the system SHALL display which photos failed and why

### Requirement 8: Manual Control Options

**User Story:** As a user, I want the ability to pause or restart color extraction, so that I can control when system resources are used.

#### Acceptance Criteria

1. WHEN color extraction is running THEN the system SHALL provide a pause button in the Settings interface
2. WHEN the user pauses color extraction THEN the system SHALL stop processing and save the current progress
3. WHEN the user resumes color extraction THEN the system SHALL continue from where it left off
4. WHEN the user triggers a re-scan THEN the system SHALL restart color extraction for all photos
5. WHEN the user clears the database THEN the system SHALL remove all color data and restart extraction on next scan
