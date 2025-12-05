# Secure Credential Storage Guide for Cloud Backup

## Overview

This document provides platform-specific recommendations for securely storing backup credentials (cloud providers, SSH, FTP, SFTP) in Picasero. The goal is to use OS-native secure storage mechanisms while maintaining cross-platform compatibility.

## Platform-Specific Solutions

### Windows

**Recommended: Windows Credential Manager (Data Protection API)**

```rust
// Use the `windows` crate
use windows::Win32::Security::Credentials::*;

// Store credentials
fn store_credentials_windows(service: &str, username: &str, password: &str) -> Result<(), String> {
    let target_name = format!("Picasero:{}", service);
    
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target_name.encode_utf16().collect(),
        CredentialBlobSize: password.len() as u32,
        CredentialBlob: password.as_ptr() as *mut u8,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: username.encode_utf16().collect(),
        // ... other fields
    };
    
    unsafe {
        CredWriteW(&credential, 0)
            .map_err(|e| format!("Failed to store credentials: {}", e))?;
    }
    
    Ok(())
}

// Retrieve credentials
fn get_credentials_windows(service: &str) -> Result<(String, String), String> {
    let target_name = format!("Picasero:{}", service);
    
    unsafe {
        let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
        CredReadW(&target_name, CRED_TYPE_GENERIC, 0, &mut credential)
            .map_err(|e| format!("Failed to read credentials: {}", e))?;
        
        // Extract username and password
        let username = String::from_utf16_lossy((*credential).UserName);
        let password = String::from_utf8_lossy(
            std::slice::from_raw_parts(
                (*credential).CredentialBlob,
                (*credential).CredentialBlobSize as usize
            )
        ).to_string();
        
        CredFree(credential as *const _);
        
        Ok((username, password))
    }
}
```

**Rust Crate:** `windows` or `keyring`

**Benefits:**
- Native Windows integration
- Encrypted by Windows
- Survives app uninstall (user must manually delete)
- Supports Windows Hello integration

### macOS

**Recommended: macOS Keychain**

```rust
// Use the `security-framework` crate
use security_framework::passwords::*;

// Store credentials
fn store_credentials_macos(service: &str, account: &str, password: &str) -> Result<(), String> {
    set_generic_password(service, account, password.as_bytes())
        .map_err(|e| format!("Failed to store credentials: {}", e))?;
    
    Ok(())
}

// Retrieve credentials
fn get_credentials_macos(service: &str, account: &str) -> Result<String, String> {
    let password_bytes = get_generic_password(service, account)
        .map_err(|e| format!("Failed to retrieve credentials: {}", e))?;
    
    String::from_utf8(password_bytes)
        .map_err(|e| format!("Invalid UTF-8 in password: {}", e))
}

// Delete credentials
fn delete_credentials_macos(service: &str, account: &str) -> Result<(), String> {
    delete_generic_password(service, account)
        .map_err(|e| format!("Failed to delete credentials: {}", e))?;
    
    Ok(())
}
```

**Rust Crate:** `security-framework` or `keyring`

**Benefits:**
- Native macOS integration
- Encrypted by macOS
- Can sync via iCloud Keychain (optional)
- Supports Touch ID/Face ID authorization

### Linux

**Recommended: Secret Service API (GNOME Keyring / KWallet)**

```rust
// Use the `secret-service` crate
use secret_service::{SecretService, EncryptionType, Collection};

// Store credentials
async fn store_credentials_linux(
    service: &str,
    username: &str,
    password: &str
) -> Result<(), String> {
    let ss = SecretService::connect(EncryptionType::Dh)
        .await
        .map_err(|e| format!("Failed to connect to Secret Service: {}", e))?;
    
    let collection = ss.get_default_collection()
        .await
        .map_err(|e| format!("Failed to get default collection: {}", e))?;
    
    let mut properties = std::collections::HashMap::new();
    properties.insert("service", service);
    properties.insert("username", username);
    
    collection.create_item(
        &format!("Picasero - {}", service),
        properties,
        password.as_bytes(),
        true, // replace existing
        "text/plain"
    )
    .await
    .map_err(|e| format!("Failed to create item: {}", e))?;
    
    Ok(())
}

// Retrieve credentials
async fn get_credentials_linux(service: &str, username: &str) -> Result<String, String> {
    let ss = SecretService::connect(EncryptionType::Dh)
        .await
        .map_err(|e| format!("Failed to connect to Secret Service: {}", e))?;
    
    let collection = ss.get_default_collection()
        .await
        .map_err(|e| format!("Failed to get default collection: {}", e))?;
    
    let mut search_properties = std::collections::HashMap::new();
    search_properties.insert("service", service);
    search_properties.insert("username", username);
    
    let items = collection.search_items(search_properties)
        .await
        .map_err(|e| format!("Failed to search items: {}", e))?;
    
    if let Some(item) = items.first() {
        let secret = item.get_secret()
            .await
            .map_err(|e| format!("Failed to get secret: {}", e))?;
        
        String::from_utf8(secret)
            .map_err(|e| format!("Invalid UTF-8 in password: {}", e))
    } else {
        Err("Credentials not found".to_string())
    }
}
```

**Rust Crate:** `secret-service` or `keyring`

**Fallback:** If Secret Service is unavailable, use encrypted file storage with user-derived key

**Benefits:**
- Works with GNOME Keyring and KWallet
- Encrypted by desktop environment
- Standard Linux credential storage

## Cross-Platform Abstraction

**Recommended Crate: `keyring`**

The `keyring` crate provides a unified API across all platforms:

```rust
use keyring::{Entry, Error};

pub struct CredentialStore;

impl CredentialStore {
    // Store credentials
    pub fn store(service: &str, username: &str, password: &str) -> Result<(), String> {
        let entry = Entry::new(service, username)
            .map_err(|e| format!("Failed to create entry: {}", e))?;
        
        entry.set_password(password)
            .map_err(|e| format!("Failed to store password: {}", e))?;
        
        Ok(())
    }
    
    // Retrieve credentials
    pub fn get(service: &str, username: &str) -> Result<String, String> {
        let entry = Entry::new(service, username)
            .map_err(|e| format!("Failed to create entry: {}", e))?;
        
        entry.get_password()
            .map_err(|e| format!("Failed to retrieve password: {}", e))
    }
    
    // Delete credentials
    pub fn delete(service: &str, username: &str) -> Result<(), String> {
        let entry = Entry::new(service, username)
            .map_err(|e| format!("Failed to create entry: {}", e))?;
        
        entry.delete_password()
            .map_err(|e| format!("Failed to delete password: {}", e))?;
        
        Ok(())
    }
}
```

**Add to Cargo.toml:**
```toml
[dependencies]
keyring = "2.0"
```

## Credential Types and Storage Strategy

### 1. Cloud Provider OAuth Tokens (Google Drive, Dropbox)

**Storage:**
- Service: `picasero-backup-{provider}`
- Username: User's email or account ID
- Password: Encrypted OAuth refresh token

**Additional Security:**
- Store access token in memory only
- Refresh token encrypted in keychain
- Token expiration handling

### 2. AWS S3 Credentials

**Storage:**
- Service: `picasero-backup-s3`
- Username: AWS Access Key ID
- Password: AWS Secret Access Key

**Additional:**
- Store region in app config (not sensitive)
- Support IAM role credentials (no storage needed)

### 3. SSH/SFTP Credentials

**Storage:**
- Service: `picasero-backup-ssh-{hostname}`
- Username: SSH username
- Password: SSH password OR private key passphrase

**Additional:**
- Store private key path in app config
- Support SSH agent integration (no password storage)
- Support public key authentication

### 4. FTP/FTPS Credentials

**Storage:**
- Service: `picasero-backup-ftp-{hostname}`
- Username: FTP username
- Password: FTP password

**Additional:**
- Store hostname and port in app config
- Support anonymous FTP (no credentials)

## Implementation Example

```rust
// src-tauri/src/credentials.rs

use keyring::Entry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BackupProvider {
    S3 { region: String },
    GoogleDrive,
    Dropbox,
    SSH { hostname: String, port: u16 },
    SFTP { hostname: String, port: u16 },
    FTP { hostname: String, port: u16, use_tls: bool },
}

#[derive(Debug, Clone)]
pub struct BackupCredentials {
    pub provider: BackupProvider,
    pub username: String,
    pub password: String,
}

impl BackupCredentials {
    fn service_name(&self) -> String {
        match &self.provider {
            BackupProvider::S3 { .. } => "picasero-backup-s3".to_string(),
            BackupProvider::GoogleDrive => "picasero-backup-gdrive".to_string(),
            BackupProvider::Dropbox => "picasero-backup-dropbox".to_string(),
            BackupProvider::SSH { hostname, .. } => format!("picasero-backup-ssh-{}", hostname),
            BackupProvider::SFTP { hostname, .. } => format!("picasero-backup-sftp-{}", hostname),
            BackupProvider::FTP { hostname, .. } => format!("picasero-backup-ftp-{}", hostname),
        }
    }
    
    pub fn store(&self) -> Result<(), String> {
        let entry = Entry::new(&self.service_name(), &self.username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        entry.set_password(&self.password)
            .map_err(|e| format!("Failed to store credentials: {}", e))?;
        
        Ok(())
    }
    
    pub fn retrieve(provider: &BackupProvider, username: &str) -> Result<String, String> {
        let service_name = match provider {
            BackupProvider::S3 { .. } => "picasero-backup-s3".to_string(),
            BackupProvider::GoogleDrive => "picasero-backup-gdrive".to_string(),
            BackupProvider::Dropbox => "picasero-backup-dropbox".to_string(),
            BackupProvider::SSH { hostname, .. } => format!("picasero-backup-ssh-{}", hostname),
            BackupProvider::SFTP { hostname, .. } => format!("picasero-backup-sftp-{}", hostname),
            BackupProvider::FTP { hostname, .. } => format!("picasero-backup-ftp-{}", hostname),
        };
        
        let entry = Entry::new(&service_name, username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        entry.get_password()
            .map_err(|e| format!("Failed to retrieve credentials: {}", e))
    }
    
    pub fn delete(provider: &BackupProvider, username: &str) -> Result<(), String> {
        let service_name = match provider {
            BackupProvider::S3 { .. } => "picasero-backup-s3".to_string(),
            BackupProvider::GoogleDrive => "picasero-backup-gdrive".to_string(),
            BackupProvider::Dropbox => "picasero-backup-dropbox".to_string(),
            BackupProvider::SSH { hostname, .. } => format!("picasero-backup-ssh-{}", hostname),
            BackupProvider::SFTP { hostname, .. } => format!("picasero-backup-sftp-{}", hostname),
            BackupProvider::FTP { hostname, .. } => format!("picasero-backup-ftp-{}", hostname),
        };
        
        let entry = Entry::new(&service_name, username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        entry.delete_password()
            .map_err(|e| format!("Failed to delete credentials: {}", e))?;
        
        Ok(())
    }
}

#[tauri::command]
pub fn store_backup_credentials(
    provider: BackupProvider,
    username: String,
    password: String
) -> Result<(), String> {
    let credentials = BackupCredentials {
        provider,
        username,
        password,
    };
    
    credentials.store()
}

#[tauri::command]
pub fn get_backup_credentials(
    provider: BackupProvider,
    username: String
) -> Result<String, String> {
    BackupCredentials::retrieve(&provider, &username)
}

#[tauri::command]
pub fn delete_backup_credentials(
    provider: BackupProvider,
    username: String
) -> Result<(), String> {
    BackupCredentials::delete(&provider, &username)
}
```

## Security Best Practices

### 1. Never Store Credentials in Plain Text
- ❌ Don't store in JSON config files
- ❌ Don't store in SQLite database
- ✅ Always use OS keychain/credential manager

### 2. Minimize Credential Lifetime
- Store refresh tokens, not access tokens
- Regenerate access tokens as needed
- Clear credentials from memory after use

### 3. Validate Before Storage
- Verify credentials work before storing
- Test connection to backup destination
- Provide clear error messages

### 4. Handle Errors Gracefully
- Don't expose credential details in errors
- Provide user-friendly error messages
- Log errors securely (no credentials in logs)

### 5. Support Credential Rotation
- Allow users to update credentials
- Handle expired credentials gracefully
- Prompt for re-authentication when needed

## SSH Key Management

For SSH/SFTP, support multiple authentication methods:

### 1. Password Authentication
```rust
// Store password in keychain
store_backup_credentials(
    BackupProvider::SSH { hostname: "example.com", port: 22 },
    "username",
    "password"
)
```

### 2. Private Key with Passphrase
```rust
// Store passphrase in keychain, key path in config
pub struct SSHKeyConfig {
    pub key_path: PathBuf,
    pub passphrase_stored: bool,
}

// If passphrase is needed, store it
if key_requires_passphrase {
    store_backup_credentials(
        BackupProvider::SSH { hostname: "example.com", port: 22 },
        "username",
        "key_passphrase"
    )
}
```

### 3. SSH Agent (No Storage)
```rust
// Use SSH agent for authentication
// No credentials stored - agent handles it
pub fn use_ssh_agent() -> bool {
    std::env::var("SSH_AUTH_SOCK").is_ok()
}
```

## Testing Credential Storage

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_store_and_retrieve_credentials() {
        let provider = BackupProvider::S3 { region: "us-east-1".to_string() };
        let username = "test_user";
        let password = "test_password";
        
        // Store
        let credentials = BackupCredentials {
            provider: provider.clone(),
            username: username.to_string(),
            password: password.to_string(),
        };
        credentials.store().unwrap();
        
        // Retrieve
        let retrieved = BackupCredentials::retrieve(&provider, username).unwrap();
        assert_eq!(retrieved, password);
        
        // Delete
        BackupCredentials::delete(&provider, username).unwrap();
    }
}
```

## Fallback Strategy

If OS keychain is unavailable (rare), use encrypted file storage:

```rust
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use argon2::{Argon2, PasswordHasher};

// Derive encryption key from user's master password
fn derive_key_from_password(password: &str, salt: &[u8]) -> Vec<u8> {
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_bytes(), salt).unwrap();
    password_hash.hash.unwrap().as_bytes().to_vec()
}

// Encrypt and store in file
fn store_encrypted_credentials(
    credentials: &BackupCredentials,
    master_password: &str
) -> Result<(), String> {
    // Implementation using AES-256-GCM
    // Store in app data directory with restrictive permissions
    todo!()
}
```

## Recommended Crates

Add to `Cargo.toml`:

```toml
[dependencies]
# Cross-platform keychain access
keyring = "2.0"

# Encryption (for fallback)
ring = "0.17"
argon2 = "0.5"

# SSH/SFTP support
ssh2 = "0.9"
async-ssh2-tokio = "0.8"

# FTP support
suppaftp = "5.0"

# Async runtime
tokio = { version = "1.0", features = ["full"] }
```

## Summary

**Best Approach:**
1. Use `keyring` crate for cross-platform credential storage
2. Store sensitive data (passwords, tokens) in OS keychain
3. Store non-sensitive config (hostnames, ports) in app config
4. Support multiple authentication methods (password, keys, OAuth)
5. Implement fallback to encrypted file storage if keychain unavailable
6. Never log or expose credentials in error messages
7. Clear credentials from memory after use

This approach provides:
- ✅ Native OS integration
- ✅ Strong encryption
- ✅ Cross-platform compatibility
- ✅ User-friendly experience
- ✅ Security best practices
