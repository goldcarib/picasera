use crate::extension_manager::ExtensionManager;
use crate::extension_models::{Extension, ExtensionInput, ExtensionOutput};
use std::sync::Mutex;
use tauri::State;

/// State for the extension manager
pub struct ExtensionManagerState(pub Mutex<Option<ExtensionManager>>);

/// Initializes the extension manager
#[tauri::command]
pub fn init_extension_manager(state: State<ExtensionManagerState>) -> Result<(), String> {
    let manager = ExtensionManager::new()?;
    let mut state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    *state_guard = Some(manager);
    Ok(())
}

/// Gets all registered extensions
#[tauri::command]
pub fn get_extensions(state: State<ExtensionManagerState>) -> Result<Vec<Extension>, String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    manager.get_extensions()
}

/// Gets a specific extension by ID
#[tauri::command]
pub fn get_extension(
    extension_id: String,
    state: State<ExtensionManagerState>,
) -> Result<Option<Extension>, String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    manager.get_extension(&extension_id)
}

/// Executes an extension with the given input
#[tauri::command]
pub fn execute_extension(
    extension_id: String,
    input: ExtensionInput,
    state: State<ExtensionManagerState>,
) -> Result<ExtensionOutput, String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    manager.execute_extension(&extension_id, input)
}

/// Enables an extension
#[tauri::command]
pub fn set_extension_enabled(
    extension_id: String,
    enabled: bool,
    state: State<ExtensionManagerState>,
) -> Result<(), String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    if enabled {
        manager.enable_extension(&extension_id)
    } else {
        manager.disable_extension(&extension_id)
    }
}

/// Gets the settings schema for an extension
#[tauri::command]
pub fn get_extension_settings_schema(
    extension_id: String,
    state: State<ExtensionManagerState>,
) -> Result<Option<String>, String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    let extension = manager.get_extension(&extension_id)?
        .ok_or_else(|| format!("Extension '{}' not found", extension_id))?;
    
    if let Some(schema_path) = extension.settings_schema {
        let schema_content = std::fs::read_to_string(&schema_path)
            .map_err(|e| format!("Failed to read settings schema: {}", e))?;
        Ok(Some(schema_content))
    } else {
        Ok(None)
    }
}

/// Saves extension settings
#[tauri::command]
pub fn save_extension_settings(
    extension_id: String,
    settings: serde_json::Value,
) -> Result<(), String> {
    use crate::database::Database;
    
    let db = Database::new()
        .map_err(|e| format!("Failed to open database: {}", e))?;
    
    db.save_extension_settings(&extension_id, settings)
        .map_err(|e| format!("Failed to save settings: {}", e))
}

/// Loads extension settings
#[tauri::command]
pub fn load_extension_settings(
    extension_id: String,
) -> Result<Option<serde_json::Value>, String> {
    use crate::database::Database;
    
    let db = Database::new()
        .map_err(|e| format!("Failed to open database: {}", e))?;
    
    db.load_extension_settings(&extension_id)
        .map_err(|e| format!("Failed to load settings: {}", e))
}

/// Reloads all extensions from disk
#[tauri::command]
pub fn reload_extensions(state: State<ExtensionManagerState>) -> Result<(), String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    manager.reload_extensions()
}

/// Gets extensions by UI hook type
#[tauri::command]
pub fn get_extensions_by_hook_type(
    hook_type: String,
    state: State<ExtensionManagerState>,
) -> Result<Vec<Extension>, String> {
    let state_guard = state.0.lock()
        .map_err(|e| format!("Failed to lock state: {}", e))?;
    
    let manager = state_guard.as_ref()
        .ok_or("Extension manager not initialized")?;
    
    manager.get_extensions_by_hook_type(&hook_type)
}
