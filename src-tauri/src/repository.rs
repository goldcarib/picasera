use crate::models::Photo;
use crate::database::{Database, PhotoFilters};
use std::fs;
use std::path::PathBuf;

/// Gets the path to the index file in the app data directory
fn get_index_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let picasera_dir = app_data_dir.join("picasera");
    
    // Create directory if it doesn't exist
    if !picasera_dir.exists() {
        fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    
    Ok(picasera_dir.join("photo_index.json"))
}

/// Saves the photo index to SQLite database
/// Only inserts NEW photos - does not overwrite existing photos to preserve ratings/tags
pub fn save_index(photos: &[Photo]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Filter to only NEW photos that don't exist in database
    let mut new_photos = Vec::new();
    for photo in photos {
        match db.get_photo(&photo.path) {
            Ok(None) => {
                // Photo doesn't exist - add it
                new_photos.push(photo.clone());
            }
            Ok(Some(_)) => {
                // Photo exists - skip it to preserve ratings/tags
                // The scan already merged ratings/tags from database
            }
            Err(e) => {
                eprintln!("Warning: Failed to check if photo exists: {}", e);
                // On error, add it anyway
                new_photos.push(photo.clone());
            }
        }
    }
    
    if !new_photos.is_empty() {
        eprintln!("Inserting {} new photos (skipping {} existing)", new_photos.len(), photos.len() - new_photos.len());
        db.batch_insert_photos(&new_photos)?;
    } else {
        eprintln!("No new photos to insert (all {} photos already in database)", photos.len());
    }
    
    Ok(())
}

/// Loads the photo index from SQLite database
pub fn load_index() -> Result<Vec<Photo>, String> {
    let db = Database::new()?;
    let filters = PhotoFilters::default();
    db.get_photos(&filters)
}

/// Gets the path to the index file for debugging
pub fn get_index_path_string() -> Result<String, String> {
    let path = get_index_path()?;
    Ok(path.to_string_lossy().to_string())
}

/// Gets the path to the albums file
fn get_albums_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let picasera_dir = app_data_dir.join("picasera");
    
    if !picasera_dir.exists() {
        fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    
    Ok(picasera_dir.join("albums.json"))
}

/// Saves albums to SQLite database
/// IMPORTANT: Only inserts NEW albums. Does NOT delete existing albums.
/// This preserves user-created manual albums when importing new folders.
pub fn save_albums(albums: &[crate::models::Album]) -> Result<(), String> {
    let mut db = Database::new()?;
    
    // Load existing albums to check which ones are new
    let existing_albums = db.get_albums()?;
    let existing_ids: std::collections::HashSet<String> = 
        existing_albums.iter().map(|a| a.id.clone()).collect();
    
    // Only insert NEW albums (skip existing ones to preserve them)
    let mut new_count = 0;
    let mut skipped_count = 0;
    
    for album in albums {
        if !existing_ids.contains(&album.id) {
            // New album - insert it
            db.insert_album(album)?;
            new_count += 1;
        } else {
            // Album already exists - skip it to preserve user data
            skipped_count += 1;
        }
    }
    
    eprintln!("Inserted {} new albums (skipped {} existing)", new_count, skipped_count);
    
    Ok(())
}

/// Loads albums from SQLite database
pub fn load_albums() -> Result<Vec<crate::models::Album>, String> {
    let db = Database::new()?;
    db.get_albums()
}

/// Validates album hierarchy for referential integrity
/// Ensures all parent_id references point to existing albums
pub fn validate_hierarchy(albums: &[crate::models::Album]) -> Result<(), String> {
    use std::collections::HashSet;
    
    // Collect all album IDs
    let album_ids: HashSet<String> = albums.iter().map(|a| a.id.clone()).collect();
    
    // Check each album's parent_id
    for album in albums {
        if let Some(parent_id) = &album.parent_id {
            if !album_ids.contains(parent_id) {
                return Err(format!(
                    "Album '{}' has invalid parent_id '{}' - parent album not found",
                    album.name, parent_id
                ));
            }
        }
    }
    
    // Check for circular references
    for album in albums {
        if has_circular_reference(album, albums)? {
            return Err(format!(
                "Album '{}' has circular parent-child reference",
                album.name
            ));
        }
    }
    
    Ok(())
}

/// Checks if an album has a circular parent reference
fn has_circular_reference(
    album: &crate::models::Album,
    all_albums: &[crate::models::Album],
) -> Result<bool, String> {
    use std::collections::HashSet;
    
    let mut visited = HashSet::new();
    let mut current_id = album.parent_id.clone();
    
    while let Some(parent_id) = current_id {
        // If we've seen this ID before, we have a cycle
        if !visited.insert(parent_id.clone()) {
            return Ok(true);
        }
        
        // Find the parent album
        if let Some(parent) = all_albums.iter().find(|a| a.id == parent_id) {
            current_id = parent.parent_id.clone();
        } else {
            // Parent not found - this will be caught by validate_hierarchy
            break;
        }
    }
    
    Ok(false)
}

/// Saves albums with hierarchy validation
pub fn save_albums_with_hierarchy(albums: &[crate::models::Album]) -> Result<(), String> {
    // Validate hierarchy before saving
    validate_hierarchy(albums)?;
    
    // Save albums
    save_albums(albums)
}

/// Loads albums and validates hierarchy
pub fn load_albums_with_hierarchy() -> Result<Vec<crate::models::Album>, String> {
    let albums = load_albums()?;
    
    // Validate loaded hierarchy
    validate_hierarchy(&albums)?;
    
    Ok(albums)
}

/// Gets all photos that don't have color data
pub fn get_photos_without_colors() -> Result<Vec<Photo>, String> {
    let db = Database::new()?;
    db.get_photos_without_colors()
}

/// Checks if a photo has color data
pub fn has_color_data(photo_path: &str) -> Result<bool, String> {
    let db = Database::new()?;
    db.has_color_data(photo_path)
}

/// Saves color data for a single photo
pub fn save_photo_colors(photo_path: &str, colors: &[crate::models::RgbColor]) -> Result<(), String> {
    let mut db = Database::new()?;
    db.save_photo_colors(photo_path, colors)
}

/// Clears all color data from the database
pub fn clear_all_colors() -> Result<usize, String> {
    let mut db = Database::new()?;
    db.clear_all_colors()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_get_index_path() {
        let result = get_index_path();
        assert!(result.is_ok());
        let path = result.unwrap();
        assert!(path.to_string_lossy().contains("picasera"));
        assert!(path.to_string_lossy().contains("photo_index.json"));
    }
}
