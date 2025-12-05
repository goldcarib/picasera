use crate::backup_provider::{BackupProvider, BackupProviderType, CloudFile};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use ssh2::{Session, Sftp};
use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// SSH/SFTP authentication method
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SshAuthMethod {
    /// Password authentication
    Password { password: String },
    /// Private key authentication
    PrivateKey {
        /// Path to private key file
        key_path: String,
        /// Optional passphrase for encrypted keys
        passphrase: Option<String>,
    },
    /// SSH agent authentication
    Agent,
}

/// SSH/SFTP connection credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshCredentials {
    /// Hostname or IP address
    pub hostname: String,
    /// Port (default: 22)
    pub port: u16,
    /// Username
    pub username: String,
    /// Authentication method
    pub auth_method: SshAuthMethod,
}

/// SSH/SFTP backup provider implementation
pub struct SshProvider {
    /// Connection credentials
    credentials: Option<SshCredentials>,
    /// SSH session (wrapped in Arc<Mutex> for thread safety)
    session: Arc<Mutex<Option<Session>>>,
    /// Whether the provider is authenticated
    authenticated: bool,
}

impl SshProvider {
    /// Creates a new SSH provider instance
    pub fn new() -> Self {
        Self {
            credentials: None,
            session: Arc::new(Mutex::new(None)),
            authenticated: false,
        }
    }

    /// Establishes SSH connection and authenticates
    fn connect(&mut self) -> Result<(), String> {
        let creds = self
            .credentials
            .as_ref()
            .ok_or_else(|| "No credentials configured".to_string())?;

        // Connect to SSH server
        let tcp = TcpStream::connect(format!("{}:{}", creds.hostname, creds.port))
            .map_err(|e| format!("Failed to connect to {}:{}: {}", creds.hostname, creds.port, e))?;

        // Create SSH session
        let mut sess = Session::new()
            .map_err(|e| format!("Failed to create SSH session: {}", e))?;
        
        sess.set_tcp_stream(tcp);
        sess.handshake()
            .map_err(|e| format!("SSH handshake failed: {}", e))?;

        // Authenticate based on method
        match &creds.auth_method {
            SshAuthMethod::Password { password } => {
                sess.userauth_password(&creds.username, password)
                    .map_err(|e| format!("Password authentication failed: {}", e))?;
            }
            SshAuthMethod::PrivateKey { key_path, passphrase } => {
                let passphrase_ref = passphrase.as_deref();
                sess.userauth_pubkey_file(
                    &creds.username,
                    None, // No separate public key file
                    Path::new(key_path),
                    passphrase_ref,
                )
                .map_err(|e| format!("Private key authentication failed: {}", e))?;
            }
            SshAuthMethod::Agent => {
                sess.userauth_agent(&creds.username)
                    .map_err(|e| format!("SSH agent authentication failed: {}", e))?;
            }
        }

        // Verify authentication
        if !sess.authenticated() {
            return Err("Authentication failed".to_string());
        }

        // Store session
        let mut session_lock = self.session.lock()
            .map_err(|e| format!("Failed to lock session: {}", e))?;
        *session_lock = Some(sess);
        self.authenticated = true;

        Ok(())
    }

    /// Gets the SFTP channel from the session
    fn get_sftp(&self) -> Result<Sftp, String> {
        let session_lock = self.session.lock()
            .map_err(|e| format!("Failed to lock session: {}", e))?;
        
        let session = session_lock
            .as_ref()
            .ok_or_else(|| "No active SSH session".to_string())?;

        session.sftp()
            .map_err(|e| format!("Failed to create SFTP channel: {}", e))
    }

    /// Ensures the remote directory exists
    fn ensure_remote_dir(&self, sftp: &Sftp, remote_path: &str) -> Result<(), String> {
        // Extract directory path
        let dir_path = if let Some(pos) = remote_path.rfind('/') {
            &remote_path[..pos]
        } else {
            return Ok(()); // No directory component
        };

        // Try to create directory (mkdir -p equivalent)
        let parts: Vec<&str> = dir_path.split('/').filter(|s| !s.is_empty()).collect();
        let mut current_path = String::new();

        for part in parts {
            current_path.push('/');
            current_path.push_str(part);

            // Try to stat the directory
            match sftp.stat(Path::new(&current_path)) {
                Ok(_) => continue, // Directory exists
                Err(_) => {
                    // Directory doesn't exist, create it
                    sftp.mkdir(Path::new(&current_path), 0o755)
                        .map_err(|e| format!("Failed to create directory {}: {}", current_path, e))?;
                }
            }
        }

        Ok(())
    }
}

impl Default for SshProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl BackupProvider for SshProvider {
    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String> {
        // Parse credentials
        let creds: SshCredentials = serde_json::from_str(credentials_json)
            .map_err(|e| format!("Invalid credentials format: {}", e))?;

        // Validate credentials
        if creds.hostname.is_empty() {
            return Err("Hostname cannot be empty".to_string());
        }
        if creds.username.is_empty() {
            return Err("Username cannot be empty".to_string());
        }
        if creds.port == 0 {
            return Err("Invalid port number".to_string());
        }

        // Store credentials
        self.credentials = Some(creds);

        // Attempt connection
        self.connect()?;

        Ok(())
    }

    async fn test_connection(&self) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Try to get SFTP channel as a connection test
        let sftp = self.get_sftp()?;

        // Try to read root directory as a simple test
        sftp.readdir(Path::new("/"))
            .map_err(|e| format!("Connection test failed: {}", e))?;

        Ok(())
    }

    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get SFTP channel
        let sftp = self.get_sftp()?;

        // Ensure remote directory exists
        self.ensure_remote_dir(&sftp, remote_path)?;

        // Read local file
        let mut local_file = File::open(local_path)
            .map_err(|e| format!("Failed to open local file: {}", e))?;

        let mut buffer = Vec::new();
        local_file
            .read_to_end(&mut buffer)
            .map_err(|e| format!("Failed to read local file: {}", e))?;

        // Write to remote file
        let mut remote_file = sftp
            .create(Path::new(remote_path))
            .map_err(|e| format!("Failed to create remote file: {}", e))?;

        remote_file
            .write_all(&buffer)
            .map_err(|e| format!("Failed to write to remote file: {}", e))?;

        Ok(())
    }

    async fn download(&self, remote_path: &str, local_path: &Path) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get SFTP channel
        let sftp = self.get_sftp()?;

        // Read remote file
        let mut remote_file = sftp
            .open(Path::new(remote_path))
            .map_err(|e| format!("Failed to open remote file: {}", e))?;

        let mut buffer = Vec::new();
        remote_file
            .read_to_end(&mut buffer)
            .map_err(|e| format!("Failed to read remote file: {}", e))?;

        // Ensure local directory exists
        if let Some(parent) = local_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create local directory: {}", e))?;
        }

        // Write to local file
        let mut local_file = File::create(local_path)
            .map_err(|e| format!("Failed to create local file: {}", e))?;

        local_file
            .write_all(&buffer)
            .map_err(|e| format!("Failed to write to local file: {}", e))?;

        Ok(())
    }

    async fn list(&self, prefix: &str) -> Result<Vec<CloudFile>, String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get SFTP channel
        let sftp = self.get_sftp()?;

        // Normalize prefix (ensure it starts with /)
        let dir_path = if prefix.is_empty() {
            "/"
        } else if prefix.starts_with('/') {
            prefix
        } else {
            &format!("/{}", prefix)
        };

        // Read directory
        let entries = sftp
            .readdir(Path::new(dir_path))
            .map_err(|e| format!("Failed to list directory: {}", e))?;

        // Convert to CloudFile format
        let mut files = Vec::new();
        for (path, stat) in entries {
            // Skip directories
            if stat.is_dir() {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();
            files.push(CloudFile {
                path: path_str,
                size: stat.size.unwrap_or(0),
                modified: stat.mtime.unwrap_or(0) as i64,
                metadata: None,
            });
        }

        Ok(files)
    }

    async fn delete(&self, remote_path: &str) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get SFTP channel
        let sftp = self.get_sftp()?;

        // Delete file
        sftp.unlink(Path::new(remote_path))
            .map_err(|e| format!("Failed to delete remote file: {}", e))?;

        Ok(())
    }

    fn provider_type(&self) -> BackupProviderType {
        BackupProviderType::Ssh
    }

    fn is_authenticated(&self) -> bool {
        self.authenticated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ssh_credentials_serialization() {
        let creds = SshCredentials {
            hostname: "example.com".to_string(),
            port: 22,
            username: "testuser".to_string(),
            auth_method: SshAuthMethod::Password {
                password: "testpass".to_string(),
            },
        };

        let json = serde_json::to_string(&creds).unwrap();
        let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.hostname, creds.hostname);
        assert_eq!(deserialized.port, creds.port);
        assert_eq!(deserialized.username, creds.username);
    }

    #[test]
    fn test_ssh_provider_creation() {
        let provider = SshProvider::new();
        assert!(!provider.is_authenticated());
        assert_eq!(provider.provider_type(), BackupProviderType::Ssh);
    }

    #[tokio::test]
    async fn test_authenticate_invalid_credentials() {
        let mut provider = SshProvider::new();
        
        // Test empty hostname
        let result = provider.authenticate(r#"{"hostname":"","port":22,"username":"test","auth_method":{"type":"Password","password":"pass"}}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Hostname cannot be empty"));

        // Test empty username
        let result = provider.authenticate(r#"{"hostname":"example.com","port":22,"username":"","auth_method":{"type":"Password","password":"pass"}}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Username cannot be empty"));

        // Test invalid port
        let result = provider.authenticate(r#"{"hostname":"example.com","port":0,"username":"test","auth_method":{"type":"Password","password":"pass"}}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid port"));
    }

    #[tokio::test]
    async fn test_operations_without_authentication() {
        let provider = SshProvider::new();

        // Test connection without auth
        let result = provider.test_connection().await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test upload without auth
        let result = provider.upload(Path::new("/tmp/test.txt"), "/remote/test.txt").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test download without auth
        let result = provider.download("/remote/test.txt", Path::new("/tmp/test.txt")).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test list without auth
        let result = provider.list("/").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test delete without auth
        let result = provider.delete("/remote/test.txt").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));
    }
}
