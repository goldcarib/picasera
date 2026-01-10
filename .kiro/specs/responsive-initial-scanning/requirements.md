# Responsive Initial Scanning Experience Requirements

## Introduction

Picasera currently suffers from a critical architectural flaw where the application becomes completely unresponsive during photo scanning, showing "(Not Responding)" in the window title. The root cause is that while the Tauri command is marked as `async`, it uses `tokio::task::spawn_blocking` to run synchronous file operations (`WalkDir`, `std::fs`) which blocks the entire operation until completion. The frontend `await scanDirectory(path)` waits for ALL photos to be processed before returning, causing UI thread blocking. This specification addresses the need for true streaming, event-driven scanning architecture that processes photos incrementally without blocking the UI.

## Root Cause Analysis

**Current Broken Architecture:**
1. Frontend calls `await scanDirectory(path)` 
2. Tauri command uses `tokio::task::spawn_blocking` with synchronous `WalkDir`
3. Command waits for ALL photos to be processed before returning
4. Frontend UI thread is blocked waiting for the entire operation
5. Result: "(Not Responding)" for large libraries

**Required Architecture:**
1. True async scanning with `tokio::fs` and streaming
2. Event-driven progress updates (not waiting for completion)
3. Chunked processing with backpressure control
4. Cancellable operations with proper cleanup

## Glossary

- **Streaming Scanning**: Processing photos one-by-one and emitting results immediately via events, not waiting for completion
- **Event-Driven Architecture**: Using Tauri events for real-time updates instead of blocking command returns
- **True Async Operations**: Using `tokio::fs` and async directory traversal instead of synchronous `std::fs` and `WalkDir`
- **Chunked Processing**: Processing files in small batches (10-50) with yield points to prevent blocking
- **Backpressure Control**: Limiting concurrent operations to prevent memory exhaustion and maintain responsiveness
- **Non-blocking Commands**: Tauri commands that return immediately and communicate via events
- **Cancellable Operations**: Background tasks that can be stopped mid-process with proper cleanup
- **Progressive UI Updates**: Displaying photos as they are discovered, not waiting for scan completion

## Requirements

### Requirement 1

**User Story:** As a user starting Picasera for the first time, I want the scanning command to return immediately and provide updates via events, so that the UI never blocks waiting for scan completion.

#### Acceptance Criteria

1. WHEN a user clicks the import/scan button THEN the scan command SHALL return within 100ms without waiting for completion
2. WHEN scanning starts THEN the system SHALL emit a "scan-started" event immediately
3. WHEN photos are discovered THEN the system SHALL emit individual "photo-discovered" events in real-time
4. WHEN scanning progresses THEN the system SHALL emit "scan-progress" events every 1-2 seconds
5. WHEN scanning completes THEN the system SHALL emit a "scan-complete" event with final statistics

### Requirement 2

**User Story:** As a user watching the scanning process, I want to see detailed progress information, so that I understand what's happening and how long it might take.

#### Acceptance Criteria

1. WHEN scanning is in progress THEN the system SHALL display the current directory path being scanned
2. WHEN photos are discovered THEN the system SHALL show a running count of photos found
3. WHEN scanning progresses THEN the system SHALL display the number of directories processed and estimated remaining
4. WHEN scanning encounters different file types THEN the system SHALL show statistics of supported vs unsupported files
5. WHEN scanning has been running for more than 30 seconds THEN the system SHALL provide an estimated time remaining

### Requirement 3

**User Story:** As a user watching a long scanning process, I want to see photos appear as they are found, so that I can see immediate results and know the scan is working.

#### Acceptance Criteria

1. WHEN the first photo is discovered THEN the system SHALL display it in a preview area within 1 second
2. WHEN additional photos are found THEN the system SHALL add them to the preview in batches of 10-20 photos
3. WHEN the preview area has 50+ photos THEN the system SHALL implement virtual scrolling to maintain performance
4. WHEN photos are being added to preview THEN the system SHALL maintain smooth scrolling and interaction
5. WHEN scanning completes THEN the system SHALL seamlessly transition from preview to the full gallery view

### Requirement 4

**User Story:** As a user who started a scan by mistake or wants to stop a long-running scan, I want to be able to cancel the operation, so that I can regain control of the application.

#### Acceptance Criteria

1. WHEN scanning is in progress THEN the system SHALL display a prominent "Cancel" button
2. WHEN a user clicks the cancel button THEN the system SHALL stop scanning within 2 seconds
3. WHEN scanning is cancelled THEN the system SHALL preserve any photos already discovered
4. WHEN scanning is cancelled THEN the system SHALL return to the setup screen with the option to try again
5. WHEN scanning is cancelled THEN the system SHALL clean up any temporary resources and reset to a stable state

### Requirement 5

**User Story:** As a user with a large photo library, I want the scanning process to be architected properly so that it never blocks the main thread regardless of library size.

#### Acceptance Criteria

1. WHEN scanning large directories THEN the system SHALL use Rust's async/await or thread pool to prevent main thread blocking
2. WHEN file system operations are slow THEN the system SHALL never cause the UI to become unresponsive
3. WHEN scanning encounters thousands of files THEN the system SHALL process them in chunks to maintain responsiveness
4. WHEN memory usage becomes high THEN the system SHALL implement backpressure without blocking the UI thread
5. WHEN scanning very large libraries (10,000+ photos) THEN the system SHALL maintain UI responsiveness throughout the entire process

### Requirement 6

**User Story:** As a user experiencing scanning issues, I want clear error messages and recovery options, so that I can understand and resolve problems.

#### Acceptance Criteria

1. WHEN scanning encounters permission errors THEN the system SHALL display specific folder paths that couldn't be accessed
2. WHEN scanning fails due to disk errors THEN the system SHALL provide clear error messages and suggest solutions
3. WHEN scanning is interrupted by system issues THEN the system SHALL offer to resume from where it left off
4. WHEN no photos are found THEN the system SHALL clearly explain this result and suggest alternative folders
5. WHEN scanning encounters corrupted files THEN the system SHALL skip them gracefully and report the count of skipped files

### Requirement 7

**User Story:** As a user on different devices and operating systems, I want the scanning experience to be consistent and optimized for my platform, so that performance is always good.

#### Acceptance Criteria

1. WHEN scanning on Windows THEN the system SHALL optimize for NTFS file system characteristics
2. WHEN scanning on macOS THEN the system SHALL respect Spotlight indexing and avoid conflicts
3. WHEN scanning on Linux THEN the system SHALL handle various file systems (ext4, btrfs, etc.) efficiently
4. WHEN scanning network drives THEN the system SHALL implement appropriate timeouts and retry logic
5. WHEN scanning external drives THEN the system SHALL handle disconnection gracefully

### Requirement 8

**User Story:** As a user who wants to understand the scanning process, I want access to detailed information and logs, so that I can troubleshoot issues or satisfy my curiosity.

#### Acceptance Criteria

1. WHEN scanning is in progress THEN the system SHALL provide an optional "Details" view showing technical information
2. WHEN scanning completes THEN the system SHALL display a summary of what was found and any issues encountered
3. WHEN scanning encounters errors THEN the system SHALL log detailed information for debugging purposes
4. WHEN scanning performance is poor THEN the system SHALL provide suggestions for optimization
5. WHEN scanning is complete THEN the system SHALL offer to save a scan report for future reference

### Requirement 9

**User Story:** As a user returning to the application, I want the scanning process to be smart about what has already been scanned, so that I don't have to wait for full rescans unnecessarily.

#### Acceptance Criteria

1. WHEN rescanning a previously scanned folder THEN the system SHALL detect and skip unchanged files
2. WHEN new files are added to a scanned folder THEN the system SHALL only process the new files
3. WHEN files are deleted from a scanned folder THEN the system SHALL remove them from the index efficiently
4. WHEN folder structure changes THEN the system SHALL update the index incrementally
5. WHEN the user requests a full rescan THEN the system SHALL provide this option while defaulting to incremental scanning

### Requirement 10

**User Story:** As a developer, I want the scanning architecture to use true async streaming instead of blocking operations, so that the UI remains responsive regardless of library size.

#### Acceptance Criteria

1. WHEN implementing directory traversal THEN the system SHALL use `tokio::fs::read_dir` and async iteration instead of `WalkDir`
2. WHEN processing files THEN the system SHALL use `tokio::fs::metadata` and async file operations instead of `std::fs`
3. WHEN scanning large directories THEN the system SHALL process files in chunks of 10-50 with `tokio::task::yield_now()` between chunks
4. WHEN emitting events THEN the system SHALL use Tauri's `window.emit()` for non-blocking communication
5. WHEN scan commands execute THEN the system SHALL return immediately and run scanning in a background task

### Requirement 11

**User Story:** As a developer, I want to replace the current blocking scan architecture with a streaming, cancellable system, so that users never experience application freezing.

#### Acceptance Criteria

1. WHEN implementing the new scan command THEN the system SHALL replace `scan_directory_command` with `start_scan_command` that returns immediately
2. WHEN scanning runs THEN the system SHALL use a background `tokio::spawn` task that can be cancelled via `AbortHandle`
3. WHEN processing files THEN the system SHALL emit events for every 10-50 photos processed, not wait for completion
4. WHEN users cancel scanning THEN the system SHALL stop the background task within 1 second and emit a "scan-cancelled" event
5. WHEN memory usage is high THEN the system SHALL implement backpressure by pausing file processing until memory is available

### Requirement 12

**User Story:** As a user with accessibility needs, I want the scanning process to be accessible through screen readers and keyboard navigation, so that I can use the application effectively.

#### Acceptance Criteria

1. WHEN scanning progress is displayed THEN the system SHALL provide screen reader announcements for major milestones
2. WHEN the cancel button is focused THEN the system SHALL be accessible via keyboard navigation
3. WHEN progress information updates THEN the system SHALL use appropriate ARIA live regions for screen readers
4. WHEN scanning completes THEN the system SHALL announce the completion and results to screen readers
5. WHEN errors occur THEN the system SHALL ensure error messages are accessible to assistive technologies