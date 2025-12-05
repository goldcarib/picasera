# Cloud Backup Feature - Not Ready for Release

## Issues Identified

### 1. Command Name Mismatch
**Problem**: Frontend calls `update_backup_settings` but backend has `set_backup_config`
- Frontend expects: `update_backup_settings`
- Backend provides: `set_backup_config`, `save_backup_config`, `load_backup_config`
- **Fix needed**: Either rename backend commands or update frontend calls

### 2. Missing Album-Specific Backup
**Problem**: No support for backing up specific albums
- Current implementation backs up all photos or filtered by folder
- No way to select an album and backup just those photos
- **Feature needed**: Add album-based backup scope

### 3. UI Integration Issues
- Settings window too small for additional tab
- Better as toolbar icon for on-demand backup
- Needs quick access, not buried in settings

## Recommendation: Hide Feature

The cloud backup feature has significant backend implementation but needs:
1. Frontend-backend command alignment
2. Album-specific backup support
3. Better UI integration
4. More testing

**Action**: Remove the backup tab from Settings until these issues are resolved.

## What Exists (Backend)

✅ **Complete**:
- Provider implementations (S3, SSH, FTP, Google Drive, Dropbox)
- Encryption (AES-256-GCM)
- Backup manager and queue
- Bandwidth throttling
- Incremental backup
- Restore functionality
- All backend commands

❌ **Missing/Broken**:
- Command name alignment with frontend
- Album-specific backup
- Proper UI integration
- Testing and validation

## Files to Revert

To hide the feature:
1. Remove `BackupTab` from Settings
2. Remove backup tab from tabs array
3. Remove backup tab rendering
4. Keep all backend code intact
5. Keep all component files intact

## Future Work

When ready to re-enable:
1. Fix command naming (align frontend/backend)
2. Add album backup support to backend
3. Create toolbar icon instead of settings tab
4. Add quick backup button
5. Test thoroughly with all providers
6. Document setup for each provider

## Backend Commands Available

```rust
// Configuration
get_backup_config()
set_backup_config(config)
save_backup_config()
load_backup_config()

// Provider management
connect_cloud_provider(type, credentials)
add_backup_provider(type, is_primary)
set_primary_backup_provider(type)
set_backup_provider_enabled(type, enabled)
get_backup_providers()

// Backup operations
start_backup()
pause_backup()
get_backup_status()
add_to_backup_queue(local, remote, size)
detect_backup_changes(photo_paths)

// Restore
restore_photos(remote_paths, local_dir)
list_available_backups(prefix)

// Settings
set_backup_scope(scope)
set_bandwidth_config(bandwidth)
set_schedule_config(schedule)
set_auto_backup_enabled(enabled)
set_compression_enabled(enabled)
```

## Frontend Components Available

```
src/components/CloudBackupSettings.tsx
src/components/backup/
  - BackupStatus.tsx
  - ProviderAuth.tsx
  - RestoreDialog.tsx
  - SSHAuthForm.tsx
  - FTPAuthForm.tsx
```

All code is preserved and ready for future work.
