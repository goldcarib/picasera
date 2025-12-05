# Design Document

## Overview

Add quick-access toggle buttons for AI features in the main toolbar with automatic ML model downloading. Users click a button, models download automatically if needed, and detection starts without manual setup.

## Architecture

```
User clicks toggle → Check model exists → Download if missing → Start detection
                                       ↓
                              Show progress toast
```

## Components and Interfaces

### 1. Model Download Service (Rust)

**File**: `src-tauri/src/model_downloader.rs` (new)

```rust
pub struct ModelDownloader {
    model_dir: PathBuf,
}

impl ModelDownloader {
    pub async fn download_yolo_model(&self, window: Window) -> Result<PathBuf, String>;
    pub async fn download_face_model(&self, window: Window) -> Result<PathBuf, String>;
    pub fn is_model_available(&self, model_name: &str) -> bool;
}
```

**Models**:
- YOLO: `https://github.com/ultralytics/yolov5/releases/download/v7.0/yolov5s.onnx` (28 MB)
- Face: Model URL from existing script

### 2. Download Commands (Rust)

**File**: `src-tauri/src/commands/model_commands.rs` (new)

```rust
#[tauri::command]
pub async fn download_yolo_model_command(window: Window) -> Result<String, String>;

#[tauri::command]
pub async fn download_face_model_command(window: Window) -> Result<String, String>;

#[tauri::command]
pub fn check_model_status() -> Result<ModelStatus, String>;
```

**Events**:
- `model-download-progress` - { model: string, progress: number, total: number }
- `model-download-complete` - { model: string, path: string }
- `model-download-error` - { model: string, error: string }

### 3. AI Toggle Buttons (React)

**File**: `src/components/AIToggleButtons.tsx` (new)

```typescript
export const AIToggleButtons: React.FC = () => {
  const [objectDetectionEnabled, setObjectDetectionEnabled] = useState(false);
  const [faceDetectionEnabled, setFaceDetectionEnabled] = useState(false);
  const [downloadingModel, setDownloadingModel] = useState<string | null>(null);
  
  const handleToggle = async (feature: 'object' | 'face') => {
    // Check model, download if needed, start detection
  };
  
  return (
    <>
      <button onClick={() => handleToggle('object')}>
        <Scan className="w-5 h-5" />
        {objectDetectionEnabled && <ActiveIndicator />}
      </button>
      <button onClick={() => handleToggle('face')}>
        <Users className="w-5 h-5" />
        {faceDetectionEnabled && <ActiveIndicator />}
      </button>
    </>
  );
};
```

### 4. Download Progress Toast

**File**: `src/components/GalleryView.tsx`

```typescript
{downloadingModel && (
  <div className="fixed bottom-4 right-4 bg-gray-800/95 backdrop-blur-sm ...">
    <div className="flex items-center gap-3">
      <Download className="w-4 h-4 animate-pulse" />
      <div>
        <div className="text-sm text-white">Downloading {downloadingModel} model...</div>
        <div className="text-xs text-gray-400">{downloadProgress}% complete</div>
      </div>
    </div>
  </div>
)}
```

## Data Models

### ModelStatus

```rust
#[derive(Serialize)]
pub struct ModelStatus {
    pub yolo_available: bool,
    pub face_available: bool,
    pub yolo_path: Option<String>,
    pub face_path: Option<String>,
}
```

### DownloadProgress

```rust
#[derive(Serialize)]
pub struct DownloadProgress {
    pub model_name: String,
    pub bytes_downloaded: u64,
    pub total_bytes: u64,
    pub progress_percent: f32,
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Toggle changes feature state
*For any* toggle button click, the corresponding AI feature state should change from enabled to disabled or vice versa.
**Validates: Requirements 1.3**

### Property 2: Active state shows indicator
*For any* active AI feature, the toggle button should display a visual active indicator.
**Validates: Requirements 1.4**

### Property 3: Model check before download
*For any* AI feature enable action, the system should check if the model exists before attempting download.
**Validates: Requirements 2.1**

### Property 4: Auto-download missing models
*For any* missing ML model, when the feature is enabled, the system should automatically initiate download.
**Validates: Requirements 2.2**

### Property 5: Progress notification on download
*For any* model download operation, a progress notification should be displayed with current status.
**Validates: Requirements 2.3**

### Property 6: Auto-start after download
*For any* successful model download, the corresponding AI feature should automatically start.
**Validates: Requirements 2.4**

### Property 7: Download start notification
*For any* model download start, a toast notification should appear with model name and size.
**Validates: Requirements 3.1**

### Property 8: Progress percentage accuracy
*For any* ongoing download, the displayed progress percentage should accurately reflect bytes downloaded / total bytes.
**Validates: Requirements 3.2**

### Property 9: Success notification on completion
*For any* successful model download, a success notification should be displayed.
**Validates: Requirements 3.4**

### Property 10: Button reflects all states
*For any* AI feature state (disabled, downloading, detecting, paused, complete), the toggle button should display the corresponding indicator.
**Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5**

### Property 11: Model persists in cache
*For any* downloaded model, the file should exist in the model cache directory after download completes.
**Validates: Requirements 5.1**

### Property 12: Cache checked before download
*For any* feature enable action, if a cached model exists, no download should be initiated.
**Validates: Requirements 5.2, 5.3**

### Property 13: Models persist across restarts
*For any* application restart, previously downloaded models should remain available in the cache.
**Validates: Requirements 5.5**

### Property 14: Toggle and Settings sync
*For any* state change in either the quick toggle or Settings interface, both should reflect the same state.
**Validates: Requirements 7.1, 7.2, 7.3, 7.4, 7.5**

### Property 15: Sequential multi-model downloads
*For any* scenario where multiple models need downloading, they should download one at a time, not simultaneously.
**Validates: Requirements 8.3**

### Property 16: Graceful download cancellation
*For any* application close during download, the download should be cancelled and partial files cleaned up.
**Validates: Requirements 8.4**

### Property 17: Cleanup partial downloads on restart
*For any* application restart after incomplete download, partial model files should be removed.
**Validates: Requirements 8.5**

## Error Handling

- Network errors: Show retry button
- Disk space errors: Clear message
- Corrupted models: Auto-detect and re-download
- Multiple failures: Provide manual download link

## Testing Strategy

### Unit Tests
- Model existence checking
- Download URL validation
- Cache directory creation
- File cleanup logic

### Property-Based Tests
Using `quickcheck` crate:
- Toggle state transitions
- Model cache persistence
- Progress tracking accuracy
- State synchronization between UIs

### Integration Tests
- Full flow: Toggle → Download → Detect
- Error scenarios with retry
- Multi-model download sequencing
- Settings sync verification

## Implementation Notes

### Download Implementation
```rust
use reqwest;

pub async fn download_model(url: &str, dest: &Path, window: Window) -> Result<(), String> {
    let response = reqwest::get(url).await?;
    let total_size = response.content_length().unwrap_or(0);
    
    let mut file = File::create(dest)?;
    let mut downloaded = 0u64;
    let mut stream = response.bytes_stream();
    
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        
        // Emit progress every 1%
        let progress = (downloaded as f32 / total_size as f32) * 100.0;
        window.emit("model-download-progress", { progress, downloaded, total_size })?;
    }
    
    Ok(())
}
```

### Toggle Button States
- **Disabled**: Gray icon, no indicator
- **Downloading**: Blue pulse indicator
- **Active**: White dot indicator
- **Paused**: Yellow indicator
- **Complete**: Green checkmark (brief)

### Model URLs
- YOLO: `https://github.com/ultralytics/yolov5/releases/download/v7.0/yolov5s.onnx`
- Face: From existing download script

### Cache Location
- Windows: `%APPDATA%\picasero\models\`
- macOS: `~/Library/Application Support/picasero/models/`
- Linux: `~/.local/share/picasero/models/`
