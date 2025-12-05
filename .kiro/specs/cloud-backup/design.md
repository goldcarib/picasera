# Design Document

## Overview

Google Drive backup integration provides automatic backup of photos and metadata to Google Drive using OAuth2 authentication. This MVP implementation focuses on a single, reliable provider with simple authentication flow. The system uses incremental backups, bandwidth throttling, and supports restore operations while maintaining the local-first philosophy.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  CloudBackup     │  │  BackupStatus                ││
│  │  Settings        │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  ProviderAuth    │  │  RestoreDialog               ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                  Rust Backend                            │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Backup Manager  │  │  Google Drive Client         ││
│  │  (orchestration) │  │  (OAuth2 + API)              ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  OAuth2 Handler  │  │  Backup Queue                ││
│  │  (token mgmt)    │  │  (async worker)              ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
┌─────────────────────────────────────────────────────────┐
│                  Google Drive API                        │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Files API (upload, download, list, delete)     │  │
│  │  OAuth2 (authentication & token refresh)        │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: Google Drive Client

```rust
pub struct GoogleDriveClient {
    oauth_client: OAuth2Client,
    access_token: Option<String>,
    refresh_token: Option<String>,
}

impl GoogleDriveClient {
    pub async fn authenticate(&mut self) -> Result<String, String>; // Returns auth URL
    pub async fn handle_oauth_callback(&mut self, code: String) -> Result<(), String>;
    pub async fn upload(&self, local_path: &Path, folder_id: &str) -> Result<String, String>;
    pub async fn download(&self, file_id: &str, local_path: &Path) -> Result<(), String>;
    pub async fn list_files(&self, folder_id: &str) -> Result<Vec<DriveFile>, String>;
    pub async fn delete(&self, file_id: &str) -> Result<(), String>;
    pub async fn refresh_token(&mut self) -> Result<(), String>;
}
```

### Backend: Backup Manager

```rust
pub struct BackupManager {
    drive_client: GoogleDriveClient,
    backup_queue: Arc<Mutex<VecDeque<BackupItem>>>,
    bandwidth_limiter: BandwidthLimiter,
    picasero_folder_id: Option<String>, // Google Drive folder for backups
}

#[tauri::command]
async fn start_google_drive_auth() -> Result<String, String> // Returns OAuth URL

#[tauri::command]
async fn complete_google_drive_auth(code: String) -> Result<(), String>

#[tauri::command]
async fn disconnect_google_drive() -> Result<(), String>

#[tauri::command]
async fn start_backup() -> Result<(), String>

#[tauri::command]
async fn pause_backup() -> Result<(), String>

#[tauri::command]
fn get_backup_status() -> Result<BackupStatus, String>

#[tauri::command]
async fn restore_photos(photo_ids: Vec<String>) -> Result<(), String>
```

### Backend: OAuth2 Token Management

Store tokens securely using OS keychain:
```rust
fn store_tokens(access_token: &str, refresh_token: &str) -> Result<(), String>
fn load_tokens() -> Result<(String, String), String>
fn clear_tokens() -> Result<(), String>
```

### Frontend: Cloud Backup Settings

- Provider selection and authentication
- Backup scope configuration
- Encryption settings
- Bandwidth throttling controls
- Backup schedule settings

### Frontend: Backup Status Display

- Progress bar for current upload
- Photos backed up vs total
- Storage used in cloud
- Last backup time
- Error notifications

## Data Models

### Backup Configuration

```json
{
    "provider": "google_drive",
    "connected": true,
    "backup_scope": {
        "folders": ["/path/to/photos"],
        "max_file_size_mb": 100,
        "compress": false,
        "exclude_types": []
    },
    "bandwidth": {
        "limit_mbps": 10,
        "pause_on_metered": true
    },
    "schedule": {
        "auto_backup": true,
        "interval_hours": 24
    }
}
```

### Backup Status

```typescript
interface BackupStatus {
    active: boolean;
    photosBackedUp: number;
    totalPhotos: number;
    storageUsedBytes: number;
    currentUpload: {
        filename: string;
        progress: number;
    } | null;
    lastBackupTime: number;
    errors: BackupError[];
}
```

## Correctness Properties

### Property 1: OAuth token security
*For any* OAuth token stored, it should be stored in OS keychain and never in plain text files.
**Validates: Requirements 5.2**

### Property 2: Incremental backup accuracy
*For any* new or modified photo, it should be added to the backup queue exactly once.
**Validates: Requirements 3.1, 3.2, 3.3**

### Property 3: Bandwidth limit compliance
*For any* upload operation with bandwidth limit L, the actual upload speed should not exceed L.
**Validates: Requirements 6.1, 6.2**

### Property 4: Restore completeness
*For any* set of photos restored from cloud, all associated metadata should also be restored.
**Validates: Requirements 7.4, 9.4**

## Error Handling

- Authentication failure: Show error, allow retry
- Upload failure: Retry with exponential backoff
- Network interruption: Pause and resume automatically
- Storage quota exceeded: Notify user, pause backup
- Decryption failure: Show error, skip file

## Testing Strategy

### Unit Tests
- Test OAuth2 token storage/retrieval
- Test Google Drive API calls (mocked)
- Test backup queue management
- Test bandwidth limiting

### Integration Tests
- Test full OAuth flow (manual)
- Test backup workflow with real Google Drive
- Test restore workflow
- Test incremental backup
- Test token refresh

## Implementation Details

### Google Drive SDK

Use official Rust Google Drive API client:
- Crate: `google-drive3` or `reqwest` with manual API calls
- OAuth2: `oauth2` crate for token management
- Keychain: `keyring` crate for secure token storage

### OAuth2 Flow

1. User clicks "Connect Google Drive"
2. App generates OAuth URL with required scopes
3. Open URL in system browser
4. User authorizes app
5. Google redirects to localhost callback with auth code
6. App exchanges code for access/refresh tokens
7. Store tokens in OS keychain
8. Use access token for API calls
9. Refresh token when expired

### Backup Queue Processing

Background worker:
1. Check queue for pending uploads
2. Encrypt file if needed
3. Upload to cloud provider
4. Mark as backed up
5. Emit progress event
6. Respect bandwidth limits

### Bandwidth Throttling

Use token bucket algorithm:
- Refill tokens at specified rate
- Consume tokens for each byte uploaded
- Pause upload when tokens exhausted

### Incremental Backup Detection

Track file modification times:
- Store last backup time per file
- Compare with current modification time
- Queue for backup if modified

## Performance Considerations

1. Parallel uploads (up to 3 concurrent)
2. Compress before upload (optional)
3. Resume interrupted uploads
4. Efficient change detection
5. Background processing

## Security Considerations

1. Store OAuth tokens in OS keychain (never in config files)
2. Use HTTPS for all API calls
3. Validate Google API responses
4. Implement token refresh before expiration
5. Clear tokens on disconnect
6. Use minimal OAuth scopes (drive.file only)

## Future Enhancements

1. Client-side encryption (AES-256) before upload
2. Additional providers (Dropbox, OneDrive)
3. Selective restore (by date/album)
4. Backup versioning
5. Deduplication
6. Delta sync
7. Multi-cloud redundancy
