use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Represents a file stored in cloud storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudFile {
    /// Remote path/key of the file
    pub path: String,
    /// File size in bytes
    pub size: u64,
    /// Last modified timestamp (Unix timestamp)
    pub modified: i64,
    /// Optional metadata
    pub metadata: Option<String>,
}

/// Type of backup provider
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BackupProviderType {
    /// AWS S3 cloud storage
    AwsS3,
    /// Google Drive cloud storage
    GoogleDrive,
    /// Dropbox cloud storage
    Dropbox,
    /// SSH/SFTP server
    Ssh,
    /// FTP/FTPS server
    Ftp,
}

impl BackupProviderType {
    /// Returns a human-readable name for the provider
    pub fn display_name(&self) -> &str {
        match self {
            BackupProviderType::AwsS3 => "AWS S3",
            BackupProviderType::GoogleDrive => "Google Drive",
            BackupProviderType::Dropbox => "Dropbox",
            BackupProviderType::Ssh => "SSH/SFTP",
            BackupProviderType::Ftp => "FTP/FTPS",
        }
    }
}

/// Trait defining the interface for backup providers
/// 
/// All backup providers (cloud, SSH, FTP) must implement this trait
/// to provide a consistent interface for backup operations.
#[async_trait]
pub trait BackupProvider: Send + Sync {
    /// Authenticates with the backup provider
    /// 
    /// # Arguments
    /// * `credentials_json` - JSON string containing provider-specific credentials
    /// 
    /// # Returns
    /// * `Ok(())` - Authentication successful
    /// * `Err(String)` - Error message if authentication fails
    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String>;

    /// Tests the connection to the backup provider
    /// 
    /// This should verify that the provider is reachable and credentials are valid
    /// without performing any actual operations.
    /// 
    /// # Returns
    /// * `Ok(())` - Connection test successful
    /// * `Err(String)` - Error message if connection test fails
    async fn test_connection(&self) -> Result<(), String>;

    /// Uploads a file to the backup provider
    /// 
    /// # Arguments
    /// * `local_path` - Path to the local file to upload
    /// * `remote_path` - Destination path in the backup storage
    /// 
    /// # Returns
    /// * `Ok(())` - Upload successful
    /// * `Err(String)` - Error message if upload fails
    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String>;

    /// Downloads a file from the backup provider
    /// 
    /// # Arguments
    /// * `remote_path` - Path to the file in backup storage
    /// * `local_path` - Destination path for the downloaded file
    /// 
    /// # Returns
    /// * `Ok(())` - Download successful
    /// * `Err(String)` - Error message if download fails
    async fn download(&self, remote_path: &str, local_path: &Path) -> Result<(), String>;

    /// Lists files in the backup storage
    /// 
    /// # Arguments
    /// * `prefix` - Optional prefix to filter files (e.g., folder path)
    /// 
    /// # Returns
    /// * `Ok(Vec<CloudFile>)` - List of files
    /// * `Err(String)` - Error message if listing fails
    async fn list(&self, prefix: &str) -> Result<Vec<CloudFile>, String>;

    /// Deletes a file from the backup storage
    /// 
    /// # Arguments
    /// * `remote_path` - Path to the file to delete
    /// 
    /// # Returns
    /// * `Ok(())` - Deletion successful
    /// * `Err(String)` - Error message if deletion fails
    async fn delete(&self, remote_path: &str) -> Result<(), String>;

    /// Returns the provider type
    fn provider_type(&self) -> BackupProviderType;

    /// Returns whether the provider is currently authenticated
    fn is_authenticated(&self) -> bool;
}

/// Factory for creating backup provider instances
pub struct BackupProviderFactory;

impl BackupProviderFactory {
    /// Creates a new backup provider instance
    /// 
    /// # Arguments
    /// * `provider_type` - The type of provider to create
    /// 
    /// # Returns
    /// * `Ok(Box<dyn BackupProvider>)` - Provider instance
    /// * `Err(String)` - Error message if provider creation fails
    pub fn create(provider_type: BackupProviderType) -> Result<Box<dyn BackupProvider>, String> {
        match provider_type {
            BackupProviderType::GoogleDrive => {
                use crate::google_drive_provider::GoogleDriveProvider;
                Ok(Box::new(GoogleDriveProvider::new()))
            }
            // Old providers - not supported in MVP
            BackupProviderType::AwsS3 => {
                Err("AWS S3 provider not supported in MVP".to_string())
            }
            BackupProviderType::Dropbox => {
                Err("Dropbox provider not supported in MVP".to_string())
            }
            BackupProviderType::Ssh => {
                Err("SSH provider not supported in MVP".to_string())
            }
            BackupProviderType::Ftp => {
                Err("FTP provider not supported in MVP".to_string())
            }
        }
    }

    /// Returns a list of all supported provider types
    pub fn supported_providers() -> Vec<BackupProviderType> {
        vec![
            BackupProviderType::AwsS3,
            BackupProviderType::GoogleDrive,
            BackupProviderType::Dropbox,
            BackupProviderType::Ssh,
            BackupProviderType::Ftp,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_type_display_name() {
        assert_eq!(BackupProviderType::AwsS3.display_name(), "AWS S3");
        assert_eq!(BackupProviderType::GoogleDrive.display_name(), "Google Drive");
        assert_eq!(BackupProviderType::Dropbox.display_name(), "Dropbox");
        assert_eq!(BackupProviderType::Ssh.display_name(), "SSH/SFTP");
        assert_eq!(BackupProviderType::Ftp.display_name(), "FTP/FTPS");
    }

    #[test]
    fn test_factory_supported_providers() {
        let providers = BackupProviderFactory::supported_providers();
        assert_eq!(providers.len(), 5);
        assert!(providers.contains(&BackupProviderType::AwsS3));
        assert!(providers.contains(&BackupProviderType::GoogleDrive));
        assert!(providers.contains(&BackupProviderType::Dropbox));
        assert!(providers.contains(&BackupProviderType::Ssh));
        assert!(providers.contains(&BackupProviderType::Ftp));
    }

    #[test]
    fn test_factory_create_unimplemented() {
        // Test unimplemented providers
        let result = BackupProviderFactory::create(BackupProviderType::GoogleDrive);
        assert!(result.is_err());
        if let Err(e) = result {
            assert!(e.contains("not yet implemented"));
        }
    }

    #[test]
    fn test_factory_create_s3() {
        // S3 provider should now be implemented
        let result = BackupProviderFactory::create(BackupProviderType::AwsS3);
        assert!(result.is_ok());
        
        let provider = result.unwrap();
        assert_eq!(provider.provider_type(), BackupProviderType::AwsS3);
        assert!(!provider.is_authenticated());
    }

    #[test]
    fn test_factory_create_ssh() {
        // SSH provider should now be implemented
        let result = BackupProviderFactory::create(BackupProviderType::Ssh);
        assert!(result.is_ok());
        
        let provider = result.unwrap();
        assert_eq!(provider.provider_type(), BackupProviderType::Ssh);
        assert!(!provider.is_authenticated());
    }

    #[test]
    fn test_factory_create_ftp() {
        // FTP provider should now be implemented
        let result = BackupProviderFactory::create(BackupProviderType::Ftp);
        assert!(result.is_ok());
        
        let provider = result.unwrap();
        assert_eq!(provider.provider_type(), BackupProviderType::Ftp);
        assert!(!provider.is_authenticated());
    }

    #[test]
    fn test_factory_create_dropbox() {
        // Dropbox provider should now be implemented
        let result = BackupProviderFactory::create(BackupProviderType::Dropbox);
        assert!(result.is_ok());
        
        let provider = result.unwrap();
        assert_eq!(provider.provider_type(), BackupProviderType::Dropbox);
        assert!(!provider.is_authenticated());
    }

    #[test]
    fn test_cloud_file_serialization() {
        let file = CloudFile {
            path: "photos/2024/image.jpg".to_string(),
            size: 1024000,
            modified: 1234567890,
            metadata: Some("test metadata".to_string()),
        };

        // Test serialization
        let json = serde_json::to_string(&file).unwrap();
        assert!(json.contains("photos/2024/image.jpg"));
        assert!(json.contains("1024000"));

        // Test deserialization
        let deserialized: CloudFile = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.path, file.path);
        assert_eq!(deserialized.size, file.size);
        assert_eq!(deserialized.modified, file.modified);
        assert_eq!(deserialized.metadata, file.metadata);
    }
}
