use async_trait::async_trait;
use reqwest::{Client, header, multipart};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::backup_provider::{BackupProvider, BackupProviderType, CloudFile};

/// Google Drive API endpoints
const DRIVE_API_URL: &str = "https://www.googleapis.com/drive/v3";
const DRIVE_UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3";

/// Credentials for Google Drive
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleDriveCredentials {
    /// OAuth 2.0 access token
    pub access_token: String,
    /// Optional refresh token for long-term access
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
}

/// Google Drive API error response
#[derive(Debug, Deserialize)]
struct DriveError {
    error: DriveErrorDetails,
}

#[derive(Debug, Deserialize)]
struct DriveErrorDetails {
    code: u16,
    message: String,
}

/// Google Drive file metadata
#[derive(Debug, Serialize, Deserialize)]
struct DriveFile {
    id: String,
    name: String,
    #[serde(rename = "mimeType")]
    mime_type: String,
    #[serde(default)]
    size: Option<String>,
    #[serde(rename = "modifiedTime")]
    modified_time: Option<String>,
}

/// Google Drive file list response
#[derive(Debug, Deserialize)]
struct FileListResponse {
    files: Vec<DriveFile>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

/// Google Drive backup provider implementation
pub struct GoogleDriveProvider {
    /// HTTP client
    client: Client,
    /// Access token (wrapped in Arc<RwLock> for thread-safety)
    access_token: Arc<RwLock<Option<String>>>,
    /// Authentication status
    authenticated: Arc<RwLock<bool>>,
    /// Root folder ID for backups (optional, uses "root" if not set)
    root_folder_id: Arc<RwLock<Option<String>>>,
}

impl GoogleDriveProvider {
    /// Creates a new Google Drive provider
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            access_token: Arc::new(RwLock::new(None)),
            authenticated: Arc::new(RwLock::new(false)),
            root_folder_id: Arc::new(RwLock::new(None)),
        }
    }

    /// Helper to get authorization header
    async fn auth_header(&self) -> Result<header::HeaderValue, String> {
        let token = self.access_token.read().await;
        let token = token.as_ref().ok_or("Not authenticated")?;
        
        header::HeaderValue::from_str(&format!("Bearer {}", token))
            .map_err(|e| format!("Invalid token: {}", e))
    }

    /// Helper to parse Google Drive API errors
    fn parse_error(status: u16, body: &str) -> String {
        if let Ok(error) = serde_json::from_str::<DriveError>(body) {
            format!("Google Drive API error ({}): {}", status, error.error.message)
        } else {
            format!("Google Drive API error ({}): {}", status, body)
        }
    }

    /// Parses Google Drive timestamp to Unix timestamp
    fn parse_timestamp(timestamp: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(timestamp)
            .ok()
            .map(|dt| dt.timestamp())
            .unwrap_or(0)
    }

    /// Gets or creates the backup folder
    async fn get_backup_folder_id(&self) -> Result<String, String> {
        // Check if we already have a folder ID
        let folder_id = self.root_folder_id.read().await;
        if let Some(id) = folder_id.as_ref() {
            return Ok(id.clone());
        }
        drop(folder_id);

        // Search for existing "Picasero Backups" folder
        let query = "name='Picasero Backups' and mimeType='application/vnd.google-apps.folder' and trashed=false";
        let url = format!("{}/files?q={}&fields=files(id,name)", DRIVE_API_URL, urlencoding::encode(query));

        let response = self.client
            .get(&url)
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Failed to search for backup folder: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: FileListResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let folder_id = if let Some(folder) = list_response.files.first() {
            // Use existing folder
            folder.id.clone()
        } else {
            // Create new folder
            self.create_backup_folder().await?
        };

        // Cache the folder ID
        *self.root_folder_id.write().await = Some(folder_id.clone());

        Ok(folder_id)
    }

    /// Creates the backup folder
    async fn create_backup_folder(&self) -> Result<String, String> {
        let folder_metadata = serde_json::json!({
            "name": "Picasero Backups",
            "mimeType": "application/vnd.google-apps.folder"
        });

        let response = self.client
            .post(&format!("{}/files", DRIVE_API_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header(header::CONTENT_TYPE, "application/json")
            .json(&folder_metadata)
            .send()
            .await
            .map_err(|e| format!("Failed to create backup folder: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let folder: DriveFile = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        Ok(folder.id)
    }
}

#[async_trait]
impl BackupProvider for GoogleDriveProvider {
    fn provider_type(&self) -> BackupProviderType {
        BackupProviderType::GoogleDrive
    }

    fn is_authenticated(&self) -> bool {
        // Use try_read to avoid blocking
        self.authenticated.try_read()
            .map(|guard| *guard)
            .unwrap_or(false)
    }

    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String> {
        // Parse credentials
        let creds: GoogleDriveCredentials = serde_json::from_str(credentials_json)
            .map_err(|e| format!("Invalid credentials format: {}", e))?;

        // Test authentication by getting user info
        let response = self.client
            .get(&format!("{}/about?fields=user", DRIVE_API_URL))
            .header(header::AUTHORIZATION, format!("Bearer {}", creds.access_token))
            .send()
            .await
            .map_err(|e| format!("Authentication request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        // Store credentials
        *self.access_token.write().await = Some(creds.access_token);
        *self.authenticated.write().await = true;

        Ok(())
    }

    async fn test_connection(&self) -> Result<(), String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        // Test by getting user info
        let response = self.client
            .get(&format!("{}/about?fields=user", DRIVE_API_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Connection test failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        Ok(())
    }

    async fn list(&self, prefix: &str) -> Result<Vec<CloudFile>, String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        let folder_id = self.get_backup_folder_id().await?;
        let mut all_files = Vec::new();
        let mut page_token: Option<String> = None;

        loop {
            let (files, next_token) = self.list_files_in_folder(&folder_id, prefix, page_token.as_deref()).await?;
            all_files.extend(files);

            if next_token.is_none() {
                break;
            }
            page_token = next_token;
        }

        Ok(all_files)
    }

    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        let folder_id = self.get_backup_folder_id().await?;

        // Read file contents
        let contents = tokio::fs::read(local_path)
            .await
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Extract filename from remote_path
        let filename = Path::new(remote_path)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid remote path")?;

        // Create file metadata
        let metadata = serde_json::json!({
            "name": filename,
            "parents": [folder_id]
        });

        // Create multipart upload
        let metadata_part = multipart::Part::text(metadata.to_string())
            .mime_str("application/json")
            .map_err(|e| format!("Failed to create metadata part: {}", e))?;

        let file_part = multipart::Part::bytes(contents)
            .mime_str("application/octet-stream")
            .map_err(|e| format!("Failed to create file part: {}", e))?;

        let form = multipart::Form::new()
            .part("metadata", metadata_part)
            .part("file", file_part);

        // Upload file
        let response = self.client
            .post(&format!("{}/files?uploadType=multipart", DRIVE_UPLOAD_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("Upload request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        Ok(())
    }

    async fn download(&self, remote_path: &str, local_path: &Path) -> Result<(), String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        // Find file by name
        let folder_id = self.get_backup_folder_id().await?;
        let filename = Path::new(remote_path)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid remote path")?;

        let query = format!("name='{}' and '{}' in parents and trashed=false", filename, folder_id);
        let url = format!("{}/files?q={}&fields=files(id)", DRIVE_API_URL, urlencoding::encode(&query));

        let response = self.client
            .get(&url)
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Failed to find file: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: FileListResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let file_id = list_response.files.first()
            .ok_or("File not found")?
            .id.clone();

        // Download file
        let response = self.client
            .get(&format!("{}/files/{}?alt=media", DRIVE_API_URL, file_id))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Download request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        // Write to local file
        let bytes = response.bytes().await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        tokio::fs::write(local_path, bytes)
            .await
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }

    async fn delete(&self, remote_path: &str) -> Result<(), String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        // Find file by name
        let folder_id = self.get_backup_folder_id().await?;
        let filename = Path::new(remote_path)
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Invalid remote path")?;

        let query = format!("name='{}' and '{}' in parents and trashed=false", filename, folder_id);
        let url = format!("{}/files?q={}&fields=files(id)", DRIVE_API_URL, urlencoding::encode(&query));

        let response = self.client
            .get(&url)
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Failed to find file: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: FileListResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let file_id = list_response.files.first()
            .ok_or("File not found")?
            .id.clone();

        // Delete file
        let response = self.client
            .delete(&format!("{}/files/{}", DRIVE_API_URL, file_id))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("Delete request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        Ok(())
    }
}

impl GoogleDriveProvider {
    /// List files in a folder with optional prefix filter
    async fn list_files_in_folder(
        &self,
        folder_id: &str,
        prefix: &str,
        page_token: Option<&str>,
    ) -> Result<(Vec<CloudFile>, Option<String>), String> {
        let mut query = format!("'{}' in parents and trashed=false and mimeType!='application/vnd.google-apps.folder'", folder_id);
        
        if !prefix.is_empty() {
            query.push_str(&format!(" and name contains '{}'", prefix));
        }

        let mut url = format!(
            "{}/files?q={}&fields=files(id,name,size,modifiedTime),nextPageToken",
            DRIVE_API_URL,
            urlencoding::encode(&query)
        );

        if let Some(token) = page_token {
            url.push_str(&format!("&pageToken={}", token));
        }

        let response = self.client
            .get(&url)
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .send()
            .await
            .map_err(|e| format!("List files request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: FileListResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let files = list_response.files
            .into_iter()
            .map(|file| CloudFile {
                path: file.name.clone(),
                size: file.size.and_then(|s| s.parse().ok()).unwrap_or(0),
                modified: file.modified_time
                    .as_ref()
                    .map(|t| Self::parse_timestamp(t))
                    .unwrap_or(0),
                metadata: Some(file.name),
            })
            .collect();

        Ok((files, list_response.next_page_token))
    }
}
