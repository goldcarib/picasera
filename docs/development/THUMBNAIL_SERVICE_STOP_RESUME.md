# Thumbnail Service Stop and Resume Implementation

## Overview

Task 27 has been completed, implementing stop and resume capability for the background thumbnail generation service. This allows the service to be gracefully stopped and resumed, including automatic detection of missing thumbnails on app restart.

## Implementation Details

### Backend Changes (Rust)

#### 1. ThumbnailService State Management

**File: `src-tauri/src/thumbnail_service.rs`**

- Made `ThumbnailService` cloneable by adding `#[derive(Clone)]`
- Added `detect_missing_thumbnails()` static method to identify photos without cached thumbnails
- The existing `stop()` method sets the `is_running` flag to false
- The processing loop checks `is_running` flag and breaks gracefully when stopped

```rust
/// Detect photos that are missing thumbnails
/// This is used for resume capability - on app restart, we can detect
/// which photos still need thumbnails and resume processing
pub fn detect_missing_thumbnails(photo_paths: &[String]) -> Vec<String> {
    let mut missing = Vec::new();
    
    for path in photo_paths {
        match cache::get_cached_thumbnail(path) {
            Ok(Some(_)) => {
                // Thumbnail exists, skip
            }
            Ok(None) => {
                // No thumbnail, add to missing list
                missing.push(path.clone());
            }
            Err(e) => {
                // Error checking cache, assume missing
                eprintln!("Error checking cache for {}: {}", path, e);
                missing.push(path.clone());
            }
        }
    }
    
    eprintln!("Detected {} photos missing thumbnails out of {}", missing.len(), photo_paths.len());
    missing
}
```

#### 2. Shared State for Service Instance

**File: `src-tauri/src/commands/thumbnail_commands.rs`**

- Added `ThumbnailServiceState` struct to hold a shared service instance
- Modified `start_thumbnail_service_command` to use the shared state
- Added three new commands:
  - `stop_thumbnail_service_command` - Stops the background service
  - `is_thumbnail_service_running_command` - Checks if service is running
  - `detect_missing_thumbnails_command` - Detects photos without thumbnails

```rust
/// Shared state for the thumbnail service
pub struct ThumbnailServiceState {
    pub service: Mutex<Option<ThumbnailService>>,
}
```

#### 3. Command Registration

**File: `src-tauri/src/lib.rs`**

- Registered the `ThumbnailServiceState` as managed state
- Added the three new commands to the invoke handler

### Frontend Changes (TypeScript)

#### Updated useTauri Hook

**File: `src/hooks/useTauri.ts`**

Added three new methods to the hook:

```typescript
/**
 * Stop the background thumbnail generation service
 */
stopThumbnailService: async (): Promise<void> => {
  try {
    await invoke('stop_thumbnail_service_command');
  } catch (error) {
    handleError('Stop thumbnail service', error);
  }
},

/**
 * Check if the thumbnail service is currently running
 * @returns true if the service is running, false otherwise
 */
isThumbnailServiceRunning: async (): Promise<boolean> => {
  try {
    const result = await invoke<boolean>('is_thumbnail_service_running_command');
    return result;
  } catch (error) {
    return handleError('Check thumbnail service status', error);
  }
},

/**
 * Detect photos that are missing thumbnails
 * This is used for resume capability - on app restart, we can detect
 * which photos still need thumbnails and resume processing
 * @param photoPaths Array of all photo paths to check
 * @returns Array of photo paths that don't have cached thumbnails
 */
detectMissingThumbnails: async (photoPaths: string[]): Promise<string[]> => {
  try {
    const result = await invoke<string[]>('detect_missing_thumbnails_command', { photoPaths });
    return result;
  } catch (error) {
    return handleError('Detect missing thumbnails', error);
  }
},
```

## Usage Examples

### Stopping the Service

```typescript
const { stopThumbnailService } = useTauri();

// Stop the background thumbnail generation
await stopThumbnailService();
```

### Checking Service Status

```typescript
const { isThumbnailServiceRunning } = useTauri();

// Check if service is running
const isRunning = await isThumbnailServiceRunning();
console.log(`Service is ${isRunning ? 'running' : 'stopped'}`);
```

### Resume on App Restart

```typescript
const { detectMissingThumbnails, startThumbnailService } = useTauri();

// On app startup, detect photos that need thumbnails
const allPhotoPaths = photos.map(p => p.path);
const missingThumbnails = await detectMissingThumbnails(allPhotoPaths);

if (missingThumbnails.length > 0) {
  console.log(`Resuming thumbnail generation for ${missingThumbnails.length} photos`);
  
  // Start service with only the missing photos
  await startThumbnailService(missingThumbnails);
}
```

### Complete Resume Flow Example

```typescript
// In your app initialization code
useEffect(() => {
  const resumeThumbnailGeneration = async () => {
    // Load photos from cache
    const cachedPhotos = await loadIndex();
    
    if (cachedPhotos.length > 0) {
      // Detect which photos are missing thumbnails
      const photoPaths = cachedPhotos.map(p => p.path);
      const missing = await detectMissingThumbnails(photoPaths);
      
      if (missing.length > 0) {
        console.log(`Found ${missing.length} photos without thumbnails`);
        
        // Resume generation for missing thumbnails
        await startThumbnailService(missing);
        
        // Listen for progress
        const unlisten = await listen('thumbnail-service-progress', (event) => {
          const { completed, total } = event.payload;
          console.log(`Progress: ${completed}/${total}`);
        });
        
        // Listen for completion
        const unlistenComplete = await listen('thumbnail-service-complete', (event) => {
          const { completed, failed, total } = event.payload;
          console.log(`Complete: ${completed} succeeded, ${failed} failed out of ${total}`);
          unlisten();
          unlistenComplete();
        });
      }
    }
  };
  
  resumeThumbnailGeneration();
}, []);
```

## Key Features

### 1. Graceful Stop
- The service checks the `is_running` flag in the processing loop
- When stopped, it breaks the loop cleanly without corrupting state
- Emits final progress event before stopping

### 2. Resume Capability
- `detect_missing_thumbnails()` scans all photos and identifies those without cached thumbnails
- On app restart, the frontend can call this to find incomplete work
- The service can then be restarted with only the missing photos

### 3. State Persistence
- The service instance is stored in Tauri's managed state
- This allows multiple commands to access the same service instance
- Prevents creating duplicate services

### 4. Error Handling
- All commands return `Result<T, String>` for proper error handling
- Missing thumbnails are detected even if cache checks fail
- Service state is protected by Mutex for thread safety

## Requirements Validation

This implementation satisfies **Requirement 10.6**:

> WHEN the background process is running THEN the system SHALL allow the user to close the application and resume processing on next launch

✅ **Stop capability**: Service can be stopped via `stop_thumbnail_service_command`
✅ **Graceful shutdown**: Processing loop checks `is_running` flag and breaks cleanly
✅ **Resume detection**: `detect_missing_thumbnails_command` identifies incomplete work
✅ **Resume processing**: Service can be restarted with only missing photos

## Testing

The implementation includes existing property-based tests that verify:
- Chunked processing consistency (Property 15)
- Display order prioritization
- All photos are processed in chunks

Additional manual testing should verify:
1. Service can be stopped mid-processing
2. On restart, missing thumbnails are correctly detected
3. Service resumes with only the missing photos
4. No duplicate processing occurs

## Future Enhancements

Potential improvements for future iterations:
1. Persist service state to disk for more robust resume
2. Add pause/resume UI controls in the frontend
3. Show resume progress in a notification or status bar
4. Add priority queue for user-requested thumbnails
