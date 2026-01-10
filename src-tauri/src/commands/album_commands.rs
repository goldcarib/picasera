use crate::models::Album;
use crate::repository;
use uuid::Uuid;

/// Creates a new album with optional parent
#[tauri::command]
pub fn create_album_command(name: String, parent_id: Option<String>) -> Result<Album, String> {
    eprintln!("🦀 create_album_command called: name={}, parent_id={:?}", name, parent_id);
    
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
    
    eprintln!("💾 Inserting new album directly to database...");
    // Directly insert the new album (much faster than loading all albums)
    let mut db = crate::database::Database::new()?;
    db.insert_album(&album)?;
    eprintln!("✅ Album created successfully");
    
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
    eprintln!("🦀 add_photo_to_album_command called: album_id={}, photo_path={}", album_id, photo_path);
    
    let db = crate::database::Database::new()?;
    let conn = db.connection()?;
    
    // Check if the association already exists
    let existing = conn.query_row(
        "SELECT COUNT(*) FROM album_photos WHERE album_id = ?1 AND photo_path = ?2",
        rusqlite::params![album_id, photo_path],
        |row| row.get::<_, i64>(0)
    ).map_err(|e| format!("Failed to check existing association: {}", e))?;
    
    if existing > 0 {
        eprintln!("⚠️  Photo already in album, skipping");
        return Ok(());
    }
    
    // Verify album exists
    let album_exists = conn.query_row(
        "SELECT COUNT(*) FROM albums WHERE id = ?1",
        rusqlite::params![album_id],
        |row| row.get::<_, i64>(0)
    ).map_err(|e| format!("Failed to check album existence: {}", e))?;
    
    if album_exists == 0 {
        eprintln!("❌ Album not found: {}", album_id);
        return Err("Album not found".to_string());
    }
    
    // Add the photo to the album
    let now = chrono::Utc::now().timestamp();
    conn.execute(
        "INSERT INTO album_photos (album_id, photo_path, added_at) VALUES (?1, ?2, ?3)",
        rusqlite::params![album_id, photo_path, now],
    ).map_err(|e| format!("Failed to add photo to album: {}", e))?;
    
    eprintln!("✅ Photo added to album successfully");
    
    Ok(())
}

/// Removes a photo from an album
#[tauri::command]
pub fn remove_photo_from_album_command(album_id: String, photo_path: String) -> Result<(), String> {
    eprintln!("🦀 remove_photo_from_album_command called: album_id={}, photo_path={}", album_id, photo_path);
    
    let db = crate::database::Database::new()?;
    let conn = db.connection()?;
    
    // Remove the photo from the album
    let rows_affected = conn.execute(
        "DELETE FROM album_photos WHERE album_id = ?1 AND photo_path = ?2",
        rusqlite::params![album_id, photo_path],
    ).map_err(|e| format!("Failed to remove photo from album: {}", e))?;
    
    if rows_affected == 0 {
        eprintln!("⚠️  Photo was not in album");
    } else {
        eprintln!("✅ Photo removed from album successfully");
    }
    
    Ok(())
}

/// Renames an album
#[tauri::command]
pub fn rename_album_command(album_id: String, new_name: String) -> Result<(), String> {
    eprintln!("🦀 rename_album_command called: album_id={}, new_name={}", album_id, new_name);
    
    // Validate name
    let trimmed_name = new_name.trim();
    if trimmed_name.is_empty() {
        return Err("Album name cannot be empty".to_string());
    }
    
    if trimmed_name.len() > 100 {
        return Err("Album name too long (max 100 characters)".to_string());
    }
    
    let db = crate::database::Database::new()?;
    let conn = db.connection()?;
    let now = chrono::Utc::now().timestamp();
    
    // Update the album name
    let rows_affected = conn.execute(
        "UPDATE albums SET name = ?1, updated_at = ?2 WHERE id = ?3",
        rusqlite::params![trimmed_name, now, album_id],
    ).map_err(|e| format!("Failed to rename album: {}", e))?;
    
    if rows_affected == 0 {
        return Err("Album not found".to_string());
    }
    
    eprintln!("✅ Album renamed successfully");
    Ok(())
}

/// Deletes an album
#[tauri::command]
pub fn delete_album_command(album_id: String) -> Result<(), String> {
    eprintln!("🦀 delete_album_command called: album_id={}", album_id);
    
    let db = crate::database::Database::new()?;
    let conn = db.connection()?;
    
    // Delete album photos first (foreign key constraint)
    conn.execute(
        "DELETE FROM album_photos WHERE album_id = ?1",
        rusqlite::params![album_id],
    ).map_err(|e| format!("Failed to delete album photos: {}", e))?;
    
    // Delete the album
    let rows_affected = conn.execute(
        "DELETE FROM albums WHERE id = ?1",
        rusqlite::params![album_id],
    ).map_err(|e| format!("Failed to delete album: {}", e))?;
    
    if rows_affected == 0 {
        return Err("Album not found".to_string());
    }
    
    eprintln!("✅ Album deleted successfully");
    Ok(())
}
