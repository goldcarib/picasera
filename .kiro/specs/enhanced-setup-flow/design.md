# Design Document

## Overview

The Enhanced Setup Flow redesigns the initial photo import experience in Picasera to provide users with three flexible import options instead of only custom folder selection. Users can choose to scan common system folders (Documents, Pictures, Desktop, Downloads), scan their entire computer, or select a custom folder. This design also removes the problematic automatic folder-based album creation feature.

### Key Design Goals

1. **Flexibility**: Provide multiple import methods to accommodate different user preferences and use cases
2. **Clarity**: Make the import process intuitive with clear visual feedback
3. **Performance**: Maintain fast scanning performance regardless of import method chosen
4. **Reliability**: Remove broken folder-based album creation to improve system stability
5. **Consistency**: Ensure all import methods follow the same scanning and indexing workflow

## Architecture

### Component Structure

```
SetupScreen (Enhanced)
├── ImportOptionsSelector
│   ├── CommonFoldersOption
│   │   └── FolderToggles (horizontal layout)
│   ├── WholeComputerOption
│   └── CustomFolderOption
├── ImportPreview (shows what will be scanned)
├── ImportButton (context-aware enable/disable)
└── ScanProgress (reused from current implementation)
```

### Data Flow

```
User selects import option
    ↓
UI updates to show relevant controls
    ↓
User configures selection (toggles/folder)
    ↓
Import button becomes enabled
    ↓
User clicks Import
    ↓
Backend: scan_directory_command (NOT scan_directory_with_albums_command)
    ↓
Progressive photo loading (existing behavior)
    ↓
Save photos to database (NO albums)
    ↓
Transition to gallery view
```

## Components and Interfaces

### Frontend Components

#### SetupScreen (Enhanced)

**Purpose**: Main container for the setup flow with enhanced import options

**State**:
```typescript
interface SetupScreenState {
  importMode: 'common' | 'whole' | 'custom' | null;
  commonFolders: {
    documents: boolean;
    pictures: boolean;
    desktop: boolean;
    downloads: boolean;
  };
  customFolderPath: string | null;
  scanning: boolean;
  scanProgress: ScanProgress | null;
  error: string | null;
}
```

**Key Methods**:
- `handleImportModeChange(mode)`: Updates selected import mode
- `handleFolderToggle(folder)`: Toggles common folder selection
- `handleCustomFolderSelect()`: Opens folder dialog
- `handleImport()`: Initiates scan based on selected mode
- `isImportEnabled()`: Determines if import button should be enabled

#### ImportOptionsSelector

**Purpose**: Renders the three import option radio buttons

**Props**:
```typescript
interface ImportOptionsSelectorProps {
  selectedMode: 'common' | 'whole' | 'custom' | null;
  onModeChange: (mode: 'common' | 'whole' | 'custom') => void;
}
```

#### FolderToggles

**Purpose**: Horizontal toggle controls for common folders

**Props**:
```typescript
interface FolderTogglesProps {
  folders: {
    documents: boolean;
    pictures: boolean;
    desktop: boolean;
    downloads: boolean;
  };
  onToggle: (folder: keyof FolderTogglesProps['folders']) => void;
  folderPaths: {
    documents: string;
    pictures: string;
    desktop: string;
    downloads: string;
  };
}
```

**Layout**: Horizontal flexbox with 4 toggle cards showing folder name and path

#### ImportPreview

**Purpose**: Shows what will be scanned before import starts

**Props**:
```typescript
interface ImportPreviewProps {
  mode: 'common' | 'whole' | 'custom' | null;
  selectedFolders?: string[];
  customPath?: string;
}
```

**Display Logic**:
- Common mode: List of selected folder paths
- Whole computer: Warning about scan duration + estimated drive count
- Custom: Selected folder path
- None: Empty state

### Backend Commands

#### get_system_folders_command

**Purpose**: Returns paths to common system folders

**Signature**:
```rust
#[tauri::command]
pub fn get_system_folders_command() -> Result<SystemFolders, String>
```

**Returns**:
```rust
#[derive(Debug, Clone, serde::Serialize)]
pub struct SystemFolders {
    pub documents: Option<String>,
    pub pictures: Option<String>,
    pub desktop: Option<String>,
    pub downloads: Option<String>,
}
```

**Implementation**: Uses `dirs` crate to get platform-specific folder paths

#### scan_multiple_directories_command

**Purpose**: Scans multiple directories in a single operation

**Signature**:
```rust
#[tauri::command]
pub async fn scan_multiple_directories_command(
    paths: Vec<String>,
    window: Window
) -> Result<Vec<Photo>, String>
```

**Behavior**:
- Validates all paths before scanning
- Scans directories in parallel using rayon
- Deduplicates photos found in multiple paths
- Emits photo-discovered events for progressive loading
- Returns combined photo list

#### scan_all_drives_command

**Purpose**: Scans all accessible drives on the system

**Signature**:
```rust
#[tauri::command]
pub async fn scan_all_drives_command(
    window: Window
) -> Result<Vec<Photo>, String>
```

**Behavior**:
- Enumerates all mounted drives/volumes
- Skips system directories (Windows, Program Files, etc.)
- Handles permission errors gracefully
- Emits progress events with current drive/directory
- Returns all discovered photos

### Modified Backend Commands

#### scan_directory_command (Updated)

**Changes**: This command will be used for ALL import modes (replacing scan_directory_with_albums_command)

**Behavior**: 
- Scans directory recursively
- Extracts photo metadata
- Emits photo-discovered events
- **DOES NOT** create albums
- Returns only photos

## Data Models

### SystemFolders (New)

```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemFolders {
    pub documents: Option<String>,
    pub pictures: Option<String>,
    pub desktop: Option<String>,
    pub downloads: Option<String>,
}
```

### ImportConfig (New)

```typescript
interface ImportConfig {
  mode: 'common' | 'whole' | 'custom';
  paths?: string[]; // For common and custom modes
}
```

### Photo (Unchanged)

Existing Photo model remains the same - no changes needed

### Album (Deprecated for Auto-Creation)

The Album model still exists for manual album creation, but will NOT be automatically created during scanning

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Mutual exclusivity of import options

*For any* user interaction with import options, selecting one option should deselect all other options, ensuring only one import mode is active at a time.

**Validates: Requirements 1.3**

### Property 2: Folder toggle state management

*For any* combination of folder toggles (Documents, Pictures, Desktop, Downloads), the system state should accurately reflect which folders are selected for scanning.

**Validates: Requirements 2.2, 2.3**

### Property 3: Import button enablement logic

*For any* import mode and configuration state, the import button should be enabled if and only if the configuration is valid (common mode with at least one folder, whole computer mode selected, or custom mode with folder selected).

**Validates: Requirements 1.5, 2.4**

### Property 4: Scan path correctness

*For any* import configuration, when the import button is clicked, the system should scan exactly the paths specified by the configuration and no others.

**Validates: Requirements 2.5, 4.4**

### Property 5: Error handling consistency

*For any* import mode, when an error occurs during scanning, the system should display a user-friendly error message and allow the user to retry without losing their configuration.

**Validates: Requirements 5.5**

### Property 6: No automatic album creation

*For any* directory scan operation, the system should NOT create folder-based albums automatically, regardless of the directory structure discovered.

**Validates: Requirements 6.1**

### Property 7: Progress event emission

*For any* import mode, during the scanning process, the system should emit photo-discovered events for progressive loading, ensuring consistent user experience across all modes.

**Validates: Requirements 5.1, 5.2**

### Property 8: Database persistence consistency

*For any* completed scan operation, the system should save all discovered photos to the database and transition to the gallery view, regardless of which import mode was used.

**Validates: Requirements 5.3, 5.4**

### Property 9: UI state reactivity

*For any* change in import configuration (mode selection, folder toggle, custom folder selection), the UI should update immediately to reflect the new state, including preview information and button enablement.

**Validates: Requirements 7.4**

### Property 10: Permission error handling

*For any* directory that cannot be accessed due to permissions, the system should skip that directory gracefully and continue scanning other accessible locations without crashing.

**Validates: Requirements 3.3**

## Error Handling

### Frontend Error Scenarios

1. **No folder selected in custom mode**: Disable import button, show helper text
2. **No folders toggled in common mode**: Disable import button, show helper text
3. **Folder dialog cancelled**: Deselect custom mode option, return to initial state
4. **Scan fails**: Display error message, keep configuration, allow retry
5. **System folders unavailable**: Show warning, allow custom folder selection

### Backend Error Scenarios

1. **Invalid path**: Return user-friendly error "Folder not found or inaccessible"
2. **Permission denied**: Skip directory, log warning, continue with accessible paths
3. **No photos found**: Return empty array (not an error), frontend shows "No photos found"
4. **Disk read error**: Return error with retry suggestion
5. **Database write failure**: Return error, suggest checking disk space

### Error Recovery

- All errors should preserve user's configuration choices
- Retry button should re-attempt with same configuration
- Errors should not crash the application
- Detailed errors logged to console for debugging

## Testing Strategy

### Unit Tests

**Frontend (React Testing Library)**:
- Import option selection and mutual exclusivity
- Folder toggle state management
- Import button enable/disable logic
- UI state updates on configuration changes
- Error message display
- Preview information rendering

**Backend (Rust)**:
- System folder path retrieval across platforms
- Path validation and canonicalization
- Multiple directory scanning and deduplication
- Drive enumeration and system directory filtering
- Permission error handling

### Property-Based Tests

**Property Testing Library**: Use `quickcheck` for Rust, `fast-check` for TypeScript

**Properties to Test**:
1. Folder toggle combinations always produce valid state
2. Import button enablement logic is consistent
3. Scan operations never create albums
4. All import modes emit progress events
5. Error handling preserves configuration state

**Test Configuration**: Each property test should run a minimum of 100 iterations

### Integration Tests

1. **End-to-end import flow**: Select each mode, configure, import, verify photos loaded
2. **Cross-platform folder paths**: Verify system folders work on Windows, macOS, Linux
3. **Large directory handling**: Test with 10,000+ photos
4. **Permission scenarios**: Test with read-only and inaccessible directories
5. **Database persistence**: Verify photos saved correctly for all modes

### Manual Testing Checklist

- [ ] All three import modes work correctly
- [ ] Folder toggles display correct paths
- [ ] Whole computer scan shows appropriate warning
- [ ] Custom folder dialog opens and closes properly
- [ ] Import button enables/disables correctly
- [ ] Progress feedback shows during scanning
- [ ] Photos appear in gallery after import
- [ ] No albums created automatically
- [ ] Error messages are user-friendly
- [ ] Works on Windows, macOS, and Linux

## Implementation Notes

### Platform-Specific Considerations

**Windows**:
- Use `dirs::document_dir()`, `dirs::picture_dir()`, etc.
- Drive enumeration via `std::fs::read_dir("C:\\")`
- Skip `C:\\Windows`, `C:\\Program Files`, `C:\\Program Files (x86)`

**macOS**:
- Use `dirs` crate for standard folders
- Drive enumeration via `/Volumes`
- Skip `/System`, `/Library`, `/private`

**Linux**:
- Use `dirs` crate for XDG directories
- Drive enumeration via `/mnt` and `/media`
- Skip `/sys`, `/proc`, `/dev`, `/root`

### Performance Optimizations

1. **Parallel scanning**: Use rayon for multi-directory scanning
2. **Deduplication**: Use HashSet to track seen photo paths
3. **Early filtering**: Check file extensions before metadata extraction
4. **Chunked progress**: Emit events in batches to avoid UI flooding
5. **Lazy loading**: Load first 30 photos quickly, continue in background

### Migration from Current Implementation

1. **Remove album creation**: Stop calling `scan_directory_with_albums_command`
2. **Update SetupScreen**: Replace single folder button with new UI
3. **Update GalleryView**: Remove folder-based album loading
4. **Update useTauri hook**: Add new scan commands
5. **Database**: No schema changes needed (albums table remains for manual albums)

### Backward Compatibility

- Existing manual albums are preserved
- Existing photo index remains valid
- Settings and preferences unchanged
- No data migration required

## UI/UX Design

### Visual Hierarchy

1. **Header**: "Picasera is ready to search for pictures on your computer"
2. **Import Options**: Three large, clear radio button cards
3. **Configuration Area**: Conditional rendering based on selected option
4. **Preview**: Shows what will be scanned
5. **Import Button**: Large, prominent, context-aware

### Styling Guidelines

- Use existing Tailwind classes for consistency
- Folder toggles: Horizontal flexbox with gap-4
- Toggle cards: White/cream background with hover effects
- Import button: Same style as current "Select Photo Folder" button
- Preview area: Subtle gray background with padding
- Warning messages: Amber/yellow color scheme

### Responsive Design

- Desktop: Full horizontal layout for toggles
- Tablet: 2x2 grid for toggles
- Mobile: Vertical stack for toggles

### Accessibility

- All interactive elements keyboard accessible
- ARIA labels for screen readers
- Focus indicators on all controls
- Error messages announced to screen readers
- Sufficient color contrast for all text

## Security Considerations

### Path Validation

- All user-provided paths must be validated and canonicalized
- Prevent path traversal attacks
- Check paths exist and are directories before scanning
- Validate system folder paths from `dirs` crate

### Permission Handling

- Never attempt to access system-protected directories
- Handle permission errors gracefully without exposing system details
- Don't log full paths in production builds
- Respect OS-level access controls

### Resource Limits

- Limit concurrent directory scans to prevent resource exhaustion
- Implement timeout for whole computer scans (suggest custom folder if too long)
- Monitor memory usage during large scans
- Provide cancel option for long-running scans

## Future Enhancements

1. **Saved import configurations**: Remember user's preferred import method
2. **Scheduled re-scans**: Automatically detect new photos in configured folders
3. **Exclude patterns**: Allow users to exclude specific subdirectories
4. **Network drives**: Support for scanning network-attached storage
5. **Import history**: Show previous import operations and results
6. **Incremental scanning**: Only scan for new/changed photos on re-import
