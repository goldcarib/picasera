use std::fs;
use std::path::{Path, PathBuf};

/// Manages the extension directory structure
pub struct ExtensionDirectory;

impl ExtensionDirectory {
    /// Gets the path to the extensions directory
    pub fn get_extensions_dir() -> Result<PathBuf, String> {
        let app_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        
        let extensions_dir = app_dir.join("picasera").join("extensions");
        Ok(extensions_dir)
    }
    
    /// Ensures the extensions directory exists and is set up correctly
    pub fn setup_extensions_directory() -> Result<PathBuf, String> {
        let extensions_dir = Self::get_extensions_dir()?;
        
        if !extensions_dir.exists() {
            fs::create_dir_all(&extensions_dir)
                .map_err(|e| format!("Failed to create extensions directory: {}", e))?;
        }
        
        // Skip placeholder creation - real extensions are installed via install-extensions script
        // Self::setup_builtin_extensions(&extensions_dir)?;
        
        Ok(extensions_dir)
    }
    
    /// Sets up built-in extensions by creating placeholder directories
    fn setup_builtin_extensions(extensions_dir: &Path) -> Result<(), String> {
        let builtin_extensions = [
            ("duplicate-finder", "Duplicate Finder", "Find near-duplicate photos using perceptual hashing"),
            ("batch-converter", "Batch Converter", "Convert photos to different formats"),
            ("photo-collage", "Photo Collage", "Create printable photo collages"),
        ];
        
        for (id, name, description) in &builtin_extensions {
            let extension_dir = extensions_dir.join(format!("com.picasera.{}", id));
            
            if extension_dir.exists() {
                continue;
            }
            
            fs::create_dir_all(&extension_dir)
                .map_err(|e| format!("Failed to create extension directory for {}: {}", id, e))?;
            
            let manifest = serde_json::json!({
                "id": format!("com.picasera.{}", id),
                "name": name,
                "version": "1.0.0",
                "description": description,
                "author": "Picasera Team",
                "entry_point": format!("extension{}", if cfg!(windows) { ".exe" } else { "" }),
                "min_app_version": "0.1.0",
                "permissions": ["read_photos", "read_metadata"],
                "ui_hooks": [{
                    "type": "menu",
                    "location": "tools",
                    "label": format!("{}...", name)
                }],
                "is_builtin": true
            });
            
            let manifest_path = extension_dir.join("manifest.json");
            fs::write(&manifest_path, serde_json::to_string_pretty(&manifest).unwrap())
                .map_err(|e| format!("Failed to write manifest for {}: {}", id, e))?;
            
            let executable_name = format!("extension{}", if cfg!(windows) { ".exe" } else { "" });
            let executable_path = extension_dir.join(&executable_name);
            
            let placeholder_content = if cfg!(windows) {
                "@echo off\necho Extension not yet implemented\npause\n"
            } else {
                "#!/bin/bash\necho \"Extension not yet implemented\"\nread -p \"Press enter to continue...\"\n"
            };
            
            fs::write(&executable_path, placeholder_content)
                .map_err(|e| format!("Failed to write executable for {}: {}", id, e))?;
            
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&executable_path)
                    .map_err(|e| format!("Failed to get permissions for {}: {}", id, e))?
                    .permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&executable_path, perms)
                    .map_err(|e| format!("Failed to set permissions for {}: {}", id, e))?;
            }
        }
        
        Ok(())
    }
    
    /// Validates that the extensions directory is properly set up
    pub fn validate_extensions_directory() -> Result<(), String> {
        let extensions_dir = Self::get_extensions_dir()?;
        
        if !extensions_dir.exists() {
            return Err("Extensions directory does not exist".to_string());
        }
        
        if !extensions_dir.is_dir() {
            return Err("Extensions path is not a directory".to_string());
        }
        
        match fs::read_dir(&extensions_dir) {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("Extensions directory is not readable: {}", e)),
        }
    }
}
