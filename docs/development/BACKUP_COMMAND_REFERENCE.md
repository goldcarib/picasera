# Backup Command Reference

## Backend Commands (src-tauri/src/commands/backup_commands.rs)

This document lists all available backup-related Tauri commands and their signatures.

### Configuration Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `get_backup_config` | None | `BackupConfig` | Get current backup configuration |
| `set_backup_config` | `config: BackupConfig` | `()` | Update backup configuration |
| `save_backup_config` | None | `()` | Save configuration to disk |
| `load_backup_config` | None | `()` | Load configuration from disk |
| `set_backup_scope` | `scope: BackupScope` | `()` | Update backup scope |
| `set_bandwidth_config` | `bandwidth: BandwidthConfig` | `()` | Update bandwidth settings |
| `set_schedule_config` | `schedule: ScheduleConfig` | `()` | Update schedule settings |

### Provider Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `connect_cloud_provider` | `provider_type: BackupProviderType`<br>`credentials_json: String` | `()` | Connect to cloud provider |
| `add_backup_provider` | `provider_type: BackupProviderType`<br>`is_primary: bool` | `()` | Add provider to config |
| `set_primary_backup_provider` | `provider_type: BackupProviderType` | `()` | Set primary provider |
| `set_backup_provider_enabled` | `provider_type: BackupProviderType`<br>`enabled: bool` | `()` | Enable/disable provider |
| `get_backup_providers` | None | `Vec<ProviderConfig>` | Get configured providers |

### Backup Operation Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `start_backup` | None | `()` | Start backup processing |
| `pause_backup` | None | `()` | Pause backup processing |
| `get_backup_status` | None | `BackupStatus` | Get current status |
| `add_to_backup_queue` | `local_path: String`<br>`remote_path: String`<br>`size: u64` | `()` | Add photo to queue |
| `get_backup_queue_size` | None | `usize` | Get queue size |
| `clear_backup_queue` | None | `()` | Clear backup queue |
| `needs_backup` | `file_path: String` | `bool` | Check if file needs backup |
| `detect_backup_changes` | `photo_paths: Vec<String>` | `usize` | Detect new/modified photos |

### State Management Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `load_backup_state` | None | `()` | Load backup state from disk |
| `save_backup_state` | None | `()` | Save backup state to disk |

### Restore Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `restore_photos` | `remote_paths: Vec<String>`<br>`local_dir: String` | `Vec<String>` | Restore photos from cloud |
| `list_available_backups` | `prefix: String` | `Vec<CloudFile>` | List available backups |

### Automation Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `set_auto_backup_enabled` | `enabled: bool` | `()` | Enable/disable auto backup |
| `set_auto_backup_interval` | `interval_hours: u32` | `()` | Set auto backup interval |
| `trigger_auto_backup` | `photo_paths: Vec<String>` | `usize` | Trigger auto backup check |

### Advanced Settings Commands

| Command Name | Parameters | Returns | Description |
|--------------|------------|---------|-------------|
| `set_max_parallel_uploads` | `max_parallel: usize` | `()` | Set max parallel uploads (1-10) |
| `set_compression_enabled` | `enabled: bool` | `()` | Enable/disable compression |
| `set_compression_level` | `level: u32` | `()` | Set compression level (0-9) |

## Command Mismatches Found

### ❌ INCORRECT (Frontend calling non-existent commands)

1. **`update_backup_settings`** - Does NOT exist in backend
   - Called in: `CloudBackupSettings.tsx` line 79
   - Should use: `set_backup_config` instead

### ✅ CORRECT (Frontend calling existing commands)

1. **`get_backup_config`** - ✅ Exists
2. **`start_backup`** - ✅ Exists
3. **`pause_backup`** - ✅ Exists
4. **`get_backup_status`** - ✅ Exists
5. **`list_available_backups`** - ✅ Exists

## Frontend Command Usage Locations

### CloudBackupSettings.tsx
- Line 43: `get_backup_config` ✅
- Line 57: `start_backup` ✅
- Line 68: `pause_backup` ✅
- Line 79: `update_backup_settings` ❌ **NEEDS FIX**

### BackupStatus.tsx
- Line 45: `get_backup_status` ✅

### RestoreDialog.tsx
- Line 66: `list_available_backups` ✅

## Recommended Fixes

### Fix 1: CloudBackupSettings.tsx

Replace the `update_backup_settings` call with proper `set_backup_config`:

```typescript
// BEFORE (INCORRECT)
await invoke('update_backup_settings', {
  encrypt: enableEncryption,
  bandwidthLimitMbps: bandwidthLimit,
  maxFileSizeMb: maxFileSize,
});

// AFTER (CORRECT)
// First get current config
const currentConfig = await invoke<BackupConfig>('get_backup_config');

// Update the fields we want to change
const updatedConfig = {
  ...currentConfig,
  encrypt: enableEncryption,
  bandwidth_limit_mbps: bandwidthLimit,
  max_file_size_mb: maxFileSize,
};

// Save the updated config
await invoke('set_backup_config', { config: updatedConfig });
```

## Data Types Reference

### BackupConfig
```typescript
interface BackupConfig {
  provider_type: BackupProviderType;
  providers: ProviderConfig[];
  backup_scope: BackupScope;
  encryption: EncryptionConfig;
  bandwidth: BandwidthConfig;
  schedule: ScheduleConfig;
  max_parallel_uploads: number;
}
```

### BackupStatus
```typescript
interface BackupStatus {
  active: boolean;
  paused: boolean;
  photos_backed_up: number;
  total_photos: number;
  storage_used_bytes: number;
  current_upload: CurrentUpload | null;
  last_backup_time: number | null;
  errors: BackupError[];
}
```

### CloudFile
```typescript
interface CloudFile {
  path: string;
  size: number;
  modified: number;
}
```
