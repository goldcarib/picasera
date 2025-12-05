use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents an extension/plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry_point: PathBuf,
    pub min_app_version: String,
    pub permissions: Vec<Permission>,
    pub ui_hooks: Vec<UiHook>,
    pub settings_schema: Option<PathBuf>,
    pub is_builtin: bool,
    pub is_enabled: bool,
}

/// Permission types for extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Permission {
    ReadPhotos,
    WritePhotos,
    ReadMetadata,
    WriteMetadata,
    CreatePhotos,
    DeletePhotos,
    NetworkAccess,
    FileSystemAccess(PathBuf),
}

/// UI integration points for extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiHook {
    #[serde(rename = "type", alias = "hook_type")]
    pub hook_type: UiHookType,
    pub location: Option<String>,
    pub label: String,
    pub icon: Option<String>,
    pub selection: Option<SelectionType>,
}

/// Types of UI hooks
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiHookType {
    Menu,
    Toolbar,
    ContextMenu,
    SettingsPanel,
}

/// Selection requirements for UI hooks
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SelectionType {
    None,
    Single,
    Multiple,
}

/// Input data passed to extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInput {
    pub photos: Vec<PhotoInfo>,
    pub settings: serde_json::Value,
    pub output_dir: Option<PathBuf>,
}

/// Photo information for extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoInfo {
    pub path: String,
    pub metadata: PhotoMetadata,
}

/// Photo metadata for extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoMetadata {
    pub width: u32,
    pub height: u32,
    pub date_created: i64,
    pub exif: Option<serde_json::Value>,
}

/// Output from extension execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionOutput {
    pub success: bool,
    pub message: Option<String>,
    pub created_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub data: Option<serde_json::Value>,
}

/// JSON-RPC request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub params: serde_json::Value,
    pub id: u64,
}

/// JSON-RPC response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<JsonRpcError>,
    pub id: u64,
}

/// JSON-RPC error structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

impl Extension {
    /// Creates a new extension from manifest data
    pub fn from_manifest(
        manifest_path: &PathBuf,
        manifest_data: serde_json::Value,
    ) -> Result<Self, String> {
        let id = manifest_data
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'id' field")?
            .to_string();
        
        let name = manifest_data
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'name' field")?
            .to_string();
        
        let version = manifest_data
            .get("version")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'version' field")?
            .to_string();
        
        let description = manifest_data
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        
        let author = manifest_data
            .get("author")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string();
        
        let entry_point_str = manifest_data
            .get("entry_point")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'entry_point' field")?;
        
        let extension_dir = manifest_path
            .parent()
            .ok_or("Invalid manifest path")?;
        let entry_point = extension_dir.join(entry_point_str);
        
        let min_app_version = manifest_data
            .get("min_app_version")
            .and_then(|v| v.as_str())
            .unwrap_or("0.1.0")
            .to_string();
        
        let permissions = manifest_data
            .get("permissions")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| Permission::from_str(p.as_str()?))
                    .collect()
            })
            .unwrap_or_default();
        
        let ui_hooks = manifest_data
            .get("ui_hooks")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|h| UiHook::from_json(h).ok())
                    .collect()
            })
            .unwrap_or_default();
        
        let settings_schema = manifest_data
            .get("settings_schema")
            .and_then(|v| v.as_str())
            .map(|s| extension_dir.join(s));
        
        let is_builtin = manifest_data
            .get("is_builtin")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        
        Ok(Extension {
            id,
            name,
            version,
            description,
            author,
            entry_point,
            min_app_version,
            permissions,
            ui_hooks,
            settings_schema,
            is_builtin,
            is_enabled: true,
        })
    }
}

impl Permission {
    /// Creates a permission from string representation
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "read_photos" => Some(Permission::ReadPhotos),
            "write_photos" => Some(Permission::WritePhotos),
            "read_metadata" => Some(Permission::ReadMetadata),
            "write_metadata" => Some(Permission::WriteMetadata),
            "create_photos" => Some(Permission::CreatePhotos),
            "delete_photos" => Some(Permission::DeletePhotos),
            "network_access" => Some(Permission::NetworkAccess),
            _ if s.starts_with("file_system_access:") => {
                let path = s.strip_prefix("file_system_access:")?;
                Some(Permission::FileSystemAccess(PathBuf::from(path)))
            }
            _ => None,
        }
    }
}

impl UiHook {
    /// Creates a UI hook from JSON data
    pub fn from_json(json: &serde_json::Value) -> Result<Self, String> {
        // Try to deserialize directly using serde first
        // This ensures consistent serialization/deserialization
        let mut hook_json = json.clone();
        
        // If the JSON has "type" instead of "hook_type", rename it
        if let Some(obj) = hook_json.as_object_mut() {
            if let Some(type_value) = obj.remove("type") {
                obj.insert("hook_type".to_string(), type_value);
            }
        }
        
        serde_json::from_value(hook_json)
            .map_err(|e| format!("Failed to parse UI hook: {}", e))
    }
}
