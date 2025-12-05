use crate::models::AppSettings;
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

/// Get the path to the settings file
fn get_settings_path(app_handle: tauri::AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;

    Ok(app_data_dir.join("settings.json"))
}

/// Load application settings from disk
#[tauri::command]
pub fn load_settings_command(app_handle: tauri::AppHandle) -> Result<AppSettings, String> {
    let settings_path = get_settings_path(app_handle)?;

    if !settings_path.exists() {
        // Return default settings if file doesn't exist
        return Ok(AppSettings::default());
    }

    let contents = fs::read_to_string(&settings_path)
        .map_err(|e| format!("Failed to read settings file: {}", e))?;

    let settings: AppSettings = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse settings: {}", e))?;

    Ok(settings)
}

/// Save application settings to disk
#[tauri::command]
pub fn save_settings_command(
    app_handle: tauri::AppHandle,
    settings: AppSettings,
) -> Result<(), String> {
    let settings_path = get_settings_path(app_handle)?;

    let json = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    // Write to temp file first
    let temp_path = settings_path.with_extension("tmp");
    fs::write(&temp_path, json)
        .map_err(|e| format!("Failed to write settings file: {}", e))?;

    // Atomic rename
    fs::rename(&temp_path, &settings_path)
        .map_err(|e| format!("Failed to save settings file: {}", e))?;

    Ok(())
}

/// Get the path to the settings file (for debugging)
#[tauri::command]
pub fn get_settings_path_command(app_handle: tauri::AppHandle) -> Result<String, String> {
    let path = get_settings_path(app_handle)?;
    Ok(path.to_string_lossy().to_string())
}

/// Load settings from disk without app handle (for internal use)
/// This is used by the cache module to get user-configured cache size
pub fn load_settings_from_disk() -> Result<AppSettings, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?
        .join("com.picasero.app");

    let settings_path = app_data_dir.join("settings.json");

    if !settings_path.exists() {
        return Ok(AppSettings::default());
    }

    let contents = fs::read_to_string(&settings_path)
        .map_err(|e| format!("Failed to read settings file: {}", e))?;

    let settings: AppSettings = serde_json::from_str(&contents)
        .map_err(|e| format!("Failed to parse settings: {}", e))?;

    Ok(settings)
}
