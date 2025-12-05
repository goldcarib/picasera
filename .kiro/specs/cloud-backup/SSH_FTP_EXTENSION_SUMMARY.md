# Cloud Backup Extension: SSH/FTP Support

## Overview

Extended the cloud-backup specification to include SSH/SFTP and FTP/FTPS as backup destinations, in addition to the existing cloud providers (AWS S3, Google Drive, Dropbox). This provides users with more flexibility in choosing their backup destination, including self-hosted solutions.

## New Backup Providers

### 1. SSH/SFTP
- **Protocol:** SSH File Transfer Protocol (SFTP)
- **Use Case:** Self-hosted servers, NAS devices, VPS
- **Authentication Methods:**
  - Password authentication
  - Private key authentication (with optional passphrase)
  - SSH agent authentication (no credential storage)

### 2. FTP/FTPS
- **Protocol:** File Transfer Protocol (with optional TLS)
- **Use Case:** Legacy servers, web hosting, NAS devices
- **Authentication Methods:**
  - Username/password
  - Anonymous FTP (no credentials)
- **Security:** FTPS (FTP over TLS) recommended

## Secure Credential Storage

### Cross-Platform Solution: `keyring` Crate

The `keyring` Rust crate provides unified access to OS-native secure storage:

| Platform | Storage Mechanism | Encryption |
|----------|------------------|------------|
| **Windows** | Windows Credential Manager | DPAPI (Data Protection API) |
| **macOS** | macOS Keychain | Keychain encryption |
| **Linux** | Secret Service API | GNOME Keyring / KWallet |

### Benefits
- ✅ Native OS integration
- ✅ Encrypted at rest by OS
- ✅ Survives app uninstall (user must manually delete)
- ✅ Cross-platform API
- ✅ No custom encryption needed
- ✅ Supports biometric authentication (Touch ID, Windows Hello)

## Implementation Details

### Rust Dependencies

Add to `Cargo.toml`:

```toml
[dependencies]
# Secure credential storage
keyring = "2.0"

# SSH/SFTP support
ssh2 = "0.9"
async-ssh2-tokio = "0.8"

# FTP/FTPS support
suppaftp = { version = "5.0", features = ["async-secure"] }

# Async runtime
tokio = { version = "1.0", features = ["full"] }
```

### Provider Enum

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BackupProvider {
    // Cloud providers
    S3 { region: String },
    GoogleDrive,
    Dropbox,
    
    // Self-hosted providers
    SSH { 
        hostname: String, 
        port: u16,
        auth_method: SSHAuthMethod,
    },
    SFTP { 
        hostname: String, 
        port: u16,
        auth_method: SSHAuthMethod,
    },
    FTP { 
        hostname: String, 
        port: u16, 
        use_tls: bool,
        passive_mode: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SSHAuthMethod {
    Password,
    PrivateKey { key_path: PathBuf, passphrase_required: bool },
    Agent,
}
```

### Credential Storage Pattern

```rust
// Service naming convention
fn service_name(provider: &BackupProvider) -> String {
    match provider {
        BackupProvider::S3 { .. } => "picasero-backup-s3",
        BackupProvider::GoogleDrive => "picasero-backup-gdrive",
        BackupProvider::Dropbox => "picasero-backup-dropbox",
        BackupProvider::SSH { hostname, .. } => format!("picasero-backup-ssh-{}", hostname),
        BackupProvider::SFTP { hostname, .. } => format!("picasero-backup-sftp-{}", hostname),
        BackupProvider::FTP { hostname, .. } => format!("picasero-backup-ftp-{}", hostname),
    }.to_string()
}

// Store credentials
use keyring::Entry;

pub fn store_credentials(
    provider: &BackupProvider,
    username: &str,
    password: &str
) -> Result<(), String> {
    let entry = Entry::new(&service_name(provider), username)
        .map_err(|e| format!("Failed to create entry: {}", e))?;
    
    entry.set_password(password)
        .map_err(|e| format!("Failed to store password: {}", e))?;
    
    Ok(())
}

// Retrieve credentials
pub fn get_credentials(
    provider: &BackupProvider,
    username: &str
) -> Result<String, String> {
    let entry = Entry::new(&service_name(provider), username)
        .map_err(|e| format!("Failed to create entry: {}", e))?;
    
    entry.get_password()
        .map_err(|e| format!("Failed to retrieve password: {}", e))
}
```

## Updated Task List

### New Tasks Added

1. **Task 1.1:** Implement secure credential storage using keyring crate
2. **Task 5.1:** Implement SSHProvider (SFTP)
3. **Task 5.2:** Write unit tests for SSHProvider
4. **Task 5.3:** Implement FTPProvider
5. **Task 5.4:** Write unit tests for FTPProvider
6. **Task 14.1:** Create SSHAuthForm component
7. **Task 14.2:** Create FTPAuthForm component

### Modified Tasks

- **Task 1:** Extended to include SSH/SFTP and FTP/FTPS SDKs
- **Task 2:** Renamed from CloudProvider to BackupProvider (more generic)
- **Task 13:** Extended provider selection to include SSH/FTP
- **Task 14:** Extended authentication flows for SSH/FTP

## UI Components

### SSH/SFTP Configuration Form

```typescript
interface SSHConfigFormProps {
  onSave: (config: SSHConfig) => void;
  onCancel: () => void;
}

interface SSHConfig {
  hostname: string;
  port: number;
  username: string;
  authMethod: 'password' | 'privateKey' | 'agent';
  password?: string;
  privateKeyPath?: string;
  privateKeyPassphrase?: string;
}

// Component includes:
// - Hostname input
// - Port input (default 22)
// - Username input
// - Auth method selector
// - Conditional fields based on auth method
// - Test connection button
// - Save/Cancel buttons
```

### FTP/FTPS Configuration Form

```typescript
interface FTPConfigFormProps {
  onSave: (config: FTPConfig) => void;
  onCancel: () => void;
}

interface FTPConfig {
  hostname: string;
  port: number;
  username: string;
  password: string;
  useTLS: boolean;
  passiveMode: boolean;
}

// Component includes:
// - Hostname input
// - Port input (default 21)
// - Username input
// - Password input
// - FTPS toggle (recommended)
// - Passive mode toggle
// - Test connection button
// - Save/Cancel buttons
```

## Security Considerations

### SSH/SFTP
1. **Private Keys:** Store key path in config, passphrase in keychain
2. **SSH Agent:** Preferred method (no credential storage)
3. **Host Key Verification:** Verify and store host keys
4. **Connection Encryption:** Built into SSH protocol

### FTP/FTPS
1. **Plain FTP:** Warn user about unencrypted transmission
2. **FTPS:** Strongly recommended, enabled by default
3. **Passive Mode:** Required for most firewalls
4. **Certificate Validation:** Verify server certificates

### General
1. **Test Before Save:** Always test connection before storing credentials
2. **Clear Error Messages:** Don't expose credentials in error messages
3. **Secure Deletion:** Properly delete credentials from keychain
4. **Audit Logging:** Log authentication attempts (no credentials)

## User Experience

### Provider Selection Flow

1. User opens Backup Settings
2. Selects provider type:
   - Cloud Providers (S3, Google Drive, Dropbox)
   - SSH/SFTP Server
   - FTP/FTPS Server
3. Fills in provider-specific configuration
4. Tests connection
5. Saves configuration (credentials stored in OS keychain)

### Connection Testing

Before saving credentials:
- Attempt to connect to server
- Verify authentication works
- Check write permissions
- Show success/error message
- Only save if test succeeds

### Error Handling

Common errors and user-friendly messages:
- **Connection refused:** "Cannot connect to server. Check hostname and port."
- **Authentication failed:** "Invalid username or password."
- **Permission denied:** "Cannot write to backup directory. Check permissions."
- **Host key changed:** "Server identity has changed. This may be a security risk."

## Testing Strategy

### Unit Tests
- Test credential storage/retrieval on each platform
- Test SSH authentication methods
- Test FTP connection with/without TLS
- Test error handling

### Integration Tests
- Test full backup workflow with SSH
- Test full backup workflow with FTP
- Test credential rotation
- Test connection recovery

### Manual Testing
- Test on Windows, macOS, Linux
- Test with real SSH servers
- Test with real FTP servers
- Test with NAS devices
- Test with various authentication methods

## Documentation

### User Documentation

Create user guide covering:
1. How to set up SSH/SFTP backup
2. How to generate SSH keys
3. How to set up FTP/FTPS backup
4. Security best practices
5. Troubleshooting common issues

### Developer Documentation

Document in code:
1. Credential storage architecture
2. Provider implementation guide
3. Adding new backup providers
4. Security considerations

## Migration Path

For existing users:
1. No changes required (cloud providers still work)
2. New providers appear in provider selection
3. Existing credentials remain secure
4. Can add multiple backup destinations

## Future Enhancements

1. **WebDAV Support:** Another common self-hosted option
2. **Rsync Support:** Efficient incremental backups
3. **SMB/CIFS Support:** Windows network shares
4. **Custom Protocols:** Plugin system for custom providers
5. **Multi-Destination Sync:** Backup to multiple locations simultaneously

## Summary

The extended cloud-backup specification now supports:

✅ **Cloud Providers:** AWS S3, Google Drive, Dropbox
✅ **SSH/SFTP:** Self-hosted servers with multiple auth methods
✅ **FTP/FTPS:** Legacy and web hosting compatibility
✅ **Secure Storage:** OS-native keychain on all platforms
✅ **Flexible Authentication:** Passwords, keys, OAuth, SSH agent
✅ **User-Friendly:** Connection testing, clear error messages
✅ **Cross-Platform:** Windows, macOS, Linux support

This provides users with maximum flexibility in choosing their backup destination while maintaining strong security through OS-native credential storage.
