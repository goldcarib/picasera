use crate::database::Database;
use crate::models::{Photo, Album};
use crate::repository;
use std::fs;
use std::path::PathBuf;
use serde_json;

/// Migrates data from JSON files to SQLite database
pub fn migrate_from_json() -> Result<(), String> {
    println!("Starting migration from JSON to SQLite...");
    
    // 1. Check if migration is needed
    let mut db = Database::new()?;
    db.initialize_schema()?;
    
    let json_index_path = repository::get_index_path_string()?;
    let json_exists = PathBuf::from(&json_index_path).exists();
    let db_empty = db.is_empty()?;
    
    if !json_exists {
        println!("No JSON index found, skipping migration");
        return Ok(());
    }
    
    if !db_empty {
        println!("Database already contains data, skipping migration");
        return Ok(());
    }
    
    println!("JSON index found and database is empty, proceeding with migration...");
    
    // 2. Create backup
    println!("Creating backup of JSON files...");
    backup_json_files()?;
    
    // 3. Load JSON data
    println!("Loading JSON data...");
    let photos = load_json_index()?;
    let albums = load_json_albums()?;
    
    println!("Found {} photos and {} albums to migrate", photos.len(), albums.len());
    
    // 4. Migrate to SQLite with progress tracking
    let total = photos.len() + albums.len();
    let mut processed = 0;
    
    // Migrate photos in batches
    println!("Migrating photos...");
    if !photos.is_empty() {
        db.batch_insert_photos(&photos)?;
        processed += photos.len();
        println!("Progress: {}/{} ({:.1}%)", processed, total, (processed as f64 / total as f64) * 100.0);
    }
    
    // Migrate albums
    println!("Migrating albums...");
    for album in &albums {
        insert_album(&mut db, album)?;
        processed += 1;
        if processed % 10 == 0 || processed == total {
            println!("Progress: {}/{} ({:.1}%)", processed, total, (processed as f64 / total as f64) * 100.0);
        }
    }
    
    // 5. Verify migration
    println!("Verifying migration...");
    verify_migration(&db, &photos, &albums)?;
    
    println!("Migration completed successfully!");
    println!("Original JSON files have been backed up and can be deleted manually if desired.");
    
    Ok(())
}

/// Creates backup copies of JSON files
fn backup_json_files() -> Result<(), String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let picasera_dir = app_data_dir.join("picasera");
    let backup_dir = picasera_dir.join("backups");
    
    // Create backup directory
    if !backup_dir.exists() {
        fs::create_dir_all(&backup_dir)
            .map_err(|e| format!("Failed to create backup directory: {}", e))?;
    }
    
    // Backup photo index
    let index_path = picasera_dir.join("photo_index.json");
    if index_path.exists() {
        let backup_path = backup_dir.join("photo_index.json.backup");
        fs::copy(&index_path, &backup_path)
            .map_err(|e| format!("Failed to backup photo index: {}", e))?;
        println!("Backed up photo index to: {}", backup_path.display());
    }
    
    // Backup albums
    let albums_path = picasera_dir.join("albums.json");
    if albums_path.exists() {
        let backup_path = backup_dir.join("albums.json.backup");
        fs::copy(&albums_path, &backup_path)
            .map_err(|e| format!("Failed to backup albums: {}", e))?;
        println!("Backed up albums to: {}", backup_path.display());
    }
    
    // Create migration log
    let log_path = backup_dir.join("migration_log.txt");
    let log_content = format!(
        "Migration started at: {}\nJSON files backed up successfully\n",
        chrono::Utc::now().to_rfc3339()
    );
    fs::write(&log_path, log_content)
        .map_err(|e| format!("Failed to write migration log: {}", e))?;
    
    Ok(())
}

/// Loads photos from JSON index (for migration only)
fn load_json_index() -> Result<Vec<Photo>, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let index_path = app_data_dir.join("picasera").join("photo_index.json");
    
    if !index_path.exists() {
        return Ok(Vec::new());
    }
    
    let json = fs::read_to_string(&index_path)
        .map_err(|e| format!("Failed to read index: {}", e))?;
    
    let photos: Vec<Photo> = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse index: {}", e))?;
    
    Ok(photos)
}

/// Loads albums from JSON (for migration only)
fn load_json_albums() -> Result<Vec<Album>, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let albums_path = app_data_dir.join("picasera").join("albums.json");
    
    if !albums_path.exists() {
        return Ok(Vec::new());
    }
    
    let json = fs::read_to_string(&albums_path)
        .map_err(|e| format!("Failed to read albums: {}", e))?;
    
    let albums: Vec<Album> = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse albums: {}", e))?;
    
    Ok(albums)
}

/// Inserts an album into the database
fn insert_album(db: &mut Database, album: &Album) -> Result<(), String> {
    // Use the database's insert_album method (we'll add this to Database)
    db.insert_album(album)
}

/// Verifies that migration was successful
fn verify_migration(db: &Database, photos: &[Photo], albums: &[Album]) -> Result<(), String> {
    let db_photo_count = db.count_photos()?;
    let db_album_count = db.count_albums()?;
    
    if db_photo_count != photos.len() {
        return Err(format!(
            "Migration verification failed: expected {} photos, found {}",
            photos.len(),
            db_photo_count
        ));
    }
    
    if db_album_count != albums.len() {
        return Err(format!(
            "Migration verification failed: expected {} albums, found {}",
            albums.len(),
            db_album_count
        ));
    }
    
    println!("✓ Verification passed: {} photos and {} albums migrated successfully", 
             db_photo_count, db_album_count);
    
    Ok(())
}

/// Migrates existing albums to add hierarchy fields
/// Sets is_manual=true, parent_id=null, folder_path=null, is_orphaned=false for all existing albums
pub fn migrate_albums_to_hierarchy() -> Result<(), String> {
    let db = Database::new()?;
    
    // Check if migration is needed by checking if any album has is_manual = NULL
    // (This would indicate old schema)
    // Note: SQLite doesn't have a boolean type, so we check for NULL or 0/1
    let needs_migration: bool = db.query_row(
        "SELECT COUNT(*) > 0 FROM albums WHERE is_manual IS NULL",
        &[],
        |row| row.get(0)
    ).unwrap_or(false);
    
    if !needs_migration {
        println!("Album hierarchy migration not needed");
        return Ok(());
    }
    
    println!("Migrating albums to support hierarchy...");
    
    // Update all existing albums to set default values
    let updated = db.execute(
        "UPDATE albums 
         SET is_manual = 1,
             parent_id = NULL,
             folder_path = NULL,
             is_orphaned = 0
         WHERE is_manual IS NULL",
        &[]
    )?;
    
    println!("Migrated {} albums to hierarchy schema", updated);
    
    Ok(())
}

/// Checks if migration is needed
pub fn needs_migration() -> Result<bool, String> {
    let json_index_path = repository::get_index_path_string()?;
    let json_exists = PathBuf::from(&json_index_path).exists();
    
    if !json_exists {
        return Ok(false);
    }
    
    let db = Database::new()?;
    let db_empty = db.is_empty()?;
    
    Ok(json_exists && db_empty)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_needs_migration() {
        // This test depends on the actual filesystem state
        // In a real scenario, you'd mock the filesystem
        let result = needs_migration();
        assert!(result.is_ok());
    }
}
