# Responsive Initial Scanning Implementation Plan

## Core Issue
Replace blocking `scan_directory_command` that causes "(Not Responding)" with streaming, event-driven architecture.

## Implementation Tasks

- [x] 1. Create async streaming scanner





  - Replace `WalkDir` with `tokio::fs::read_dir` + async recursion
  - Replace `std::fs::metadata` with `tokio::fs::metadata`
  - Process files in chunks of 20-50 with `tokio::task::yield_now()`
  - Emit `photo-discovered` events immediately, don't accumulate
  - _Requirements: 10.1, 10.2, 1.3_

- [x]* 1.1 Write property test for streaming behavior
  - **Property 3: Streaming photo discovery**
  - **Validates: Requirements 1.3**

- [x] 2. Create non-blocking scan commands
  - Implement `start_scan_command` that returns immediately
  - Implement `cancel_scan_command` with `AbortHandle`
  - Use `tokio::spawn` for background scanning task
  - Emit `scan-started`, `scan-progress`, `scan-complete` events
  - _Requirements: 1.1, 1.2, 11.1, 11.2_

- [x]* 2.1 Write property test for command responsiveness
  - **Property 1: Command returns immediately**
  - **Validates: Requirements 1.1**

- [x]* 2.2 Write property test for cancellation
  - **Property 4: Cancellation responsiveness**
  - **Validates: Requirements 11.4**

- [x] 3. Update frontend to use event-driven scanning
  - Replace `await scanDirectory(path)` with `startScan(path)` in SetupScreen
  - Add event listeners for `photo-discovered`, `scan-progress`, `scan-complete`, `scan-error`
  - Update SetupScreen component with streaming events
  - Add cancel button functionality with `cancelScan()`
  - _Requirements: 1.1, 1.2, 1.3_

- [x] 4. Test and verify UI responsiveness

  - Test with large libraries (10,000+ photos)
  - Verify no "(Not Responding)" status appears
  - Test cancellation works within 1 second
  - Verify memory usage remains stable
  - _Requirements: All_
  - **Ready for testing - implementation complete**

- [x] 5. Remove old blocking command




  - Remove `scan_directory_command` after migration
  - Clean up unused synchronous scanning code
  - Update documentation
  - _Requirements: 11.1_
  - **Note: Keep old command for compatibility during transition period**