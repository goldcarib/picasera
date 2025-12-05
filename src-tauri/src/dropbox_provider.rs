use async_trait::async_trait;
use reqwest::{Client, header};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::backup_provider::{BackupProvider, BackupProviderType, CloudFile};

/// Dropbox API endpoints
const DROPBOX_API_URL: &str = "https://api.dropboxapi.com/2";
const DROPBOX_CONTENT_URL: &str = "https://content.dropboxapi.com/2";

/// Credentials for Dropbox
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropboxCredentials {
    /// OAuth 2.0 access token
    pub access_token: String,
}

/// Dropbox API error response
#[derive(Debug, Deserialize)]
struct DropboxError {
    error_summary: String,
}

/// Dropbox file metadata
#[derive(Debug, Deserialize)]
struct DropboxMetadata {
    #[serde(rename = ".tag")]
    tag: String,
    name: String,
    path_display: Option<String>,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    server_modified: Option<String>,
}

/// Dropbox list folder response
#[derive(Debug, Deserialize)]
struct ListFolderResponse {
    entries: Vec<DropboxMetadata>,
    has_more: bool,
    cursor: String,
}

/// Dropbox backup provider implementation
pub struct DropboxProvider {
    /// HTTP client
    client: Client,
    /// Access token (wrapped in Arc<RwLock> for thread-safety)
    access_token: Arc<RwLock<Option<String>>>,
    /// Authentication status
    authenticated: Arc<RwLock<bool>>,
}

impl DropboxProvider {
    /// Creates a new Dropbox provider
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            access_token: Arc::new(RwLock::new(None)),
            authenticated: Arc::new(RwLock::new(false)),
        }
    }

    /// Helper to get authorization header
    async fn auth_header(&self) -> Result<header::HeaderValue, String> {
        let token = self.access_token.read().await;
        let token = token.as_ref().ok_or("Not authenticated")?;
        
        header::HeaderValue::from_str(&format!("Bearer {}", token))
            .map_err(|e| format!("Invalid token: {}", e))
    }

    /// Helper to parse Dropbox API errors
    fn parse_error(status: u16, body: &str) -> String {
        if let Ok(error) = serde_json::from_str::<DropboxError>(body) {
            format!("Dropbox API error ({}): {}", status, error.error_summary)
        } else {
            format!("Dropbox API error ({}): {}", status, body)
        }
    }

    /// Parses Dropbox timestamp to Unix timestamp
    fn parse_timestamp(timestamp: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(timestamp)
            .ok()
            .map(|dt| dt.timestamp())
            .unwrap_or(0)
    }
}

#[async_trait]
impl BackupProvider for DropboxProvider {
    fn provider_type(&self) -> BackupProviderType {
        BackupProviderType::Dropbox
    }

    fn is_authenticated(&self) -> bool {
        // Use try_read to avoid blocking
        self.authenticated.try_read()
            .map(|guard| *guard)
            .unwrap_or(false)
    }

    async fn authenticate(&mut self, credentials_json: &str) -> Result<(), String> {
        // Parse credentials
        let creds: DropboxCredentials = serde_json::from_str(credentials_json)
            .map_err(|e| format!("Invalid credentials format: {}", e))?;

        // Test authentication by getting account info
        let response = self.client
            .post(&format!("{}/users/get_current_account", DROPBOX_API_URL))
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

        // Test by getting account info
        let response = self.client
            .post(&format!("{}/users/get_current_account", DROPBOX_API_URL))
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

        let mut all_files = Vec::new();
        let mut cursor: Option<String> = None;
        let mut has_more = true;

        // Normalize path (Dropbox uses empty string for root)
        let path = if prefix.is_empty() || prefix == "/" {
            "".to_string()
        } else {
            prefix.to_string()
        };

        while has_more {
            let (entries, new_cursor, more) = if let Some(ref c) = cursor {
                // Continue listing with cursor
                self.list_folder_continue(c).await?
            } else {
                // Initial listing
                self.list_folder(&path).await?
            };

            all_files.extend(entries);
            cursor = Some(new_cursor);
            has_more = more;
        }

        Ok(all_files)
    }

    async fn upload(&self, local_path: &Path, remote_path: &str) -> Result<(), String> {
        if !self.is_authenticated() {
            return Err("Not authenticated".to_string());
        }

        // Read file contents
        let contents = tokio::fs::read(local_path)
            .await
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Prepare upload parameters
        let upload_params = serde_json::json!({
            "path": remote_path,
            "mode": "overwrite",
            "autorename": false,
            "mute": false
        });

        // Upload file
        let response = self.client
            .post(&format!("{}/files/upload", DROPBOX_CONTENT_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .header("Dropbox-API-Arg", upload_params.to_string())
            .body(contents)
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

        // Prepare download parameters
        let download_params = serde_json::json!({
            "path": remote_path
        });

        // Download file
        let response = self.client
            .post(&format!("{}/files/download", DROPBOX_CONTENT_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header("Dropbox-API-Arg", download_params.to_string())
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

        // Delete file
        let delete_params = serde_json::json!({
            "path": remote_path
        });

        let response = self.client
            .post(&format!("{}/files/delete_v2", DROPBOX_API_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header(header::CONTENT_TYPE, "application/json")
            .json(&delete_params)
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

impl DropboxProvider {
    /// List folder (initial request)
    async fn list_folder(&self, path: &str) -> Result<(Vec<CloudFile>, String, bool), String> {
        let list_params = serde_json::json!({
            "path": path,
            "recursive": false,
            "include_deleted": false
        });

        let response = self.client
            .post(&format!("{}/files/list_folder", DROPBOX_API_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header(header::CONTENT_TYPE, "application/json")
            .json(&list_params)
            .send()
            .await
            .map_err(|e| format!("List folder request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: ListFolderResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let files = list_response.entries
            .into_iter()
            .filter(|entry| entry.tag == "file")
            .map(|entry| CloudFile {
                path: entry.path_display.unwrap_or_default(),
                size: entry.size,
                modified: Self::parse_timestamp(&entry.server_modified.unwrap_or_default()),
                metadata: Some(entry.name),
            })
            .collect();

        Ok((files, list_response.cursor, list_response.has_more))
    }

    /// Continue listing with cursor
    async fn list_folder_continue(&self, cursor: &str) -> Result<(Vec<CloudFile>, String, bool), String> {
        let continue_params = serde_json::json!({
            "cursor": cursor
        });

        let response = self.client
            .post(&format!("{}/files/list_folder/continue", DROPBOX_API_URL))
            .header(header::AUTHORIZATION, self.auth_header().await?)
            .header(header::CONTENT_TYPE, "application/json")
            .json(&continue_params)
            .send()
            .await
            .map_err(|e| format!("List folder continue request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(Self::parse_error(status, &body));
        }

        let list_response: ListFolderResponse = response.json().await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let files = list_response.entries
            .into_iter()
            .filter(|entry| entry.tag == "file")
            .map(|entry| CloudFile {
                path: entry.path_display.unwrap_or_default(),
                size: entry.size,
                modified: Self::parse_timestamp(&entry.server_modified.unwrap_or_default()),
                metadata: Some(entry.name),
            })
            .collect();

        Ok((files, list_response.cursor, list_response.has_more))
    }
}
