use crate::backup_provider::{BackupProvider, BackupProviderType, CloudFile};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use suppaftp::{FtpStream, Mode};
use suppaftp::types::FileType;

/// FTP/FTPS connection mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FtpMode {
    /// Plain FTP (unencrypted)
    Plain,
    /// FTPS (FTP over TLS)
    Ftps,
}

/// FTP/FTPS connection credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtpCredentials {
    /// Hostname or IP address
    pub hostname: String,
    /// Port (default: 21 for FTP, 990 for FTPS)
    pub port: u16,
    /// Username
    pub username: String,
    /// Password
    pub password: String,
    /// Connection mode (Plain or FTPS)
    pub mode: FtpMode,
    /// Use passive mode (recommended for most firewalls)
    pub passive: bool,
}

/// FTP/FTPS backup provider implementation
pub struct FtpProvider {
    /// Connection credentials
    credentials: Option<FtpCredentials>,
    /// FTP connection (wrapped in Arc<Mutex> for thread safety)
    connection: Arc<Mutex<Option<FtpStream>>>,
    /// Whether the provider is authenticated
    authenticated: bool,
}

impl FtpProvider {
    /// Creates a new FTP provider instance
    pub fn new() -> Self {
        Self {
            credentials: None,
            connection: Arc::new(Mutex::new(None)),
            authenticated: false,
        }
    }

    /// Establishes FTP connection and authenticates
    fn connect(&mut self) -> Result<(), String> {
        let creds = self
            .credentials
            .as_ref()
            .ok_or_else(|| "No credentials configured".to_string())?;

        // Check if FTPS is requested
        if matches!(creds.mode, FtpMode::Ftps) {
            return Err(
                "FTPS (explicit TLS) is not yet fully supported. \n\n\
                Please try one of these alternatives:\n\
                1. Use plain FTP if your server supports it (uncheck 'Use TLS/SSL')\n\
                2. Use SFTP instead (SSH-based file transfer with built-in encryption)\n\
                3. Contact support for FTPS implementation status".to_string()
            );
        }

        // Create plain FTP connection
        let mut ftp_stream = FtpStream::connect(format!("{}:{}", creds.hostname, creds.port))
            .map_err(|e| format!("Failed to connect to {}:{}: {}", creds.hostname, creds.port, e))?;

        // Authenticate
        ftp_stream
            .login(&creds.username, &creds.password)
            .map_err(|e| format!("Authentication failed: {}", e))?;

        // Set transfer mode (passive or active)
        if creds.passive {
            ftp_stream.set_mode(Mode::Passive);
        } else {
            ftp_stream.set_mode(Mode::Active);
        }

        // Store connection
        let mut connection_lock = self.connection.lock()
            .map_err(|e| format!("Failed to lock connection: {}", e))?;
        *connection_lock = Some(ftp_stream);
        self.authenticated = true;

        Ok(())
    }

    /// Gets the FTP connection
    fn get_connection(&self) -> Result<std::sync::MutexGuard<Option<FtpStream>>, String> {
        self.connection.lock()
            .map_err(|e| format!("Failed to lock connection: {}", e))
    }

    /// Ensures the remote directory exists
    fn ensure_remote_dir(&self, ftp: &mut FtpStream, remote_path: &str) -> Result<(), String> {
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

            // Try to change to the directory
            match ftp.cwd(&current_path) {
                Ok(_) => continue, // Directory exists
                Err(_) => {
                    // Directory doesn't exist, create it
                    ftp.mkdir(&current_path)
                        .map_err(|e| format!("Failed to create directory {}: {}", current_path, e))?;
                }
            }
        }

        // Return to root
        ftp.cwd("/")
            .map_err(|e| format!("Failed to return to root directory: {}", e))?;

        Ok(())
    }

    /// Parses FTP list output to extract file information
    fn parse_file_info(&self, line: &str, base_path: &str) -> Option<CloudFile> {
        // FTP LIST format varies, but typically:
        // -rw-r--r--   1 user  group      1234 Jan 01 12:00 filename.txt
        // We'll do a simple parse focusing on size and filename
        
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 9 {
            return None;
        }

        // Check if it's a file (starts with -)
        if !parts[0].starts_with('-') {
            return None;
        }

        // Extract size (typically 5th column)
        let size = parts[4].parse::<u64>().ok()?;

        // Extract filename (last part)
        let filename = parts[8..].join(" ");

        // Construct full path
        let path = if base_path.is_empty() || base_path == "/" {
            format!("/{}", filename)
        } else {
            format!("{}/{}", base_path.trim_end_matches('/'), filename)
        };

        Some(CloudFile {
            path,
            size,
            modified: 0, // FTP doesn't provide reliable timestamps in LIST
            metadata: None,
        })
    }
}

impl Default for FtpProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl BackupProvider for FtpProvider {
    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String> {
        // Parse credentials
        let creds: FtpCredentials = serde_json::from_str(credentials_json)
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

        // Get connection
        let mut conn_lock = self.get_connection()?;
        let ftp = conn_lock
            .as_mut()
            .ok_or_else(|| "No active FTP connection".to_string())?;

        // Try to get current directory as a simple test
        ftp.pwd()
            .map_err(|e| format!("Connection test failed: {}", e))?;

        Ok(())
    }

    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get connection
        let mut conn_lock = self.get_connection()?;
        let ftp = conn_lock
            .as_mut()
            .ok_or_else(|| "No active FTP connection".to_string())?;

        // Ensure remote directory exists
        self.ensure_remote_dir(ftp, remote_path)?;

        // Read local file
        let mut local_file = File::open(local_path)
            .map_err(|e| format!("Failed to open local file: {}", e))?;

        let mut buffer = Vec::new();
        local_file
            .read_to_end(&mut buffer)
            .map_err(|e| format!("Failed to read local file: {}", e))?;

        // Set binary mode for file transfer
        ftp.transfer_type(FileType::Binary)
            .map_err(|e| format!("Failed to set binary mode: {}", e))?;

        // Upload file
        let mut cursor = std::io::Cursor::new(buffer);
        ftp.put_file(remote_path, &mut cursor)
            .map_err(|e| format!("Failed to upload file: {}", e))?;

        Ok(())
    }

    async fn download(&self, remote_path: &str, local_path: &Path) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get connection
        let mut conn_lock = self.get_connection()?;
        let ftp = conn_lock
            .as_mut()
            .ok_or_else(|| "No active FTP connection".to_string())?;

        // Set binary mode for file transfer
        ftp.transfer_type(FileType::Binary)
            .map_err(|e| format!("Failed to set binary mode: {}", e))?;

        // Download file
        let cursor = ftp
            .retr_as_buffer(remote_path)
            .map_err(|e| format!("Failed to download file: {}", e))?;

        // Ensure local directory exists
        if let Some(parent) = local_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create local directory: {}", e))?;
        }

        // Write to local file
        let mut local_file = File::create(local_path)
            .map_err(|e| format!("Failed to create local file: {}", e))?;

        // Get the bytes from the cursor
        let bytes = cursor.into_inner();
        local_file
            .write_all(&bytes)
            .map_err(|e| format!("Failed to write to local file: {}", e))?;

        Ok(())
    }

    async fn list(&self, prefix: &str) -> Result<Vec<CloudFile>, String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get connection
        let mut conn_lock = self.get_connection()?;
        let ftp = conn_lock
            .as_mut()
            .ok_or_else(|| "No active FTP connection".to_string())?;

        // Normalize prefix (ensure it starts with /)
        let dir_path = if prefix.is_empty() {
            "/"
        } else if prefix.starts_with('/') {
            prefix
        } else {
            &format!("/{}", prefix)
        };

        // List directory
        let list_output = ftp
            .list(Some(dir_path))
            .map_err(|e| format!("Failed to list directory: {}", e))?;

        // Parse list output
        let mut files = Vec::new();
        for line in list_output {
            if let Some(file) = self.parse_file_info(&line, dir_path) {
                files.push(file);
            }
        }

        Ok(files)
    }

    async fn delete(&self, remote_path: &str) -> Result<(), String> {
        if !self.authenticated {
            return Err("Not authenticated".to_string());
        }

        // Get connection
        let mut conn_lock = self.get_connection()?;
        let ftp = conn_lock
            .as_mut()
            .ok_or_else(|| "No active FTP connection".to_string())?;

        // Delete file
        ftp.rm(remote_path)
            .map_err(|e| format!("Failed to delete remote file: {}", e))?;

        Ok(())
    }

    fn provider_type(&self) -> BackupProviderType {
        BackupProviderType::Ftp
    }

    fn is_authenticated(&self) -> bool {
        self.authenticated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ftp_credentials_serialization() {
        let creds = FtpCredentials {
            hostname: "ftp.example.com".to_string(),
            port: 21,
            username: "testuser".to_string(),
            password: "testpass".to_string(),
            mode: FtpMode::Plain,
            passive: true,
        };

        let json = serde_json::to_string(&creds).unwrap();
        let deserialized: FtpCredentials = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.hostname, creds.hostname);
        assert_eq!(deserialized.port, creds.port);
        assert_eq!(deserialized.username, creds.username);
        assert_eq!(deserialized.password, creds.password);
        assert_eq!(deserialized.passive, creds.passive);
    }

    #[test]
    fn test_ftps_credentials_serialization() {
        let creds = FtpCredentials {
            hostname: "ftps.example.com".to_string(),
            port: 990,
            username: "testuser".to_string(),
            password: "testpass".to_string(),
            mode: FtpMode::Ftps,
            passive: true,
        };

        let json = serde_json::to_string(&creds).unwrap();
        let deserialized: FtpCredentials = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.hostname, creds.hostname);
        assert_eq!(deserialized.port, creds.port);
    }

    #[test]
    fn test_ftp_provider_creation() {
        let provider = FtpProvider::new();
        assert!(!provider.is_authenticated());
        assert_eq!(provider.provider_type(), BackupProviderType::Ftp);
    }

    #[tokio::test]
    async fn test_authenticate_invalid_credentials() {
        let mut provider = FtpProvider::new();
        
        // Test empty hostname
        let result = provider.authenticate(r#"{"hostname":"","port":21,"username":"test","password":"pass","mode":"Plain","passive":true}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Hostname cannot be empty"));

        // Test empty username
        let result = provider.authenticate(r#"{"hostname":"ftp.example.com","port":21,"username":"","password":"pass","mode":"Plain","passive":true}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Username cannot be empty"));

        // Test invalid port
        let result = provider.authenticate(r#"{"hostname":"ftp.example.com","port":0,"username":"test","password":"pass","mode":"Plain","passive":true}"#).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid port"));
    }

    #[tokio::test]
    async fn test_operations_without_authentication() {
        let provider = FtpProvider::new();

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

    #[test]
    fn test_parse_file_info() {
        let provider = FtpProvider::new();

        // Test typical FTP LIST output
        let line = "-rw-r--r--   1 user  group      1234 Jan 01 12:00 testfile.txt";
        let file = provider.parse_file_info(line, "/photos");
        assert!(file.is_some());
        
        let file = file.unwrap();
        assert_eq!(file.path, "/photos/testfile.txt");
        assert_eq!(file.size, 1234);

        // Test directory (should return None)
        let line = "drwxr-xr-x   2 user  group      4096 Jan 01 12:00 testdir";
        let file = provider.parse_file_info(line, "/photos");
        assert!(file.is_none());

        // Test with root path
        let line = "-rw-r--r--   1 user  group      5678 Jan 01 12:00 rootfile.txt";
        let file = provider.parse_file_info(line, "/");
        assert!(file.is_some());
        
        let file = file.unwrap();
        assert_eq!(file.path, "/rootfile.txt");
        assert_eq!(file.size, 5678);
    }
}
