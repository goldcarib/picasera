# Cloud Backup Fixes - Implementation Tasks

## Phase 1: Fix Command Mismatches (CRITICAL) ✅ COMPLETE

### Task 1.1: Audit Backend Commands ✅
**Priority:** Critical  
**Estimated Time:** 20 minutes

#### Description
Identify all backup-related commands in the backend to create accurate mapping.

#### Steps
1. Read `src-tauri/src/commands/backup_commands.rs`
2. List all `#[tauri::command]` functions
3. Document command names and signatures
4. Create command reference document

#### Acceptance Criteria
- [x] Complete list of backend backup commands
- [x] Command signatures documented
- [x] Reference document created (BACKUP_COMMAND_REFERENCE.md)

---

### Task 1.2: Update Frontend Command Calls ✅
**Priority:** Critical  
**Estimated Time:** 45 minutes

#### Description
Fix all command mismatches in `useTauri.ts` to use correct backend command names.

#### Steps
1. Open `src/hooks/useTauri.ts`
2. Find all backup-related command calls
3. Update to match backend command names:
   - `update_backup_settings` → `set_backup_config`
   - `get_backup_settings` → `get_backup_config`
   - Verify all other backup commands
4. Test each command call
5. Ensure error handling is preserved

#### Acceptance Criteria
- [x] All backup commands use correct names (CloudBackupSettings.tsx updated)
- [x] No "command not found" errors (fixed update_backup_settings → set_backup_config)
- [x] Configuration saves successfully (proper config merge implemented)
- [x] Configuration loads successfully (get_backup_config used correctly)
- [x] Error handling works correctly (preserved in updated code)

---

## Phase 2: Create Dedicated Backup Window ✅ COMPLETE

### Task 2.1: Add Backup Window Configuration ✅
**Priority:** High  
**Estimated Time:** 60 minutes

#### Description
Configure a new Tauri window specifically for backup functionality.

#### Steps
1. Open `src-tauri/src/main.rs`
2. Add backup window configuration in window builder
3. Set window properties:
   - Title: "Cloud Backup"
   - Size: 800x600 (minimum 600x400)
   - Resizable: true
   - Center on screen
4. Create window management commands:
   - `open_backup_window`
   - `close_backup_window`
   - `focus_backup_window`
5. Implement single-instance logic (prevent duplicates)
6. Test window creation and lifecycle

#### Acceptance Criteria
- [x] Backup window configuration added (window_commands.rs created)
- [x] Window opens with correct size and title (800x600, "Cloud Backup")
- [x] Window is resizable (min 600x400)
- [x] Only one backup window can be open at a time (focus if exists)
- [x] Window management commands work correctly (4 commands registered)

---

### Task 2.2: Create Backup Toolbar Icon ✅
**Priority:** High  
**Estimated Time:** 30 minutes

#### Description
Add a cloud backup icon to the main toolbar for quick access.

#### Steps
1. Open `src/components/GalleryView.tsx`
2. Import `Cloud` icon from lucide-react
3. Add backup icon button next to settings icon
4. Style consistently with other toolbar icons
5. Add tooltip: "Cloud Backup"
6. Create click handler to open backup window
7. Test icon appearance and interaction

#### Acceptance Criteria
- [x] Backup icon appears in main toolbar (Cloud icon added)
- [x] Icon is properly positioned and styled (before Settings icon)
- [x] Tooltip shows "Cloud Backup" on hover (title attribute)
- [x] Click opens backup window (invoke open_backup_window)
- [x] Icon matches toolbar design (consistent styling)

---

### Task 2.3: Create BackupWindow Component ✅
**Priority:** High  
**Estimated Time:** 90 minutes

#### Description
Create a dedicated React component for the backup window interface.

#### Steps
1. Create `src/components/BackupWindow.tsx`
2. Set up window-specific layout and styling
3. Import and integrate `CloudBackupSettings` component
4. Add window close button/functionality
5. Handle window-specific state management
6. Ensure proper styling for standalone window (not modal)
7. Test all existing backup functionality in window mode
8. Handle window lifecycle events

#### Acceptance Criteria
- [x] BackupWindow component created (BackupWindow.tsx)
- [x] CloudBackupSettings renders correctly (integrated)
- [x] Window has proper close functionality (Tauri window controls)
- [x] Styling is appropriate for standalone window (bg-gray-900, p-6)
- [x] All backup features work in window mode (CloudBackupSettings preserved)
- [x] Window state persists correctly (hash-based routing in App.tsx)

---

## Phase 3: Limit Provider Selection ✅ COMPLETE

### Task 3.1: Filter Provider List in UI ✅
**Priority:** Medium  
**Estimated Time:** 45 minutes

#### Description
Update provider selection to show only fully supported providers.

#### Steps
1. Open `src/components/backup/ProviderAuth.tsx`
2. Create provider filter constant:
   ```typescript
   const SUPPORTED_PROVIDERS = ['ftp', 'ssh', 'google_drive'];
   ```
3. Filter provider list before rendering
4. Hide AWS S3 and Dropbox options
5. Ensure backend code remains intact
6. Update provider selection UI for clarity
7. Test provider selection with each supported provider

#### Acceptance Criteria
- [x] Only FTP, SSH, and Google Drive appear in UI (SUPPORTED_PROVIDERS constant)
- [x] AWS S3 and Dropbox are hidden (not in SUPPORTED_PROVIDERS array)
- [x] Backend code for all providers is preserved (no backend changes)
- [x] Provider selection is clear and intuitive (3-column grid layout)
- [x] Each provider configuration form works (FTP, SSH, GoogleDrive cases preserved)

---

## Phase 4: Add Album-Specific Backup

### Task 4.1: Extend Backend for Album Scope
**Priority:** Medium  
**Estimated Time:** 75 minutes

#### Description
Add album-based filtering to backup configuration and queue processing.

#### Steps
1. Open `src-tauri/src/backup_manager.rs`
2. Update `BackupConfig` struct:
   ```rust
   pub struct BackupScope {
       pub scope_type: String, // "all" | "album" | "folder"
       pub album_id: Option<String>,
       pub folder_path: Option<String>,
   }
   ```
3. Add album filtering logic to photo queue
4. Update `get_photos_for_backup` to filter by album
5. Create `set_backup_album_scope` command
6. Test album filtering with various albums
7. Ensure "All Photos" option still works (null album_id)

#### Acceptance Criteria
- [ ] BackupConfig includes album scope
- [ ] Photos are filtered by album membership
- [ ] Backup queue only includes album photos
- [ ] "All Photos" option works correctly
- [ ] Album filtering is efficient

---

### Task 4.2: Add Album Selection UI
**Priority:** Medium  
**Estimated Time:** 60 minutes

#### Description
Add album selection dropdown to backup interface.

#### Steps
1. Open `src/components/CloudBackupSettings.tsx`
2. Add album selection dropdown above backup settings
3. Fetch available albums using existing commands
4. Add "All Photos" as default option
5. Update backup scope when album selection changes
6. Show selected album in backup status
7. Style dropdown consistently with other UI elements
8. Test album selection and scope updates

#### Acceptance Criteria
- [ ] Album dropdown appears in backup interface
- [ ] Shows "All Photos" and all available albums
- [ ] Selection updates backup scope correctly
- [ ] Backup status shows selected album
- [ ] Dropdown is properly styled

---

### Task 4.3: Update Backup Status for Album Context
**Priority:** Low  
**Estimated Time:** 30 minutes

#### Description
Update backup status display to show album-specific information.

#### Steps
1. Open `src/components/backup/BackupStatus.tsx`
2. Add album name to status display
3. Update progress text to include album context
4. Show album photo count vs total photos
5. Handle "All Photos" vs specific album display
6. Test status updates when album changes

#### Acceptance Criteria
- [ ] Backup status shows selected album name
- [ ] Progress indicates album-specific photo count
- [ ] Clear distinction between "All Photos" and album backup
- [ ] Status updates correctly when album changes

---

## Phase 5: Testing and Validation

### Task 5.1: Test Command Alignment
**Priority:** High  
**Estimated Time:** 30 minutes

#### Description
Comprehensive testing of all backup commands.

#### Steps
1. Test configuration save/load
2. Test each provider connection
3. Test backup start/pause/resume
4. Verify no command errors
5. Test error handling

#### Acceptance Criteria
- [ ] All commands work without errors
- [ ] Configuration persists correctly
- [ ] Provider connections succeed
- [ ] Backup operations work correctly

---

### Task 5.2: Test Backup Window
**Priority:** High  
**Estimated Time:** 30 minutes

#### Description
Test backup window functionality and user experience.

#### Steps
1. Test window opening from toolbar
2. Test window sizing and resizing
3. Test single-instance behavior
4. Test window close and reopen
5. Test all backup features in window mode
6. Verify state persistence

#### Acceptance Criteria
- [ ] Window opens correctly from toolbar
- [ ] Window is properly sized and resizable
- [ ] Only one window can be open
- [ ] Window state persists correctly
- [ ] All features work in window mode

---

### Task 5.3: Test Provider Filtering
**Priority:** Medium  
**Estimated Time:** 20 minutes

#### Description
Verify provider filtering works correctly.

#### Steps
1. Open backup window
2. Verify only FTP, SSH, Google Drive appear
3. Test configuration for each provider
4. Verify hidden providers don't appear
5. Test provider switching

#### Acceptance Criteria
- [ ] Only supported providers visible
- [ ] Each provider configuration works
- [ ] Hidden providers don't appear
- [ ] Provider switching works smoothly

---

### Task 5.4: Test Album-Specific Backup
**Priority:** Medium  
**Estimated Time:** 45 minutes

#### Description
Test album selection and album-scoped backup functionality.

#### Steps
1. Create test albums with photos
2. Select different albums in backup UI
3. Verify backup queue filters correctly
4. Test "All Photos" option
5. Verify backup status shows correct album
6. Test backup progress for album-specific backup
7. Verify album photos are backed up correctly

#### Acceptance Criteria
- [ ] Album selection works correctly
- [ ] Backup queue filters by album
- [ ] "All Photos" option works
- [ ] Status shows correct album information
- [ ] Album-specific backup completes successfully

---

## Implementation Notes

### Command Mapping Reference
```typescript
// Frontend → Backend command mapping
update_backup_settings → set_backup_config
get_backup_settings → get_backup_config
save_backup_settings → save_backup_config
load_backup_settings → load_backup_config
```

### Provider Filter Logic
```typescript
const SUPPORTED_PROVIDERS = ['ftp', 'ssh', 'google_drive'];
const filteredProviders = allProviders.filter(p => 
  SUPPORTED_PROVIDERS.includes(p.type)
);
```

### Album Scope Structure
```rust
pub struct BackupScope {
    pub scope_type: String, // "all" | "album" | "folder"
    pub album_id: Option<String>,
    pub folder_path: Option<String>,
}
```

### Window Configuration
```rust
let backup_window = tauri::WindowBuilder::new(
    app,
    "backup",
    tauri::WindowUrl::App("backup.html".into())
)
.title("Cloud Backup")
.inner_size(800.0, 600.0)
.min_inner_size(600.0, 400.0)
.resizable(true)
.build()?;
```

## Dependencies

- Task 1.2 depends on Task 1.1
- Task 2.2 and 2.3 depend on Task 2.1
- Task 4.2 depends on Task 4.1
- All Phase 5 tasks depend on completion of Phases 1-4

## Risk Mitigation

- Keep all existing code intact
- Test incrementally after each task
- Have rollback plan for each major change
- Preserve all provider backend implementations
- Document all changes for future reference
