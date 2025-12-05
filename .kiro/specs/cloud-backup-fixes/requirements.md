# Cloud Backup Feature Fixes - Requirements

## Introduction

The cloud backup feature has been extensively implemented but needs critical fixes to be production-ready. This spec addresses command mismatches, UI improvements, and feature enhancements while preserving all existing work.

## Glossary

- **Backup Window**: A dedicated Tauri window for managing cloud backups
- **Provider**: A cloud storage service (FTP, SSH/SFTP, Google Drive, etc.)
- **Album Scope**: Backing up photos from a specific album rather than all photos
- **Command Mismatch**: Frontend calling backend commands that don't exist

## Requirements

### Requirement 1: Fix Command Alignment

**User Story:** As a developer, I want frontend commands to match backend implementations, so that backup configuration works without errors.

#### Acceptance Criteria

1. WHEN the frontend calls backup commands THEN the system SHALL use correct backend command names
2. WHEN saving backup settings THEN the system SHALL not produce "command not found" errors
3. WHEN loading backup settings THEN the system SHALL retrieve configuration successfully
4. WHEN testing provider connections THEN the system SHALL use correct command names
5. WHEN all commands are aligned THEN the system SHALL have no command mismatch errors

### Requirement 2: Dedicated Backup Window

**User Story:** As a user, I want to access backup functionality in a dedicated window, so that I have adequate space to configure and monitor backups.

#### Acceptance Criteria

1. WHEN clicking the backup toolbar icon THEN the system SHALL open a dedicated backup window
2. WHEN the backup window opens THEN the system SHALL size it appropriately (minimum 800x600)
3. WHEN the backup window is open THEN the system SHALL prevent opening duplicate windows
4. WHEN closing the backup window THEN the system SHALL preserve backup state
5. WHEN reopening the backup window THEN the system SHALL restore previous configuration

### Requirement 3: Toolbar Access

**User Story:** As a user, I want quick access to backup functionality from the main toolbar, so that I can manage backups without navigating through settings.

#### Acceptance Criteria

1. WHEN viewing the main gallery THEN the system SHALL display a backup icon in the toolbar
2. WHEN hovering over the backup icon THEN the system SHALL show a "Cloud Backup" tooltip
3. WHEN clicking the backup icon THEN the system SHALL open the backup window
4. WHEN the backup icon is styled THEN the system SHALL match other toolbar icons
5. WHEN backups are active THEN the system SHALL indicate status on the icon (optional)

### Requirement 4: Limited Provider Selection

**User Story:** As a user, I want to see only fully supported backup providers, so that I'm not confused by incomplete implementations.

#### Acceptance Criteria

1. WHEN selecting a backup provider THEN the system SHALL show only FTP, SSH, and Google Drive
2. WHEN AWS S3 and Dropbox exist in backend THEN the system SHALL hide them from UI
3. WHEN viewing provider options THEN the system SHALL display clear provider names
4. WHEN selecting a provider THEN the system SHALL show appropriate configuration form
5. WHEN backend code exists for hidden providers THEN the system SHALL preserve it for future use

### Requirement 5: Album-Specific Backup

**User Story:** As a user, I want to backup specific albums, so that I can selectively protect important photo collections.

#### Acceptance Criteria

1. WHEN configuring backup scope THEN the system SHALL allow selecting "All Photos" or a specific album
2. WHEN an album is selected THEN the system SHALL filter backup queue to only include album photos
3. WHEN backup status is displayed THEN the system SHALL show which album is being backed up
4. WHEN switching albums THEN the system SHALL update the backup queue accordingly
5. WHEN backing up an album THEN the system SHALL track progress specific to that album

### Requirement 6: Backup Window Integration

**User Story:** As a user, I want the backup window to contain all backup functionality, so that I have a complete backup management interface.

#### Acceptance Criteria

1. WHEN the backup window opens THEN the system SHALL display provider selection
2. WHEN the backup window opens THEN the system SHALL display backup configuration
3. WHEN the backup window opens THEN the system SHALL display backup status and progress
4. WHEN the backup window opens THEN the system SHALL display album selection
5. WHEN the backup window is resized THEN the system SHALL maintain usable layout

## Technical Requirements

### TR1: Command Name Mapping

**Current Issue:** Frontend calls `update_backup_settings` but backend provides `set_backup_config`

**Solution:**
- Audit all backup commands in `useTauri.ts`
- Map to correct backend command names
- Update all backup-related hooks

### TR2: Window Management

**Implementation:**
- Add backup window configuration to `main.rs`
- Create window management commands (`open_backup_window`, `close_backup_window`)
- Implement single-instance window logic
- Handle window lifecycle properly

### TR3: Album Scope Backend

**Implementation:**
- Extend `BackupConfig` to include `album_id: Option<String>`
- Update `BackupManager` to filter photos by album
- Add album-based photo filtering in backup queue
- Emit album-specific progress events

### TR4: Provider UI Filtering

**Implementation:**
- Update `ProviderAuth.tsx` to filter provider list
- Show only: `ftp`, `ssh`, `google_drive`
- Hide: `s3`, `dropbox` (preserve backend code)
- Ensure provider selection is intuitive

## Success Criteria

1. ✅ No "command not found" errors when using backup features
2. ✅ Backup window opens from toolbar icon
3. ✅ Backup window is properly sized and functional
4. ✅ Only FTP, SSH, and Google Drive appear in provider selection
5. ✅ Can select specific albums for backup
6. ✅ Backup status shows album-specific information
7. ✅ All existing backup functionality continues to work
8. ✅ Settings persist correctly across app restarts

## Implementation Approach

### Phase 1: Fix Command Issues (Critical)
1. Audit frontend vs backend commands
2. Update `useTauri.ts` with correct names
3. Test configuration save/load

### Phase 2: Create Backup Window (High Priority)
1. Add window configuration to Tauri
2. Create window management commands
3. Add toolbar icon and handler
4. Integrate CloudBackupSettings component

### Phase 3: Limit Providers (Medium Priority)
1. Filter provider list in UI
2. Hide unsupported providers
3. Test each supported provider

### Phase 4: Add Album Support (Medium Priority)
1. Extend backend for album scope
2. Add album selection UI
3. Update backup queue filtering
4. Update status display

## Risk Mitigation

- **Preserve all existing code** - No deletion, only additions
- **Incremental testing** - Test each phase independently
- **Fallback plan** - Can revert to settings tab if needed
- **Provider isolation** - Hide in UI only, keep backend intact

## Future Enhancements

- Re-enable AWS S3 and Dropbox when fully tested
- Multi-album backup selection
- Scheduled backup configuration
- Backup verification and integrity checks
