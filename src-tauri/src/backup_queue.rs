// Simple backup queue for MVP
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupItem {
    pub path: PathBuf,
    pub filename: String,
    pub size: u64,
    pub added_at: i64,
}

pub struct BackupQueue {
    items: VecDeque<BackupItem>,
}

impl BackupQueue {
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    /// Add a photo to the backup queue
    pub fn add_photo(&mut self, path: PathBuf) -> Result<(), String> {
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| "Invalid filename".to_string())?
            .to_string();

        let metadata = std::fs::metadata(&path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?;

        let item = BackupItem {
            path,
            filename,
            size: metadata.len(),
            added_at: chrono::Utc::now().timestamp(),
        };

        self.items.push_back(item);
        Ok(())
    }

    /// Get the next item to backup
    pub fn next_item(&mut self) -> Option<BackupItem> {
        self.items.pop_front()
    }

    /// Get queue size
    pub fn size(&self) -> usize {
        self.items.len()
    }

    /// Check if queue is empty
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Clear all items
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Get all items (for display)
    pub fn items(&self) -> &VecDeque<BackupItem> {
        &self.items
    }
}