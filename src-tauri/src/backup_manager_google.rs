// Simple Google Drive backup manager for MVP
use crate::google_drive_client::GoogleDriveClient;
use std::path::Path;
use tokio::sync::Mutex;

pub struct GoogleBackupManager {
    client: Mutex<GoogleDriveClient>,
}

impl GoogleBackupManager {
    pub fn new() -> Self {
        Self {
            client: Mutex::new(GoogleDriveClient::new()),
        }
    }

    /// Check if authenticated
    pub async fn is_connected(&self) -> bool {
        let client = self.client.lock().await;
        client.is_authenticated().await
    }

    /// Upload a single photo to Google Drive
    pub async fn upload_photo(&self, photo_path: &Path) -> Result<String, String> {
        let mut client = self.client.lock().await;
        
        let filename = photo_path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| "Invalid filename".to_string())?;

        client.upload_file(photo_path, filename).await
    }

    /// List all backed up photos
    pub async fn list_backups(&self) -> Result<Vec<crate::google_drive_client::DriveFile>, String> {
        let mut client = self.client.lock().await;
        client.list_files().await
    }

    /// Download a photo from backup
    pub async fn download_photo(&self, file_id: &str, local_path: &Path) -> Result<(), String> {
        let client = self.client.lock().await;
        client.download_file(file_id, local_path).await
    }

    /// Delete a photo from backup
    pub async fn delete_backup(&self, file_id: &str) -> Result<(), String> {
        let client = self.client.lock().await;
        client.delete_file(file_id).await
    }
}