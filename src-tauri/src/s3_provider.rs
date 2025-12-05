use async_trait::async_trait;
use rusoto_core::Region;
use rusoto_credential::StaticProvider;
use rusoto_s3::{
    DeleteObjectRequest, GetObjectRequest, ListObjectsV2Request, PutObjectRequest, S3Client, S3,
};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tokio::sync::RwLock;

use crate::backup_provider::{BackupProvider, BackupProviderType, CloudFile};

/// Credentials for AWS S3
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Credentials {
    /// AWS Access Key ID
    pub access_key_id: String,
    /// AWS Secret Access Key
    pub secret_access_key: String,
    /// AWS Region (e.g., "us-east-1")
    pub region: String,
    /// S3 Bucket name
    pub bucket: String,
    /// Optional session token for temporary credentials
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_token: Option<String>,
}

/// AWS S3 backup provider implementation
pub struct S3Provider {
    /// S3 client (wrapped in Arc<RwLock> for thread-safety)
    client: Arc<RwLock<Option<S3Client>>>,
    /// Bucket name
    bucket: Arc<RwLock<Option<String>>>,
    /// Authentication status
    authenticated: Arc<RwLock<bool>>,
}

impl S3Provider {
    /// Creates a new S3Provider instance
    pub fn new() -> Self {
        Self {
            client: Arc::new(RwLock::new(None)),
            bucket: Arc::new(RwLock::new(None)),
            authenticated: Arc::new(RwLock::new(false)),
        }
    }

    /// Parses credentials from JSON string
    fn parse_credentials(credentials_json: &str) -> Result<S3Credentials, String> {
        serde_json::from_str(credentials_json)
            .map_err(|e| format!("Failed to parse S3 credentials: {}", e))
    }

    /// Creates an S3 client from credentials
    fn create_client(credentials: &S3Credentials) -> Result<S3Client, String> {
        // Parse region
        let region = credentials
            .region
            .parse::<Region>()
            .map_err(|_| format!("Invalid region: {}", credentials.region))?;

        // Create credentials provider
        let credentials_provider = if let Some(token) = &credentials.session_token {
            StaticProvider::new(
                credentials.access_key_id.clone(),
                credentials.secret_access_key.clone(),
                Some(token.clone()),
                None,
            )
        } else {
            StaticProvider::new_minimal(
                credentials.access_key_id.clone(),
                credentials.secret_access_key.clone(),
            )
        };

        // Create S3 client
        Ok(S3Client::new_with(
            rusoto_core::HttpClient::new().map_err(|e| format!("Failed to create HTTP client: {}", e))?,
            credentials_provider,
            region,
        ))
    }

    /// Gets the current client, returning an error if not authenticated
    async fn get_client(&self) -> Result<S3Client, String> {
        let client_guard = self.client.read().await;
        client_guard
            .as_ref()
            .cloned()
            .ok_or_else(|| "Not authenticated. Please authenticate first.".to_string())
    }

    /// Gets the current bucket name, returning an error if not set
    async fn get_bucket(&self) -> Result<String, String> {
        let bucket_guard = self.bucket.read().await;
        bucket_guard
            .as_ref()
            .cloned()
            .ok_or_else(|| "Bucket not configured. Please authenticate first.".to_string())
    }
}

#[async_trait]
impl BackupProvider for S3Provider {
    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String> {
        // Parse credentials
        let credentials = Self::parse_credentials(credentials_json)?;

        // Validate required fields
        if credentials.access_key_id.is_empty() {
            return Err("Access Key ID is required".to_string());
        }
        if credentials.secret_access_key.is_empty() {
            return Err("Secret Access Key is required".to_string());
        }
        if credentials.region.is_empty() {
            return Err("Region is required".to_string());
        }
        if credentials.bucket.is_empty() {
            return Err("Bucket name is required".to_string());
        }

        // Create S3 client
        let client = Self::create_client(&credentials)?;

        // Store client and bucket
        {
            let mut client_guard = self.client.write().await;
            *client_guard = Some(client);
        }
        {
            let mut bucket_guard = self.bucket.write().await;
            *bucket_guard = Some(credentials.bucket.clone());
        }
        {
            let mut auth_guard = self.authenticated.write().await;
            *auth_guard = true;
        }

        Ok(())
    }

    async fn test_connection(&self) -> Result<(), String> {
        let client = self.get_client().await?;
        let bucket = self.get_bucket().await?;

        // Try to list objects with a limit of 1 to test connection
        let request = ListObjectsV2Request {
            bucket: bucket.clone(),
            max_keys: Some(1),
            ..Default::default()
        };

        client
            .list_objects_v2(request)
            .await
            .map_err(|e| format!("Connection test failed: {}", e))?;

        Ok(())
    }

    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String> {
        let client = self.get_client().await?;
        let bucket = self.get_bucket().await?;

        // Validate local path exists
        if !local_path.exists() {
            return Err(format!("Local file not found: {:?}", local_path));
        }

        // Read file contents
        let file_contents = std::fs::read(local_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Upload to S3
        let request = PutObjectRequest {
            bucket: bucket.clone(),
            key: remote_path.to_string(),
            body: Some(file_contents.into()),
            ..Default::default()
        };

        client
            .put_object(request)
            .await
            .map_err(|e| format!("Upload failed: {}", e))?;

        Ok(())
    }

    async fn download(&self, remote_path: &str, local_path: &Path) -> Result<(), String> {
        let client = self.get_client().await?;
        let bucket = self.get_bucket().await?;

        // Get object from S3
        let request = GetObjectRequest {
            bucket: bucket.clone(),
            key: remote_path.to_string(),
            ..Default::default()
        };

        let response = client
            .get_object(request)
            .await
            .map_err(|e| format!("Download failed: {}", e))?;

        // Create parent directory if it doesn't exist
        if let Some(parent) = local_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        // Read response body using Rusoto's ByteStream
        let body = response.body.ok_or_else(|| "No response body".to_string())?;
        let mut buffer = Vec::new();
        
        // Convert ByteStream to bytes
        let mut stream = body.into_async_read();
        stream.read_to_end(&mut buffer)
            .await
            .map_err(|e| format!("Failed to read response body: {}", e))?;

        // Write to local file
        std::fs::write(local_path, buffer)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }

    async fn list(&self, prefix: &str) -> Result<Vec<CloudFile>, String> {
        let client = self.get_client().await?;
        let bucket = self.get_bucket().await?;

        let mut files = Vec::new();
        let mut continuation_token: Option<String> = None;

        // List objects with pagination
        loop {
            let request = ListObjectsV2Request {
                bucket: bucket.clone(),
                prefix: if prefix.is_empty() {
                    None
                } else {
                    Some(prefix.to_string())
                },
                continuation_token: continuation_token.clone(),
                ..Default::default()
            };

            let response = client
                .list_objects_v2(request)
                .await
                .map_err(|e| format!("List failed: {}", e))?;

            // Process objects
            if let Some(contents) = response.contents {
                for object in contents {
                    if let Some(key) = object.key {
                        files.push(CloudFile {
                            path: key,
                            size: object.size.unwrap_or(0) as u64,
                            modified: object
                                .last_modified
                                .and_then(|dt| chrono::DateTime::parse_from_rfc3339(&dt).ok())
                                .map(|dt| dt.timestamp())
                                .unwrap_or(0),
                            metadata: None,
                        });
                    }
                }
            }

            // Check if there are more results
            if response.is_truncated.unwrap_or(false) {
                continuation_token = response.next_continuation_token;
            } else {
                break;
            }
        }

        Ok(files)
    }

    async fn delete(&self, remote_path: &str) -> Result<(), String> {
        let client = self.get_client().await?;
        let bucket = self.get_bucket().await?;

        // Delete object from S3
        let request = DeleteObjectRequest {
            bucket: bucket.clone(),
            key: remote_path.to_string(),
            ..Default::default()
        };

        client
            .delete_object(request)
            .await
            .map_err(|e| format!("Delete failed: {}", e))?;

        Ok(())
    }

    fn provider_type(&self) -> BackupProviderType {
        BackupProviderType::AwsS3
    }

    fn is_authenticated(&self) -> bool {
        // Use try_read to avoid blocking, return false if lock is held
        self.authenticated
            .try_read()
            .map(|guard| *guard)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_credentials_valid() {
        let json = r#"{
            "access_key_id": "AKIAIOSFODNN7EXAMPLE",
            "secret_access_key": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "region": "us-east-1",
            "bucket": "my-backup-bucket"
        }"#;

        let creds = S3Provider::parse_credentials(json).unwrap();
        assert_eq!(creds.access_key_id, "AKIAIOSFODNN7EXAMPLE");
        assert_eq!(creds.secret_access_key, "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY");
        assert_eq!(creds.region, "us-east-1");
        assert_eq!(creds.bucket, "my-backup-bucket");
        assert!(creds.session_token.is_none());
    }

    #[test]
    fn test_parse_credentials_with_session_token() {
        let json = r#"{
            "access_key_id": "AKIAIOSFODNN7EXAMPLE",
            "secret_access_key": "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "region": "us-west-2",
            "bucket": "my-backup-bucket",
            "session_token": "FwoGZXIvYXdzEBYaDH..."
        }"#;

        let creds = S3Provider::parse_credentials(json).unwrap();
        assert_eq!(creds.access_key_id, "AKIAIOSFODNN7EXAMPLE");
        assert!(creds.session_token.is_some());
        assert_eq!(creds.session_token.unwrap(), "FwoGZXIvYXdzEBYaDH...");
    }

    #[test]
    fn test_parse_credentials_invalid_json() {
        let json = "not valid json";
        let result = S3Provider::parse_credentials(json);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to parse"));
    }

    #[test]
    fn test_parse_credentials_missing_fields() {
        let json = r#"{
            "access_key_id": "AKIAIOSFODNN7EXAMPLE"
        }"#;
        let result = S3Provider::parse_credentials(json);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_new_provider() {
        let provider = S3Provider::new();
        assert_eq!(provider.provider_type(), BackupProviderType::AwsS3);
        assert!(!provider.is_authenticated());
    }

    #[tokio::test]
    async fn test_authenticate_empty_fields() {
        let mut provider = S3Provider::new();

        // Test empty access key
        let json = r#"{
            "access_key_id": "",
            "secret_access_key": "secret",
            "region": "us-east-1",
            "bucket": "bucket"
        }"#;
        let result = provider.authenticate(json).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Access Key ID is required"));

        // Test empty secret key
        let json = r#"{
            "access_key_id": "key",
            "secret_access_key": "",
            "region": "us-east-1",
            "bucket": "bucket"
        }"#;
        let result = provider.authenticate(json).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Secret Access Key is required"));

        // Test empty region
        let json = r#"{
            "access_key_id": "key",
            "secret_access_key": "secret",
            "region": "",
            "bucket": "bucket"
        }"#;
        let result = provider.authenticate(json).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Region is required"));

        // Test empty bucket
        let json = r#"{
            "access_key_id": "key",
            "secret_access_key": "secret",
            "region": "us-east-1",
            "bucket": ""
        }"#;
        let result = provider.authenticate(json).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Bucket name is required"));
    }

    #[tokio::test]
    async fn test_operations_without_authentication() {
        let provider = S3Provider::new();

        // Test upload without authentication
        let result = provider.upload(Path::new("test.txt"), "remote/test.txt").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test download without authentication
        let result = provider.download("remote/test.txt", Path::new("test.txt")).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test list without authentication
        let result = provider.list("").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test delete without authentication
        let result = provider.delete("remote/test.txt").await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));

        // Test connection without authentication
        let result = provider.test_connection().await;
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Not authenticated"));
    }
}
