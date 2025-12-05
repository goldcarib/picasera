use crate::models::Photo;
use crate::repository;
use crate::database::Database;

/// Loads the photo index from disk
#[tauri::command]
pub fn load_index_command() -> Result<Vec<Photo>, String> {
    repository::load_index()
}

/// Saves the photo index to disk
#[tauri::command]
pub fn save_index_command(photos: Vec<Photo>) -> Result<(), String> {
    repository::save_index(&photos)
}

/// Gets the path to the index file (for debugging)
#[tauri::command]
pub fn get_index_path_command() -> Result<String, String> {
    repository::get_index_path_string()
}

/// Clears all data from the SQLite database
/// This is a destructive operation that removes all photos, albums, faces, and objects
#[tauri::command]
pub fn clear_index_command() -> Result<(), String> {
    let db = Database::new()?;
    db.clear_all_data()?;
    Ok(())
}
