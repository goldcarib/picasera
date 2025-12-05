use crate::extension_manifest::ManifestParser;
use crate::extension_models::Extension;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Registry for managing extensions
pub struct ExtensionRegistry {
    extensions: HashMap<String, Extension>,
    enabled_extensions: HashSet<String>,
}

impl ExtensionRegistry {
    /// Creates a new extension registry
    pub fn new() -> Self {
        Self {
            extensions: HashMap::new(),
            enabled_extensions: HashSet::new(),
        }
    }
    
    /// Scans extension directory and loads all valid extensions
    pub fn discover_extensions(&mut self, extensions_dir: &Path) -> Result<(), String> {
        self.extensions.clear();
        self.enabled_extensions.clear();
        
        let manifest_paths = ManifestParser::discover_manifests(extensions_dir)?;
        
        for manifest_path in manifest_paths {
            match ManifestParser::parse_manifest(&manifest_path) {
                Ok(extension) => {
                    if extension.entry_point.exists() {
                        let _ = self.register_extension(extension);
                    }
                }
                Err(_) => continue,
            }
        }
        
        Ok(())
    }
    
    /// Validates and registers an extension
    pub fn register_extension(&mut self, extension: Extension) -> Result<(), String> {
        if self.extensions.contains_key(&extension.id) {
            return Err(format!("Extension with ID '{}' already registered", extension.id));
        }
        
        let extension_id = extension.id.clone();
        let is_enabled = extension.is_enabled;
        
        self.extensions.insert(extension_id.clone(), extension);
        
        if is_enabled {
            self.enabled_extensions.insert(extension_id);
        }
        
        Ok(())
    }
    
    /// Gets all registered extensions
    pub fn get_extensions(&self) -> Vec<&Extension> {
        self.extensions.values().collect()
    }
    
    /// Gets a specific extension by ID
    pub fn get_extension(&self, id: &str) -> Option<&Extension> {
        self.extensions.get(id)
    }
    
    /// Gets all enabled extensions
    pub fn get_enabled_extensions(&self) -> Vec<&Extension> {
        self.extensions
            .values()
            .filter(|ext| self.enabled_extensions.contains(&ext.id))
            .collect()
    }
    
    /// Checks if an extension is enabled
    pub fn is_enabled(&self, id: &str) -> bool {
        self.enabled_extensions.contains(id)
    }
    
    /// Enables an extension
    pub fn enable_extension(&mut self, id: &str) -> Result<(), String> {
        if !self.extensions.contains_key(id) {
            return Err(format!("Extension '{}' not found", id));
        }
        
        self.enabled_extensions.insert(id.to_string());
        
        if let Some(extension) = self.extensions.get_mut(id) {
            extension.is_enabled = true;
        }
        
        Ok(())
    }
    
    /// Disables an extension
    pub fn disable_extension(&mut self, id: &str) -> Result<(), String> {
        if !self.extensions.contains_key(id) {
            return Err(format!("Extension '{}' not found", id));
        }
        
        self.enabled_extensions.remove(id);
        
        if let Some(extension) = self.extensions.get_mut(id) {
            extension.is_enabled = false;
        }
        
        Ok(())
    }
    
    /// Gets extensions by UI hook type
    pub fn get_extensions_by_hook_type(&self, hook_type: &str) -> Vec<&Extension> {
        self.get_enabled_extensions()
            .into_iter()
            .filter(|ext| {
                ext.ui_hooks.iter().any(|hook| {
                    match hook_type {
                        "menu" => matches!(hook.hook_type, crate::extension_models::UiHookType::Menu),
                        "toolbar" => matches!(hook.hook_type, crate::extension_models::UiHookType::Toolbar),
                        "context_menu" => matches!(hook.hook_type, crate::extension_models::UiHookType::ContextMenu),
                        "settings_panel" => matches!(hook.hook_type, crate::extension_models::UiHookType::SettingsPanel),
                        _ => false,
                    }
                })
            })
            .collect()
    }
    
    /// Gets the count of registered extensions
    pub fn extension_count(&self) -> usize {
        self.extensions.len()
    }
    
    /// Gets the count of enabled extensions
    pub fn enabled_count(&self) -> usize {
        self.enabled_extensions.len()
    }
}

impl Default for ExtensionRegistry {
    fn default() -> Self {
        Self::new()
    }
}
