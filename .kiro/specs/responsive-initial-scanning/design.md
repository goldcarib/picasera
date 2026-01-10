# Responsive Initial Scanning Design

## Overview

Replace the current blocking `scan_directory_command` with a streaming, event-driven architecture that eliminates UI freezing. The core change is moving from "scan everything, then return" to "start scanning, emit events, return immediately".

## Architecture

### Current (Broken)
```
Frontend: await scanDirectory(path) 
    ↓ (BLOCKS until complete)
Backend: tokio::spawn_blocking + WalkDir (sync)
    ↓ (Process ALL photos)
Return: Vec<Photo> (after everything is done)
Result: UI frozen, "(Not Responding)"
```

### New (Streaming)
```
Frontend: startScan(path) → returns immediately
    ↓ (Listen to events)
Backend: tokio::spawn + async directory traversal
    ↓ (Emit events as photos found)
Events: photo-discovered, scan-progress, scan-complete
Result: Responsive UI, real-time updates
```

## Components and Interfaces

### Backend Commands

#### start_scan_command (New)
```rust
#[tauri::command]
async fn start_scan_command(path: String, window: Window) -> Result<(), String> {
    // Validate path
    // Spawn background task
    // Return immediately
}
```

#### cancel_scan_command (New)
```rust
#[tauri::command]
async fn cancel_scan_command() -> Result<(), String> {
    // Cancel background task
    // Emit scan-cancelled event
}
```

### Async Scanner (New)
```rust
async fn async_scan_directory(path: PathBuf, window: Window) {
    // Use tokio::fs::read_dir (async)
    // Process in chunks of 20-50 files
    // tokio::task::yield_now() between chunks
    // Emit events for each photo
}
```

### Frontend Changes
```typescript
// Replace blocking call
const photos = await scanDirectory(path); // OLD

// With event-driven approach
startScan(path); // NEW - returns immediately
// Listen to events for updates
```

## Data Models

### Events
```typescript
interface ScanStarted {
  path: string;
  timestamp: number;
}

interface PhotoDiscovered {
  photo: Photo;
  index: number;
}

interface ScanProgress {
  processed: number;
  current_path: string;
}

interface ScanComplete {
  total_photos: number;
  duration_ms: number;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

**Property 1: Command returns immediately**
*For any* scan command invocation, the command should return within 100ms without waiting for scan completion
**Validates: Requirements 1.1**

**Property 2: Event emission timing**
*For any* scan operation, a "scan-started" event should be emitted immediately after command invocation
**Validates: Requirements 1.2**

**Property 3: Streaming photo discovery**
*For any* photo discovered during scanning, a "photo-discovered" event should be emitted in real-time, not batched
**Validates: Requirements 1.3**

**Property 4: Cancellation responsiveness**
*For any* scan cancellation request, the background task should stop within 1 second and emit a "scan-cancelled" event
**Validates: Requirements 11.4**

**Property 5: Async API usage**
*For any* file system operation during scanning, the system should use tokio async APIs instead of synchronous std::fs
**Validates: Requirements 10.1, 10.2**

## Error Handling

- Path validation errors: Return immediately, don't start background task
- File access errors: Skip file, continue scanning, emit error count in progress
- Cancellation: Clean up resources, emit cancellation event

## Testing Strategy

### Unit Tests
- Test command returns immediately
- Test event emission timing
- Test cancellation mechanism

### Property-Based Tests
Use **quickcheck** for Rust with 100+ iterations:
- Generate random directory structures
- Verify streaming behavior
- Test cancellation at random points
- Verify no UI blocking occurs

## Implementation Notes

### Critical Changes
1. Replace `WalkDir` with `tokio::fs::read_dir` + async recursion
2. Replace `std::fs::metadata` with `tokio::fs::metadata`
3. Add `tokio::task::yield_now()` every 20-50 files
4. Use `tokio::spawn` with `AbortHandle` for cancellation
5. Emit events immediately, don't accumulate results

### Performance
- Process 20-50 files per chunk to balance responsiveness and throughput
- Use `tokio::task::yield_now()` to prevent blocking
- Implement backpressure if event queue gets too large

### Migration
- Keep old `scan_directory_command` temporarily for compatibility
- Update frontend to use new event-driven approach
- Remove old command after testing