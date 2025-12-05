use crate::extension_models::{Extension, Permission};
use std::path::Path;

/// Permission checker for extensions
pub struct PermissionChecker;

impl PermissionChecker {
    /// Checks if an extension has a specific permission
    pub fn has_permission(extension: &Extension, permission: &Permission) -> bool {
        extension.permissions.iter().any(|p| Self::matches_permission(p, permission))
    }
    
    /// Checks if two permissions match
    fn matches_permission(granted: &Permission, requested: &Permission) -> bool {
        match (granted, requested) {
            (Permission::ReadPhotos, Permission::ReadPhotos) => true,
            (Permission::WritePhotos, Permission::WritePhotos) => true,
            (Permission::ReadMetadata, Permission::ReadMetadata) => true,
            (Permission::WriteMetadata, Permission::WriteMetadata) => true,
            (Permission::CreatePhotos, Permission::CreatePhotos) => true,
            (Permission::DeletePhotos, Permission::DeletePhotos) => true,
            (Permission::NetworkAccess, Permission::NetworkAccess) => true,
            (Permission::FileSystemAccess(granted_path), Permission::FileSystemAccess(requested_path)) => {
                requested_path.starts_with(granted_path)
            }
            _ => false,
        }
    }
    
    /// Validates file access permission
    pub fn check_file_access(extension: &Extension, path: &Path) -> Result<(), String> {
        for permission in &extension.permissions {
            if let Permission::FileSystemAccess(allowed_path) = permission {
                if path.starts_with(allowed_path) {
                    return Ok(());
                }
            }
        }
        
        Err(format!(
            "Extension '{}' does not have permission to access: {:?}",
            extension.name, path
        ))
    }
    
    /// Validates network access permission
    pub fn check_network_access(extension: &Extension) -> Result<(), String> {
        if Self::has_permission(extension, &Permission::NetworkAccess) {
            Ok(())
        } else {
            Err(format!(
                "Extension '{}' does not have network access permission",
                extension.name
            ))
        }
    }
    
    /// Validates photo read permission
    pub fn check_read_photos(extension: &Extension) -> Result<(), String> {
        if Self::has_permission(extension, &Permission::ReadPhotos) {
            Ok(())
        } else {
            Err(format!(
                "Extension '{}' does not have permission to read photos",
                extension.name
            ))
        }
    }
    
    /// Validates photo write permission
    pub fn check_write_photos(extension: &Extension) -> Result<(), String> {
        if Self::has_permission(extension, &Permission::WritePhotos) {
            Ok(())
        } else {
            Err(format!(
                "Extension '{}' does not have permission to write photos",
                extension.name
            ))
        }
    }
    
    /// Validates photo creation permission
    pub fn check_create_photos(extension: &Extension) -> Result<(), String> {
        if Self::has_permission(extension, &Permission::CreatePhotos) {
            Ok(())
        } else {
            Err(format!(
                "Extension '{}' does not have permission to create photos",
                extension.name
            ))
        }
    }
    
    /// Validates photo deletion permission
    pub fn check_delete_photos(extension: &Extension) -> Result<(), String> {
        if Self::has_permission(extension, &Permission::DeletePhotos) {
            Ok(())
        } else {
            Err(format!(
                "Extension '{}' does not have permission to delete photos",
                extension.name
            ))
        }
    }
}
