# Design Document: Extension System

## Overview

This feature introduces a plugin/extension system that allows developers to extend Picasero's functionality through self-contained modules. Extensions can add photo processing capabilities, batch operations, export formats, and custom workflows while maintaining security, stability, and performance.

The design uses a **subprocess-based architecture** where extensions run as separate processes, communicating with Picasero through a JSON-RPC protocol. This provides strong isolation, security, and cross-platform compatibility.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                   Picasero Main Process                      │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  Extension   │  │  Extension   │  │     UI       │      │
│  │   Registry   │  │   Manager    │  │ Integration  │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
                          │
                    JSON-RPC over stdio
                          │
┌─────────────────────────────────────────────────────────────┐
│                Extension Process (Subprocess)                │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  Extension   │  │  Picasero    │  │   Photo      │      │
│  │    Code      │  │     API      │  │ Processing   │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
```

### Extension Directory Structure

```
~/.picasera/extensions/
├── duplicate-finder/              # Built-in extension
│   ├── manifest.json
│   ├── extension.exe              # Compiled binary (Windows)
│   ├── extension                  # Compiled binary (Unix)
│   └── README.md
├── batch-converter/               # Built-in extension
│   ├── manifest.json
│   ├── extension.exe
│   └── settings-schema.json
├── photo-collage/                 # Built-in extension
│   ├── manifest.json
│   ├── extension.exe
│   └── templates/
│       ├── grid-2x2.json
│       └── grid-3x3.json
└── my-custom-extension/           # User extension
    ├── manifest.json
    ├── extension.exe
    └── icon.png
```

### Manifest Format

```json
{
  "id": "com.picasera.duplicate-finder",
  "name": "Duplicate Finder",
  "version": "1.0.0",
  "description": "Find near-duplicate photos using perceptual hashing",
  "author": "Picasera Team",
  "entry_point": "extension.exe",
  "min_app_version": "0.1.0",
  "permissions": [
    "read_photos",
    "read_metadata"
  ],
  "ui_hooks": [
    {
      "type": "menu",
      "location": "tools",
      "label": "Find Duplicates...",
      "icon": "duplicate"
    },
    {
      "type": "context_menu",
      "label": "Find Similar Photos",
      "selection": "single"
    }
  ],
  "settings_schema": "settings-schema.json",
  "is_builtin": true
}
```

## Components and Interfaces

### Backend Components

#### 1. Extension Registry

```rust
pub struct ExtensionRegistry {
    extensions: HashMap<String, Extension>,
    enabled_extensions: HashSet<String>,
}

impl ExtensionRegistry {
    /// Scans extension directory and loads all valid extensions
    pub fn discover_extensions(&mut self, extensions_dir: &Path) -> Result<(), String>;
    
    /// Validates and registers an extension
    pub fn register_extension(&mut self, extension: Extension) -> Result<(), String>;
    
    /// Gets all registered extensions
    pub fn get_extensions(&self) -> Vec<&Extension>;
    
    /// Gets a specific extension by ID
    pub fn get_extension(&self, id: &str) -> Option<&Extension>;
    
    /// Checks if an extension is enabled
    pub fn is_enabled(&self, id: &str) -> bool;
}
```

#### 2. Extension Model

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry_point: PathBuf,
    pub min_app_version: String,
    pub permissions: Vec<Permission>,
    pub ui_hooks: Vec<UiHook>,
    pub settings_schema: Option<PathBuf>,
    pub is_builtin: bool,
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Permission {
    ReadPhotos,
    WritePhotos,
    ReadMetadata,
    WriteMetadata,
    CreatePhotos,
    DeletePhotos,
    NetworkAccess,
    FileSystemAccess(PathBuf),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiHook {
    pub hook_type: UiHookType,
    pub location: Option<String>,
    pub label: String,
    pub icon: Option<String>,
    pub selection: Option<SelectionType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UiHookType {
    Menu,
    Toolbar,
    ContextMenu,
    SettingsPanel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SelectionType {
    None,
    Single,
    Multiple,
}
```

#### 3. Extension Manager

```rust
pub struct ExtensionManager {
    registry: Arc<Mutex<ExtensionRegistry>>,
    running_extensions: HashMap<String, ExtensionProcess>,
}

impl ExtensionManager {
    /// Executes an extension with given input
    pub async fn execute_extension(
        &mut self,
        extension_id: &str,
        input: ExtensionInput,
        progress_callback: impl Fn(f32, String),
    ) -> Result<ExtensionOutput, String>;
    
    /// Starts an extension process
    fn start_extension_process(&mut self, extension: &Extension) -> Result<ExtensionProcess, String>;
    
    /// Sends a request to an extension process
    async fn send_request(&self, process: &mut ExtensionProcess, request: JsonRpcRequest) -> Result<JsonRpcResponse, String>;
    
    /// Terminates an extension process
    fn terminate_extension(&mut self, extension_id: &str) -> Result<(), String>;
    
    /// Monitors resource usage of running extensions
    fn monitor_resources(&self) -> HashMap<String, ResourceUsage>;
}

struct ExtensionProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    stderr: BufReader<ChildStderr>,
}

struct ResourceUsage {
    cpu_percent: f32,
    memory_mb: u64,
}
```

#### 4. JSON-RPC Protocol

```rust
#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,  // "2.0"
    method: String,
    params: serde_json::Value,
    id: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,  // "2.0"
    result: Option<serde_json::Value>,
    error: Option<JsonRpcError>,
    id: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    data: Option<serde_json::Value>,
}
```

#### 5. Extension Input/Output

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct ExtensionInput {
    pub photos: Vec<PhotoInfo>,
    pub settings: serde_json::Value,
    pub output_dir: Option<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhotoInfo {
    pub path: String,
    pub metadata: PhotoMetadata,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PhotoMetadata {
    pub width: u32,
    pub height: u32,
    pub date_created: i64,
    pub exif: Option<ExifData>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtensionOutput {
    pub success: bool,
    pub message: Option<String>,
    pub created_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub data: Option<serde_json::Value>,
}
```

#### 6. Tauri Commands

```rust
/// Gets all registered extensions
#[tauri::command]
pub fn get_extensions() -> Result<Vec<Extension>, String>;

/// Executes an extension
#[tauri::command]
pub async fn execute_extension(
    extension_id: String,
    photo_paths: Vec<String>,
    settings: serde_json::Value,
) -> Result<ExtensionOutput, String>;

/// Enables/disables an extension
#[tauri::command]
pub fn set_extension_enabled(extension_id: String, enabled: bool) -> Result<(), String>;

/// Gets extension settings schema
#[tauri::command]
pub fn get_extension_settings_schema(extension_id: String) -> Result<serde_json::Value, String>;

/// Saves extension settings
#[tauri::command]
pub fn save_extension_settings(
    extension_id: String,
    settings: serde_json::Value,
) -> Result<(), String>;
```

### Frontend Components

#### 1. Extension Store

```typescript
interface ExtensionStore {
  extensions: Extension[];
  runningExtensions: Map<string, ExtensionExecution>;
  
  loadExtensions: () => Promise<void>;
  executeExtension: (extensionId: string, photos: Photo[], settings: any) => Promise<ExtensionOutput>;
  setExtensionEnabled: (extensionId: string, enabled: boolean) => Promise<void>;
  getExtensionSettings: (extensionId: string) => any;
  saveExtensionSettings: (extensionId: string, settings: any) => Promise<void>;
}

interface ExtensionExecution {
  extensionId: string;
  progress: number;
  status: string;
  startTime: number;
}
```

#### 2. Extension Menu Integration

```typescript
export const ExtensionMenuItems: React.FC = () => {
  const { extensions } = useExtensionStore();
  const { selectedPhotos } = usePhotoStore();
  
  const menuExtensions = extensions.filter(ext => 
    ext.ui_hooks.some(hook => hook.hook_type === 'Menu')
  );
  
  return (
    <>
      {menuExtensions.map(ext => (
        <MenuItem
          key={ext.id}
          onClick={() => handleExtensionClick(ext.id)}
          disabled={!ext.is_enabled}
        >
          {ext.ui_hooks.find(h => h.hook_type === 'Menu')?.label}
        </MenuItem>
      ))}
    </>
  );
};
```

#### 3. Extension Context Menu Integration

```typescript
export const ExtensionContextMenu: React.FC<{ photo: Photo }> = ({ photo }) => {
  const { extensions } = useExtensionStore();
  
  const contextMenuExtensions = extensions.filter(ext =>
    ext.ui_hooks.some(hook => hook.hook_type === 'ContextMenu')
  );
  
  return (
    <>
      {contextMenuExtensions.map(ext => {
        const hook = ext.ui_hooks.find(h => h.hook_type === 'ContextMenu');
        return (
          <ContextMenuItem
            key={ext.id}
            onClick={() => handleExtensionClick(ext.id, [photo])}
            disabled={!ext.is_enabled}
          >
            {hook?.label}
          </ContextMenuItem>
        );
      })}
    </>
  );
};
```

#### 4. Extension Settings Panel

```typescript
export const ExtensionSettings: React.FC = () => {
  const { extensions } = useExtensionStore();
  const [selectedExtension, setSelectedExtension] = useState<Extension | null>(null);
  
  return (
    <div className="extension-settings">
      <div className="extension-list">
        {extensions.map(ext => (
          <ExtensionListItem
            key={ext.id}
            extension={ext}
            selected={selectedExtension?.id === ext.id}
            onSelect={() => setSelectedExtension(ext)}
          />
        ))}
      </div>
      
      {selectedExtension && (
        <div className="extension-details">
          <ExtensionInfo extension={selectedExtension} />
          <ExtensionPermissions extension={selectedExtension} />
          {selectedExtension.settings_schema && (
            <ExtensionSettingsForm extension={selectedExtension} />
          )}
        </div>
      )}
    </div>
  );
};
```

#### 5. Extension Progress Dialog

```typescript
export const ExtensionProgressDialog: React.FC<{
  extensionId: string;
  onCancel: () => void;
}> = ({ extensionId, onCancel }) => {
  const execution = useExtensionStore(state => 
    state.runningExtensions.get(extensionId)
  );
  
  if (!execution) return null;
  
  return (
    <Dialog open={true} onClose={onCancel}>
      <DialogTitle>Running Extension</DialogTitle>
      <DialogContent>
        <p>{execution.status}</p>
        <ProgressBar value={execution.progress} />
      </DialogContent>
      <DialogActions>
        <Button onClick={onCancel}>Cancel</Button>
      </DialogActions>
    </Dialog>
  );
};
```

## Data Models

### Extension Storage

Extensions are stored in the file system with their manifests and binaries. Extension settings are stored in the application database:

```sql
CREATE TABLE IF NOT EXISTS extension_settings (
    extension_id TEXT PRIMARY KEY,
    settings TEXT NOT NULL,  -- JSON
    is_enabled INTEGER NOT NULL DEFAULT 1,
    last_updated INTEGER NOT NULL
);
```

### TypeScript Types

```typescript
export interface Extension {
  id: string;
  name: string;
  version: string;
  description: string;
  author: string;
  entry_point: string;
  min_app_version: string;
  permissions: Permission[];
  ui_hooks: UiHook[];
  settings_schema: any | null;
  is_builtin: boolean;
  is_enabled: boolean;
}

export type Permission =
  | 'read_photos'
  | 'write_photos'
  | 'read_metadata'
  | 'write_metadata'
  | 'create_photos'
  | 'delete_photos'
  | 'network_access'
  | { file_system_access: string };

export interface UiHook {
  hook_type: 'menu' | 'toolbar' | 'context_menu' | 'settings_panel';
  location?: string;
  label: string;
  icon?: string;
  selection?: 'none' | 'single' | 'multiple';
}

export interface ExtensionOutput {
  success: boolean;
  message?: string;
  created_files: string[];
  modified_files: string[];
  data?: any;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Extension discovery completeness
*For any* valid extension in the extensions directory, scanning should discover and register it.
**Validates: Requirements 1.1, 1.5**

### Property 2: Manifest validation
*For any* extension manifest, validation should accept valid manifests and reject invalid ones with descriptive errors.
**Validates: Requirements 2.2, 2.5**

### Property 3: Extension loading isolation
*For any* extension that fails to load, other extensions should continue loading successfully.
**Validates: Requirements 1.4**

### Property 4: Permission enforcement
*For any* extension operation, the system should block operations that exceed declared permissions.
**Validates: Requirements 3.2, 3.3, 9.5**

### Property 5: Fault isolation
*For any* extension crash, the main application should continue running without interruption.
**Validates: Requirements 3.4**

### Property 6: Resource limit enforcement
*For any* extension exceeding resource limits, the system should terminate it gracefully.
**Validates: Requirements 3.5, 10.3**

### Property 7: Photo metadata read-only access
*For any* extension requesting photo metadata, the provided data should be read-only.
**Validates: Requirements 4.1**

### Property 8: Original file preservation
*For any* extension modifying photos, original files should be preserved unless explicitly permitted.
**Validates: Requirements 4.4**

### Property 9: Automatic indexing of created photos
*For any* photo created by an extension, the system should automatically index it.
**Validates: Requirements 4.3**

### Property 10: Progress reporting
*For any* extension batch operation, progress updates should be reported to the UI.
**Validates: Requirements 4.5, 8.3**

### Property 11: Extension execution with correct input
*For any* extension invocation, the extension should receive selected photos in the standardized format.
**Validates: Requirements 5.4, 8.1**

### Property 12: Built-in extension trust
*For any* built-in extension, it should be treated as trusted with elevated permissions.
**Validates: Requirements 6.4**

### Property 13: Extension enable/disable
*For any* extension disabled by the user, it should be unloaded and its UI elements removed.
**Validates: Requirements 7.4, 7.5**

### Property 14: Standardized output format
*For any* extension completion, the output should conform to the standardized format.
**Validates: Requirements 8.2**

### Property 15: Error display
*For any* extension error, the system should display it to the user with appropriate context.
**Validates: Requirements 8.4, 11.4**

### Property 16: Permission denial enforcement
*For any* extension with denied permissions, the system should not load it.
**Validates: Requirements 9.3**

### Property 17: Network permission approval
*For any* extension requesting network access, explicit user approval should be required.
**Validates: Requirements 9.4**

### Property 18: Asynchronous execution
*For any* extension processing photos, execution should not block the UI thread.
**Validates: Requirements 10.1**

### Property 19: Resource monitoring
*For any* running extension, the system should monitor CPU and memory usage.
**Validates: Requirements 10.2**

### Property 20: Operation queuing
*For any* multiple concurrent extension executions, operations should be queued to prevent overload.
**Validates: Requirements 10.4**

### Property 21: Resource cleanup
*For any* completed extension, all allocated resources should be released.
**Validates: Requirements 10.5**

### Property 22: Version compatibility checking
*For any* extension update, the system should verify version compatibility before loading.
**Validates: Requirements 12.1, 12.2**

### Property 23: Settings preservation on update
*For any* extension update, user settings should be preserved.
**Validates: Requirements 12.3**

### Property 24: Latest version selection
*For any* extension with multiple versions, only the latest compatible version should be loaded.
**Validates: Requirements 12.4**

### Property 25: Cleanup on removal
*For any* removed extension, all associated data should be cleaned up.
**Validates: Requirements 12.5**

## Built-in Extensions

### 1. Duplicate Finder Extension

**Purpose:** Find near-duplicate photos using perceptual hashing

**Manifest:**
```json
{
  "id": "com.picasera.duplicate-finder",
  "name": "Duplicate Finder",
  "version": "1.0.0",
  "description": "Find near-duplicate photos using perceptual hashing",
  "permissions": ["read_photos", "read_metadata"],
  "ui_hooks": [{
    "type": "menu",
    "location": "tools",
    "label": "Find Duplicates..."
  }]
}
```

**Functionality:**
- Compute perceptual hashes for all photos
- Compare hashes to find similar images
- Display results grouped by similarity
- Allow user to select which duplicates to keep/delete

### 2. Batch Converter Extension

**Purpose:** Convert photos to different formats and save to a specific folder

**Manifest:**
```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "version": "1.0.0",
  "description": "Convert photos to different formats",
  "permissions": ["read_photos", "create_photos"],
  "ui_hooks": [{
    "type": "menu",
    "location": "tools",
    "label": "Batch Convert..."
  }, {
    "type": "context_menu",
    "label": "Convert Selected Photos...",
    "selection": "multiple"
  }],
  "settings_schema": "settings-schema.json"
}
```

**Settings:**
- Output format (JPEG, PNG, WebP, TIFF)
- Quality/compression level
- Output directory
- Resize options (maintain aspect ratio, max dimensions)
- Filename pattern

**Functionality:**
- Convert selected photos to chosen format
- Apply resize if configured
- Save to output directory
- Report progress and results

### 3. Photo Collage Extension

**Purpose:** Create printable photo collages from selected photos

**Manifest:**
```json
{
  "id": "com.picasera.photo-collage",
  "name": "Photo Collage",
  "version": "1.0.0",
  "description": "Create printable photo collages",
  "permissions": ["read_photos", "create_photos"],
  "ui_hooks": [{
    "type": "menu",
    "location": "tools",
    "label": "Create Collage..."
  }, {
    "type": "context_menu",
    "label": "Create Collage from Selection",
    "selection": "multiple"
  }],
  "settings_schema": "settings-schema.json"
}
```

**Settings:**
- Template (2x2 grid, 3x3 grid, freeform, etc.)
- Output size (A4, Letter, custom)
- DPI (300 for print, 72 for screen)
- Border width and color
- Background color

**Functionality:**
- Load selected photos
- Arrange in chosen template
- Apply borders and styling
- Export as high-resolution image
- Optionally open in system image viewer

## Extension Development Guide

### Creating an Extension

#### 1. Project Structure

```
my-extension/
├── Cargo.toml              # Rust project file
├── src/
│   └── main.rs             # Extension entry point
├── manifest.json           # Extension manifest
├── settings-schema.json    # Optional settings schema
└── README.md
```

#### 2. Extension Entry Point

```rust
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    method: String,
    params: serde_json::Value,
    id: u64,
}

#[derive(Debug, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    result: Option<serde_json::Value>,
    error: Option<JsonRpcError>,
    id: u64,
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let request: JsonRpcRequest = serde_json::from_str(&line).unwrap();
        
        let response = match request.method.as_str() {
            "execute" => handle_execute(request.params),
            _ => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: -32601,
                    message: "Method not found".to_string(),
                }),
                id: request.id,
            },
        };
        
        let response_json = serde_json::to_string(&response).unwrap();
        writeln!(stdout, "{}", response_json).unwrap();
        stdout.flush().unwrap();
    }
}

fn handle_execute(params: serde_json::Value) -> JsonRpcResponse {
    // Extension logic here
    // ...
    
    JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        result: Some(serde_json::json!({
            "success": true,
            "message": "Operation completed",
            "created_files": [],
            "modified_files": [],
        })),
        error: None,
        id: 0,
    }
}
```

#### 3. Picasero Extension API (Rust Crate)

Provide a helper crate for extension developers:

```rust
// picasera-extension-api crate

pub struct ExtensionContext {
    // Helper methods for common operations
}

impl ExtensionContext {
    pub fn new() -> Self { /* ... */ }
    
    pub fn read_photo(&self, path: &str) -> Result<Vec<u8>, String> { /* ... */ }
    
    pub fn get_photo_metadata(&self, path: &str) -> Result<PhotoMetadata, String> { /* ... */ }
    
    pub fn create_photo(&self, path: &str, data: &[u8]) -> Result<(), String> { /* ... */ }
    
    pub fn report_progress(&self, progress: f32, message: &str) { /* ... */ }
    
    pub fn request_user_input(&self, prompt: &str) -> Result<String, String> { /* ... */ }
}

pub fn run_extension<F>(handler: F)
where
    F: Fn(ExtensionInput) -> Result<ExtensionOutput, String>,
{
    // Handles JSON-RPC protocol automatically
    // ...
}
```

#### 4. Example Extension Using API

```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        let ctx = ExtensionContext::new();
        
        for (i, photo) in input.photos.iter().enumerate() {
            // Process photo
            let data = ctx.read_photo(&photo.path)?;
            
            // Report progress
            let progress = (i as f32 + 1.0) / input.photos.len() as f32;
            ctx.report_progress(progress, &format!("Processing {}", photo.path));
        }
        
        Ok(ExtensionOutput {
            success: true,
            message: Some("Processing complete".to_string()),
            created_files: vec![],
            modified_files: vec![],
            data: None,
        })
    });
}
```

## Error Handling

### Extension Errors

1. **Manifest validation errors**
   - Missing required fields
   - Invalid version format
   - Unknown permissions
   - Invalid UI hook definitions

2. **Loading errors**
   - Extension binary not found
   - Binary not executable
   - Incompatible version
   - Permission denied

3. **Execution errors**
   - Extension crashed
   - Timeout exceeded
   - Resource limit exceeded
   - Invalid output format

4. **Permission errors**
   - Unauthorized file access
   - Unauthorized network access
   - Unauthorized operation

### Error Reporting

All errors should be logged and displayed to the user with:
- Extension name and ID
- Error type and message
- Suggested resolution
- Option to disable extension

## Testing Strategy

### Unit Testing

**Backend (Rust):**
- Test manifest parsing and validation
- Test permission checking
- Test JSON-RPC protocol handling
- Test resource monitoring
- Test extension process management

**Frontend (TypeScript):**
- Test extension store operations
- Test UI hook integration
- Test settings management
- Test progress reporting

### Property-Based Testing

Use `proptest` (Rust) for:
- Generate random manifests and verify validation
- Generate random permission sets and verify enforcement
- Generate random extension outputs and verify parsing

### Integration Testing

1. **Extension lifecycle**
   - Load extension
   - Execute extension
   - Monitor resources
   - Terminate extension

2. **Built-in extensions**
   - Test Duplicate Finder with sample photos
   - Test Batch Converter with various formats
   - Test Photo Collage with different templates

3. **Error scenarios**
   - Extension crashes
   - Invalid output
   - Permission violations
   - Resource exhaustion

### Security Testing

1. **Permission enforcement**
   - Verify file access restrictions
   - Verify network access restrictions
   - Verify operation restrictions

2. **Sandbox escape attempts**
   - Test path traversal attempts
   - Test privilege escalation attempts
   - Test resource exhaustion attacks

## Performance Considerations

### Extension Loading

- Load extensions lazily (on first use)
- Cache manifest parsing results
- Validate manifests in parallel

### Extension Execution

- Use process pooling for frequently used extensions
- Implement timeout mechanisms
- Monitor and limit resource usage
- Queue concurrent executions

### UI Integration

- Lazy load extension UI components
- Cache extension icons and assets
- Debounce extension menu updates

## Security Considerations

### Sandboxing

- Extensions run as separate processes
- Limited file system access
- No direct memory access to main process
- Communication only through JSON-RPC

### Permission System

- Explicit permission declarations
- User approval for sensitive permissions
- Runtime permission enforcement
- Audit logging of permission usage

### Code Signing (Future)

- Verify extension signatures
- Trusted extension registry
- Automatic updates for built-in extensions

## Implementation Notes

### Phase 1: Core Infrastructure
1. Extension registry and manifest parsing
2. Extension manager and process handling
3. JSON-RPC protocol implementation
4. Permission system

### Phase 2: UI Integration
1. Extension menu integration
2. Extension context menu integration
3. Extension settings panel
4. Progress dialog

### Phase 3: Built-in Extensions
1. Duplicate Finder
2. Batch Converter
3. Photo Collage

### Phase 4: Developer Tools
1. Extension API crate
2. Extension templates
3. Documentation
4. Validation tools

### Migration Strategy

No migration needed as this is a new feature. Extensions directory will be created on first launch.

## Future Enhancements

1. **Extension marketplace**
   - Browse and install extensions
   - User ratings and reviews
   - Automatic updates

2. **Extension SDK**
   - Visual extension builder
   - Testing framework
   - Debugging tools

3. **Advanced permissions**
   - Temporary permissions
   - Permission scopes
   - Permission revocation

4. **Extension communication**
   - Inter-extension messaging
   - Shared data storage
   - Extension dependencies
