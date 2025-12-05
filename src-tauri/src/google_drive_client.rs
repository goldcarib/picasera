// Google Drive API client
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::token_storage;

const DRIVE_API_BASE: &str = "https://www.googleapis.com/drive/v3";
const UPLOAD_API_BASE: &str = "https://www.googleapis.com/upload/drive/v3";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveFile {
    pub id: String,
    pub name: String,
    #[serde(rename = "mimeType")]
    pub mime_type: String,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(rename = "modifiedTime", default)]
    pub modified_time: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct FileListResponse {
    files: Vec<DriveFile>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
}

#[derive(Debug, Serialize)]
struct FileMetadata {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    parents: Option<Vec<String>>,
}

pub struct GoogleDriveClient {
    client: Client,
    picasero_folder_id: Option<String>,
}

impl GoogleDriveClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            picasero_folder_id: None,
        }
    }

    /// Get access token from storage
    async fn get_access_token(&self) -> Result<String, String> {
        let (access_token, _) = token_storage::load_tokens()?;
        Ok(access_token)
    }

    /// Check if authenticated
    pub async fn is_authenticated(&self) -> bool {
        token_storage::has_tokens()
    }

    /// Get or create the Picasero Backups folder
    pub async fn get_or_create_backup_folder(&mut self) -> Result<String, String> {
        // Return cached folder ID if available
        if let Some(folder_id) = &self.picasero_folder_id {
            return Ok(folder_id.clone());
        }

        let access_token = self.get_access_token().await?;

        // Search for existing folder
        let search_url = format!(
            "{}/files?q=name='Picasero Backups' and mimeType='application/vnd.google-apps.folder' and trashed=false",
            DRIVE_API_BASE
        );

        let response = self
            .client
            .get(&search_url)
            .bearer_auth(&access_token)
            .send()
            .await
            .map_err(|e| format!("Failed to search for folder: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to search folder: {}", response.status()));
        }

        let list: FileListResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse search response: {}", e))?;

        // If folder exists, use it
        if let Some(folder) = list.files.first() {
            self.picasero_folder_id = Some(folder.id.clone());
            return Ok(folder.id.clone());
        }

        // Create new folder
        let create_url = format!("{}/files", DRIVE_API_BASE);
        let metadata = serde_json::json!({
            "name": "Picasero Backups",
            "mimeType": "application/vnd.google-apps.folder"
        });

        let response = self
            .client
            .post(&create_url)
            .bearer_auth(&access_token)
            .json(&metadata)
            .send()
            .await
            .map_err(|e| format!("Failed to create folder: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to create folder: {}", response.status()));
        }

        let folder: DriveFile = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse create response: {}", e))?;

        self.picasero_folder_id = Some(folder.id.clone());
        Ok(folder.id)
    }

    /// Upload a file to Google Drive
    pub async fn upload_file(
        &mut self,
        local_path: &std::path::Path,
        filename: &str,
    ) -> Result<String, String> {
        let access_token = self.get_access_token().await?;
        let folder_id = self.get_or_create_backup_folder().await?;

        // Read file content
        let file_content = tokio::fs::read(local_path)
            .await
            .map_err(|e| format!("Failed to read file: {}", e))?;

        // Create metadata
        let metadata = FileMetadata {
            name: filename.to_string(),
            parents: Some(vec![folder_id]),
        };

        // Use multipart upload
        let url = format!("{}/files?uploadType=multipart", UPLOAD_API_BASE);

        let metadata_part = reqwest::multipart::Part::text(serde_json::to_string(&metadata).unwrap())
            .mime_str("application/json")
            .unwrap();

        let file_part = reqwest::multipart::Part::bytes(file_content)
            .file_name(filename.to_string())
            .mime_str("application/octet-stream")
            .unwrap();

        let form = reqwest::multipart::Form::new()
            .part("metadata", metadata_part)
            .part("file", file_part);

        let response = self
            .client
            .post(&url)
            .bearer_auth(&access_token)
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("Failed to upload file: {}", e))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(format!("Upload failed: {}", error_text));
        }

        let file: DriveFile = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse upload response: {}", e))?;

        Ok(file.id)
    }

    /// List files in the backup folder
    pub async fn list_files(&mut self) -> Result<Vec<DriveFile>, String> {
        let access_token = self.get_access_token().await?;
        let folder_id = self.get_or_create_backup_folder().await?;

        let url = format!(
            "{}/files?q='{}' in parents and trashed=false&fields=files(id,name,mimeType,size,modifiedTime)",
            DRIVE_API_BASE, folder_id
        );

        let response = self
            .client
            .get(&url)
            .bearer_auth(&access_token)
            .send()
            .await
            .map_err(|e| format!("Failed to list files: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to list files: {}", response.status()));
        }

        let list: FileListResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse list response: {}", e))?;

        Ok(list.files)
    }

    /// Download a file from Google Drive
    pub async fn download_file(
        &self,
        file_id: &str,
        local_path: &std::path::Path,
    ) -> Result<(), String> {
        let access_token = self.get_access_token().await?;

        let url = format!("{}/files/{}?alt=media", DRIVE_API_BASE, file_id);

        let response = self
            .client
            .get(&url)
            .bearer_auth(&access_token)
            .send()
            .await
            .map_err(|e| format!("Failed to download file: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to download file: {}", response.status()));
        }

        let bytes = response
            .bytes()
            .await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        tokio::fs::write(local_path, bytes)
            .await
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }

    /// Delete a file from Google Drive
    pub async fn delete_file(&self, file_id: &str) -> Result<(), String> {
        let access_token = self.get_access_token().await?;

        let url = format!("{}/files/{}", DRIVE_API_BASE, file_id);

        let response = self
            .client
            .delete(&url)
            .bearer_auth(&access_token)
            .send()
            .await
            .map_err(|e| format!("Failed to delete file: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to delete file: {}", response.status()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = GoogleDriveClient::new();
        assert!(client.picasero_folder_id.is_none());
    }
}
