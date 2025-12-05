use crate::models::Album;
use crate::repository;
use uuid::Uuid;

/// Creates a new album with optional parent
#[tauri::command]
pub fn create_album_command(name: String, parent_id: Option<String>) -> Result<Album, String> {
    // Validate name
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("Album name cannot be empty".to_string());
    }
    
    if trimmed_name.len() > 100 {
        return Err("Album name too long (max 100 characters)".to_string());
    }
    
    // If parent_id is provided, validate it exists
    if let Some(ref pid) = parent_id {
        let albums = repository::load_albums()?;
        if !albums.iter().any(|a| &a.id == pid) {
            return Err(format!("Parent album not found: {}", pid));
        }
    }
    
    // Create album
    let album = Album {
        id: Uuid::new_v4().to_string(),
        name: trimmed_name.to_string(),
        photo_paths: Vec::new(),
        created_at: chrono::Utc::now().timestamp(),
        parent_id,                 // Use provided parent_id
        folder_path: None,         // Manual albums have no folder path
        is_manual: true,           // This is a manually created album
        is_orphaned: false,        // New albums are not orphaned
    };
    
    // Load existing albums
    let mut albums = repository::load_albums()?;
    albums.push(album.clone());
    
    // Save updated albums with hierarchy validation
    repository::save_albums_with_hierarchy(&albums)?;
    
    Ok(album)
}

/// Gets all albums
#[tauri::command]
pub fn get_albums_command() -> Result<Vec<Album>, String> {
    repository::load_albums()
}

/// Adds a photo to an album
#[tauri::command]
pub fn add_photo_to_album_command(album_id: String, photo_path: String) -> Result<(), String> {
    let mut albums = repository::load_albums()?;
    
    let album = albums
        .iter_mut()
        .find(|a| a.id == album_id)
        .ok_or_else(|| "Album not found".to_string())?;
    
    // Don't add duplicates
    if !album.photo_paths.contains(&photo_path) {
        album.photo_paths.push(photo_path);
    }
    
    repository::save_albums(&albums)?;
    Ok(())
}

/// Removes a photo from an album
#[tauri::command]
pub fn remove_photo_from_album_command(album_id: String, photo_path: String) -> Result<(), String> {
    let mut albums = repository::load_albums()?;
    
    let album = albums
        .iter_mut()
        .find(|a| a.id == album_id)
        .ok_or_else(|| "Album not found".to_string())?;
    
    album.photo_paths.retain(|p| p != &photo_path);
    
    repository::save_albums(&albums)?;
    Ok(())
}

/// Renames an album
#[tauri::command]
pub fn rename_album_command(album_id: String, new_name: String) -> Result<(), String> {
    // Validate name
    let trimmed_name = new_name.trim();
    if trimmed_name.is_empty() {
        return Err("Album name cannot be empty".to_string());
    }
    
    if trimmed_name.len() > 100 {
        return Err("Album name too long (max 100 characters)".to_string());
    }
    
    let mut albums = repository::load_albums()?;
    
    let album = albums
        .iter_mut()
        .find(|a| a.id == album_id)
        .ok_or_else(|| "Album not found".to_string())?;
    
    album.name = trimmed_name.to_string();
    
    repository::save_albums(&albums)?;
    Ok(())
}

/// Deletes an album
#[tauri::command]
pub fn delete_album_command(album_id: String) -> Result<(), String> {
    let mut albums = repository::load_albums()?;
    albums.retain(|a| a.id != album_id);
    repository::save_albums(&albums)?;
    Ok(())
}
