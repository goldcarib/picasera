use crate::database::Database;
use crate::models::Tag;
use std::collections::HashMap;

/// Saves tags for a photo
/// Replaces existing tags with the provided list
#[tauri::command]
pub fn save_photo_tags_command(
    photo_path: String,
    tags: Vec<String>,
    categories: HashMap<String, String>,
) -> Result<(), String> {
    println!("🦀 save_photo_tags_command called");
    println!("   photo_path: {}", photo_path);
    println!("   tags: {:?}", tags);
    println!("   categories: {:?}", categories);
    
    let mut db = Database::new()?;
    println!("   ✅ Database connection established");
    
    db.save_photo_tags(&photo_path, &tags, &categories)?;
    println!("   ✅ Tags saved successfully");
    
    Ok(())
}

/// Gets all tags for a photo
#[tauri::command]
pub fn get_photo_tags_command(photo_path: String) -> Result<Vec<Tag>, String> {
    println!("🦀 get_photo_tags_command called");
    println!("   photo_path: {}", photo_path);
    
    let db = Database::new()?;
    let tags = db.get_photo_tags(&photo_path)?;
    
    println!("   ✅ Retrieved {} tags", tags.len());
    for tag in &tags {
        println!("      - {} (category: {:?})", tag.name, tag.category);
    }
    
    Ok(tags)
}

/// Searches for tags by name (for autocomplete)
/// Returns up to 20 tags ordered by usage count
#[tauri::command]
pub fn search_tags_command(query: String) -> Result<Vec<Tag>, String> {
    let db = Database::new()?;
    let search_query = if query.trim().is_empty() {
        None
    } else {
        Some(query.trim())
    };
    db.get_all_tags(search_query)
}

/// Gets all tags in the database
/// Ordered by usage count (most used first)
#[tauri::command]
pub fn get_all_tags_command() -> Result<Vec<Tag>, String> {
    let db = Database::new()?;
    db.get_all_tags(None)
}

/// Batch saves tags for multiple photos
/// Adds tags_to_add and removes tags_to_remove from all selected photos
#[tauri::command]
pub fn batch_save_tags_command(
    photo_paths: Vec<String>,
    tags_to_add: Vec<String>,
    tags_to_remove: Vec<String>,
    categories: HashMap<String, String>,
) -> Result<usize, String> {
    let mut db = Database::new()?;
    db.batch_save_tags(&photo_paths, &tags_to_add, &tags_to_remove, &categories)
}
