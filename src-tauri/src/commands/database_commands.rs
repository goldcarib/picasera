use crate::database::{Database, DatabaseStats};

/// Gets database statistics
#[tauri::command]
pub fn get_database_stats() -> Result<DatabaseStats, String> {
    let db = Database::new()?;
    db.get_stats()
}

/// Gets the database file path
#[tauri::command]
pub fn get_database_path() -> Result<String, String> {
    let path = Database::get_database_path()?;
    Ok(path.to_string_lossy().to_string())
}

/// Checks if the app is using SQLite (vs JSON)
#[tauri::command]
pub fn is_using_sqlite() -> Result<bool, String> {
    let db = Database::new()?;
    // If database is not empty, we're using SQLite
    Ok(!db.is_empty()?)
}
