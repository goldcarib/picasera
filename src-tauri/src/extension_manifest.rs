use crate::extension_models::Extension;
use std::fs;
use std::path::{Path, PathBuf};

/// Manifest parser for extensions
pub struct ManifestParser;

impl ManifestParser {
    /// Parses and validates a manifest.json file
    pub fn parse_manifest(manifest_path: &Path) -> Result<Extension, String> {
        if !manifest_path.exists() {
            return Err(format!("Manifest file not found: {:?}", manifest_path));
        }
        
        let manifest_content = fs::read_to_string(manifest_path)
            .map_err(|e| format!("Failed to read manifest file: {}", e))?;
        
        let manifest_data: serde_json::Value = serde_json::from_str(&manifest_content)
            .map_err(|e| format!("Invalid JSON in manifest: {}", e))?;
        
        Self::validate_required_fields(&manifest_data)?;
        Self::validate_permissions(&manifest_data)?;
        Self::validate_ui_hooks(&manifest_data)?;
        
        Extension::from_manifest(&manifest_path.to_path_buf(), manifest_data)
    }
    
    /// Validates that all required fields are present
    fn validate_required_fields(manifest: &serde_json::Value) -> Result<(), String> {
        let required_fields = ["id", "name", "version", "entry_point"];
        
        for field in &required_fields {
            if !manifest.get(field).and_then(|v| v.as_str()).is_some() {
                return Err(format!("Missing required field: '{}'", field));
            }
        }
        
        let id = manifest.get("id").unwrap().as_str().unwrap();
        if !Self::is_valid_extension_id(id) {
            return Err(format!(
                "Invalid extension ID '{}'. Should use reverse domain notation (e.g., com.example.extension)",
                id
            ));
        }
        
        let version = manifest.get("version").unwrap().as_str().unwrap();
        if !Self::is_valid_version(version) {
            return Err(format!(
                "Invalid version '{}'. Should use semantic versioning (e.g., 1.0.0)",
                version
            ));
        }
        
        Ok(())
    }
    
    /// Validates the permissions array
    fn validate_permissions(manifest: &serde_json::Value) -> Result<(), String> {
        if let Some(permissions) = manifest.get("permissions") {
            if let Some(permissions_array) = permissions.as_array() {
                for (i, permission) in permissions_array.iter().enumerate() {
                    if let Some(perm_str) = permission.as_str() {
                        if !Self::is_valid_permission(perm_str) {
                            return Err(format!(
                                "Invalid permission at index {}: '{}'",
                                i, perm_str
                            ));
                        }
                    } else {
                        return Err(format!(
                            "Permission at index {} must be a string",
                            i
                        ));
                    }
                }
            } else {
                return Err("Permissions must be an array".to_string());
            }
        }
        Ok(())
    }
    
    /// Validates the UI hooks array
    fn validate_ui_hooks(manifest: &serde_json::Value) -> Result<(), String> {
        if let Some(ui_hooks) = manifest.get("ui_hooks") {
            if let Some(hooks_array) = ui_hooks.as_array() {
                for (i, hook) in hooks_array.iter().enumerate() {
                    Self::validate_ui_hook(hook, i)?;
                }
            } else {
                return Err("UI hooks must be an array".to_string());
            }
        }
        Ok(())
    }
    
    /// Validates a single UI hook
    fn validate_ui_hook(hook: &serde_json::Value, index: usize) -> Result<(), String> {
        let hook_type = hook
            .get("type")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("UI hook at index {} missing 'type' field", index))?;
        
        let _label = hook
            .get("label")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("UI hook at index {} missing 'label' field", index))?;
        
        match hook_type {
            "menu" | "toolbar" | "context_menu" | "settings_panel" => {}
            _ => {
                return Err(format!(
                    "Invalid UI hook type '{}' at index {}. Must be one of: menu, toolbar, context_menu, settings_panel",
                    hook_type, index
                ));
            }
        }
        
        if let Some(selection) = hook.get("selection").and_then(|v| v.as_str()) {
            match selection {
                "none" | "single" | "multiple" => {}
                _ => {
                    return Err(format!(
                        "Invalid selection type '{}' at index {}. Must be one of: none, single, multiple",
                        selection, index
                    ));
                }
            }
        }
        
        Ok(())
    }
    
    /// Validates extension ID format
    fn is_valid_extension_id(id: &str) -> bool {
        let parts: Vec<&str> = id.split('.').collect();
        if parts.len() < 3 {
            return false;
        }
        
        for part in parts {
            if part.is_empty() || !part.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                return false;
            }
        }
        
        true
    }
    
    /// Validates semantic version format
    fn is_valid_version(version: &str) -> bool {
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() != 3 {
            return false;
        }
        
        for part in parts {
            if part.parse::<u32>().is_err() {
                return false;
            }
        }
        
        true
    }
    
    /// Validates permission string
    fn is_valid_permission(permission: &str) -> bool {
        match permission {
            "read_photos" | "write_photos" | "read_metadata" | "write_metadata" 
            | "create_photos" | "delete_photos" | "network_access" => true,
            _ if permission.starts_with("file_system_access:") => {
                permission.len() > "file_system_access:".len()
            }
            _ => false,
        }
    }
    
    /// Discovers all manifest files in a directory
    pub fn discover_manifests(extensions_dir: &Path) -> Result<Vec<PathBuf>, String> {
        if !extensions_dir.exists() {
            return Ok(Vec::new());
        }
        
        let mut manifests = Vec::new();
        
        let entries = fs::read_dir(extensions_dir)
            .map_err(|e| format!("Failed to read extensions directory: {}", e))?;
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();
            
            if path.is_dir() {
                let manifest_path = path.join("manifest.json");
                if manifest_path.exists() {
                    manifests.push(manifest_path);
                }
            }
        }
        
        Ok(manifests)
    }
}
