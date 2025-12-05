use crate::extension_directory::ExtensionDirectory;
use crate::extension_models::{Extension, ExtensionInput, ExtensionOutput};
use crate::extension_permissions::PermissionChecker;
use crate::extension_process::ExtensionProcess;
use crate::extension_registry::ExtensionRegistry;
use crate::extension_resources::ResourceMonitor;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// Manages extension lifecycle and execution
pub struct ExtensionManager {
    registry: Arc<Mutex<ExtensionRegistry>>,
    running_extensions: Arc<Mutex<HashMap<String, ExtensionProcess>>>,
}

impl ExtensionManager {
    /// Creates a new extension manager
    pub fn new() -> Result<Self, String> {
        let mut registry = ExtensionRegistry::new();
        
        // Setup extensions directory
        let extensions_dir = ExtensionDirectory::setup_extensions_directory()?;
        
        // Discover and load extensions
        registry.discover_extensions(&extensions_dir)?;
        
        Ok(Self {
            registry: Arc::new(Mutex::new(registry)),
            running_extensions: Arc::new(Mutex::new(HashMap::new())),
        })
    }
    
    /// Gets all registered extensions
    pub fn get_extensions(&self) -> Result<Vec<Extension>, String> {
        let registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        Ok(registry.get_extensions().into_iter().cloned().collect())
    }
    
    /// Gets a specific extension by ID
    pub fn get_extension(&self, id: &str) -> Result<Option<Extension>, String> {
        let registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        Ok(registry.get_extension(id).cloned())
    }
    
    /// Executes an extension with the given input
    pub fn execute_extension(
        &self,
        extension_id: &str,
        input: ExtensionInput,
    ) -> Result<ExtensionOutput, String> {
        // Get extension
        let extension = {
            let registry = self.registry.lock()
                .map_err(|e| format!("Failed to lock registry: {}", e))?;
            
            let ext = registry.get_extension(extension_id)
                .ok_or_else(|| format!("Extension '{}' not found", extension_id))?;
            
            if !registry.is_enabled(extension_id) {
                return Err(format!("Extension '{}' is disabled", extension_id));
            }
            
            ext.clone()
        };
        
        // Check permissions
        PermissionChecker::check_read_photos(&extension)?;
        
        // Start extension process
        let mut process = ExtensionProcess::start(&extension.entry_point)?;
        
        // Execute with resource monitoring
        let mut monitor = ResourceMonitor::new();
        
        // Execute the extension
        let result = process.execute(input);
        
        // Check resource usage
        if let Some(pid) = process.is_running().then(|| std::process::id()) {
            if let Err(e) = monitor.check_limits(pid) {
                let _ = process.terminate();
                return Err(format!("Resource limit exceeded: {}", e));
            }
        }
        
        result
    }
    
    /// Enables an extension
    pub fn enable_extension(&self, extension_id: &str) -> Result<(), String> {
        let mut registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        registry.enable_extension(extension_id)
    }
    
    /// Disables an extension
    pub fn disable_extension(&self, extension_id: &str) -> Result<(), String> {
        let mut registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        registry.disable_extension(extension_id)
    }
    
    /// Reloads all extensions from disk
    pub fn reload_extensions(&self) -> Result<(), String> {
        let mut registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        let extensions_dir = ExtensionDirectory::get_extensions_dir()?;
        registry.discover_extensions(&extensions_dir)
    }
    
    /// Gets extensions by UI hook type
    pub fn get_extensions_by_hook_type(&self, hook_type: &str) -> Result<Vec<Extension>, String> {
        let registry = self.registry.lock()
            .map_err(|e| format!("Failed to lock registry: {}", e))?;
        
        Ok(registry.get_extensions_by_hook_type(hook_type)
            .into_iter()
            .cloned()
            .collect())
    }
}

impl Default for ExtensionManager {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            Self {
                registry: Arc::new(Mutex::new(ExtensionRegistry::new())),
                running_extensions: Arc::new(Mutex::new(HashMap::new())),
            }
        })
    }
}
