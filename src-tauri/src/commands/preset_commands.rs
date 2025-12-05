use std::path::PathBuf;
use std::fs;
use crate::color_grading::{ColorGradingParams, ColorGradingPreset};

/// Get the path to the presets directory
fn get_presets_dir() -> Result<PathBuf, String> {
    let app_data = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let presets_dir = app_data.join("picasera").join("color_grading_presets");
    
    // Create directory if it doesn't exist
    if !presets_dir.exists() {
        fs::create_dir_all(&presets_dir)
            .map_err(|e| format!("Failed to create presets directory: {}", e))?;
    }
    
    Ok(presets_dir)
}

/// Save a color grading preset
#[tauri::command]
pub fn save_color_grading_preset(
    name: String,
    params: ColorGradingParams,
) -> Result<(), String> {
    // Validate name
    if name.trim().is_empty() {
        return Err("Preset name cannot be empty".to_string());
    }
    
    // Sanitize filename
    let safe_name = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>();
    
    let presets_dir = get_presets_dir()?;
    let preset_path = presets_dir.join(format!("{}.json", safe_name));
    
    // Create preset
    let preset = ColorGradingPreset {
        name: name.clone(),
        params,
        created_at: chrono::Utc::now().timestamp(),
    };
    
    // Serialize to JSON
    let json = serde_json::to_string_pretty(&preset)
        .map_err(|e| format!("Failed to serialize preset: {}", e))?;
    
    // Write to file
    fs::write(&preset_path, json)
        .map_err(|e| format!("Failed to write preset file: {}", e))?;
    
    Ok(())
}

/// Load a color grading preset by name
#[tauri::command]
pub fn load_color_grading_preset(name: String) -> Result<ColorGradingParams, String> {
    let presets_dir = get_presets_dir()?;
    
    // Sanitize filename
    let safe_name = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>();
    
    let preset_path = presets_dir.join(format!("{}.json", safe_name));
    
    if !preset_path.exists() {
        return Err(format!("Preset '{}' not found", name));
    }
    
    // Read file
    let json = fs::read_to_string(&preset_path)
        .map_err(|e| format!("Failed to read preset file: {}", e))?;
    
    // Deserialize
    let preset: ColorGradingPreset = serde_json::from_str(&json)
        .map_err(|e| format!("Failed to parse preset file: {}", e))?;
    
    Ok(preset.params)
}

/// Get all available color grading presets
#[tauri::command]
pub fn get_color_grading_presets() -> Result<Vec<ColorGradingPreset>, String> {
    let presets_dir = get_presets_dir()?;
    
    let mut presets = Vec::new();
    
    // Read all .json files in the presets directory
    let entries = fs::read_dir(&presets_dir)
        .map_err(|e| format!("Failed to read presets directory: {}", e))?;
    
    for entry in entries {
        let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            // Read and parse preset
            if let Ok(json) = fs::read_to_string(&path) {
                if let Ok(preset) = serde_json::from_str::<ColorGradingPreset>(&json) {
                    presets.push(preset);
                }
            }
        }
    }
    
    // Sort by created_at (newest first)
    presets.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    
    Ok(presets)
}

/// Delete a color grading preset
#[tauri::command]
pub fn delete_color_grading_preset(name: String) -> Result<(), String> {
    let presets_dir = get_presets_dir()?;
    
    // Sanitize filename
    let safe_name = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
        .collect::<String>();
    
    let preset_path = presets_dir.join(format!("{}.json", safe_name));
    
    if !preset_path.exists() {
        return Err(format!("Preset '{}' not found", name));
    }
    
    fs::remove_file(&preset_path)
        .map_err(|e| format!("Failed to delete preset: {}", e))?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color_grading::*;
    
    #[test]
    fn test_preset_name_sanitization() {
        let name = "My Preset / Test * 123";
        let safe_name: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' })
            .collect();
        
        assert_eq!(safe_name, "My Preset _ Test _ 123");
    }
}
