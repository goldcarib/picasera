use crate::models::Album;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use uuid::Uuid;

/// Represents a folder node in the directory tree
#[derive(Debug, Clone)]
struct FolderNode {
    path: PathBuf,
    name: String,
    photos: Vec<String>,
    children: Vec<FolderNode>,
}

/// Scanner for creating albums from folder structure
pub struct FolderScanner {
    root_path: PathBuf,
}

impl FolderScanner {
    /// Creates a new folder scanner for the given root path
    pub fn new(root_path: PathBuf) -> Self {
        Self { root_path }
    }

    /// Scans directory and creates album hierarchy
    /// Returns a flat list of albums with parent-child relationships
    pub fn scan_and_create_albums(&self, photo_paths: &[String]) -> Result<Vec<Album>, String> {
        // Build folder tree from photo paths
        let folder_tree = self.build_folder_tree(photo_paths)?;
        
        // Convert folder tree to albums
        let mut albums = self.folder_tree_to_albums(&folder_tree, None)?;
        
        // Ensure all album names are unique
        self.ensure_unique_name(&mut albums);
        
        Ok(albums)
    }

    /// Builds a folder tree structure from photo paths
    fn build_folder_tree(&self, photo_paths: &[String]) -> Result<FolderNode, String> {
        // Group photos by their parent directory
        let mut folder_photos: HashMap<PathBuf, Vec<String>> = HashMap::new();
        
        for photo_path in photo_paths {
            let path = Path::new(photo_path);
            if let Some(parent) = path.parent() {
                folder_photos
                    .entry(parent.to_path_buf())
                    .or_insert_with(Vec::new)
                    .push(photo_path.clone());
            }
        }

        // Build tree starting from root
        self.build_node(&self.root_path, &folder_photos)
    }

    /// Recursively builds a folder node
    fn build_node(
        &self,
        path: &Path,
        folder_photos: &HashMap<PathBuf, Vec<String>>,
    ) -> Result<FolderNode, String> {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Root")
            .to_string();

        // Get photos directly in this folder
        let photos = folder_photos.get(path).cloned().unwrap_or_default();

        // Find all subdirectories that contain photos (directly or in subfolders)
        let mut children = Vec::new();
        
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        let child_path = entry.path();
                        
                        // Check if this directory or any subdirectory contains photos
                        if self.contains_photos(&child_path, folder_photos) {
                            let child_node = self.build_node(&child_path, folder_photos)?;
                            children.push(child_node);
                        }
                    }
                }
            }
        }

        Ok(FolderNode {
            path: path.to_path_buf(),
            name,
            photos,
            children,
        })
    }

    /// Checks if a directory or any of its subdirectories contain photos
    fn contains_photos(&self, path: &Path, folder_photos: &HashMap<PathBuf, Vec<String>>) -> bool {
        // Check if this directory has photos
        if folder_photos.contains_key(path) {
            return true;
        }

        // Check subdirectories
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        if self.contains_photos(&entry.path(), folder_photos) {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    /// Converts folder tree to flat list of albums with parent-child relationships
    fn folder_tree_to_albums(
        &self,
        node: &FolderNode,
        parent_id: Option<String>,
    ) -> Result<Vec<Album>, String> {
        let mut albums = Vec::new();

        // For the root node, create an album if it has photos directly in it
        // Then process children as sub-albums
        if node.path == self.root_path {
            // Create album for root if it has photos
            if !node.photos.is_empty() {
                let album_id = Uuid::new_v4().to_string();
                let album_name = self.generate_unique_name(&node.name, &node.path);

                let album = Album {
                    id: album_id.clone(),
                    name: album_name,
                    photo_paths: node.photos.clone(),
                    created_at: chrono::Utc::now().timestamp(),
                    parent_id: None,
                    folder_path: Some(node.path.to_string_lossy().to_string()),
                    is_manual: false,
                    is_orphaned: false,
                };

                albums.push(album.clone());
                
                // Process children with this root album as parent
                for child in &node.children {
                    let child_albums = self.folder_tree_to_albums(child, Some(album_id.clone()))?;
                    albums.extend(child_albums);
                }
            } else {
                // No photos in root, just process children without a parent
                for child in &node.children {
                    let child_albums = self.folder_tree_to_albums(child, None)?;
                    albums.extend(child_albums);
                }
            }
            return Ok(albums);
        }

        // Create album for this folder if it has photos or children
        if !node.photos.is_empty() || !node.children.is_empty() {
            let album_id = Uuid::new_v4().to_string();
            let album_name = self.generate_unique_name(&node.name, &node.path);

            let album = Album {
                id: album_id.clone(),
                name: album_name,
                photo_paths: node.photos.clone(),
                created_at: chrono::Utc::now().timestamp(),
                parent_id: parent_id.clone(),
                folder_path: Some(node.path.to_string_lossy().to_string()),
                is_manual: false,
                is_orphaned: false,
            };

            albums.push(album);

            // Process children with this album as parent
            for child in &node.children {
                let child_albums = self.folder_tree_to_albums(child, Some(album_id.clone()))?;
                albums.extend(child_albums);
            }
        }

        Ok(albums)
    }

    /// Generates a unique album name, handling duplicate folder names
    /// Appends parent folder name if needed: "Photos (Vacation)" vs "Photos (Work)"
    fn generate_unique_name(&self, base_name: &str, path: &Path) -> String {
        // Get parent folder name for disambiguation
        if let Some(parent) = path.parent() {
            if parent != self.root_path {
                if let Some(parent_name) = parent.file_name().and_then(|n| n.to_str()) {
                    // Return format: "FolderName (ParentName)"
                    return format!("{} ({})", base_name, parent_name);
                }
            }
        }
        
        // No parent or parent is root, just use base name
        base_name.to_string()
    }
    
    /// Checks if an album name would be duplicate and generates unique name if needed
    pub fn ensure_unique_name(&self, albums: &mut [Album]) {
        use std::collections::HashMap;
        
        // Track name occurrences
        let mut name_counts: HashMap<String, Vec<usize>> = HashMap::new();
        
        for (idx, album) in albums.iter().enumerate() {
            name_counts
                .entry(album.name.clone())
                .or_insert_with(Vec::new)
                .push(idx);
        }
        
        // For each duplicate name, append parent folder name
        for (name, indices) in name_counts {
            if indices.len() > 1 {
                // Multiple albums with same name - disambiguate them
                for &idx in &indices {
                    if let Some(folder_path) = &albums[idx].folder_path {
                        let path = Path::new(folder_path);
                        let base_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or(&name);
                        
                        albums[idx].name = self.generate_unique_name(base_name, path);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_folder_scanner_creation() {
        let scanner = FolderScanner::new(PathBuf::from("/test/path"));
        assert_eq!(scanner.root_path, PathBuf::from("/test/path"));
    }

    #[test]
    fn test_generate_unique_name() {
        let scanner = FolderScanner::new(PathBuf::from("/test"));
        let name = scanner.generate_unique_name("Photos", Path::new("/test/Photos"));
        assert_eq!(name, "Photos");
    }
}
