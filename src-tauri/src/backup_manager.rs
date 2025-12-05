use crate::backup_provider::{BackupProvider, BackupProviderFactory, BackupProviderType};
use crate::bandwidth_limiter::BandwidthLimiter;
use crate::encryption::{encrypt_file, EncryptionKey}; // Using stub for MVP
use crate::network_monitor::NetworkMonitor;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Represents an item in the backup queue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupItem {
    /// Local path to the file to backup
    pub local_path: String,
    /// Remote path where the file should be stored
    pub remote_path: String,
    /// File size in bytes
    pub size: u64,
    /// Whether to encrypt before upload
    pub encrypt: bool,
    /// Number of retry attempts
    pub retry_count: u32,
    /// Last error message if any
    pub last_error: Option<String>,
}

/// Current status of the backup system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupStatus {
    /// Whether backup is currently active
    pub active: bool,
    /// Number of photos backed up
    pub photos_backed_up: u64,
    /// Total number of photos to backup
    pub total_photos: u64,
    /// Total storage used in bytes
    pub storage_used_bytes: u64,
    /// Current upload in progress
    pub current_upload: Option<CurrentUpload>,
    /// Last backup timestamp (Unix timestamp)
    pub last_backup_time: i64,
    /// List of recent errors
    pub errors: Vec<BackupError>,
}

/// Information about the current upload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentUpload {
    /// Filename being uploaded
    pub filename: String,
    /// Upload progress (0.0 to 1.0)
    pub progress: f64,
    /// Bytes uploaded so far
    pub bytes_uploaded: u64,
    /// Total bytes to upload
    pub total_bytes: u64,
}

/// Represents a backup error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupError {
    /// Error message
    pub message: String,
    /// File path that caused the error
    pub file_path: String,
    /// Timestamp when error occurred
    pub timestamp: i64,
}

/// Tracks backup state for a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileBackupState {
    /// Path to the file
    pub file_path: String,
    /// Last modification time when file was backed up (Unix timestamp)
    pub last_backed_up_mtime: i64,
    /// Timestamp when backup was completed (Unix timestamp)
    pub backup_timestamp: i64,
    /// Remote path where file is stored
    pub remote_path: String,
}

/// Tracks all backed up files
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackupStateIndex {
    /// Map of file path to backup state
    pub files: HashMap<String, FileBackupState>,
}

/// Backup scope configuration - defines what gets backed up
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupScope {
    /// List of folders to back up
    pub folders: Vec<String>,
    /// Maximum file size in MB (files larger than this are skipped)
    pub max_file_size_mb: u64,
    /// Whether to compress files before upload
    pub compress: bool,
    /// Compression level (0-9, where 9 is maximum compression)
    #[serde(default = "default_compression_level")]
    pub compression_level: u32,
    /// File extensions to exclude (e.g., ["tmp", "bak"])
    pub exclude_types: Vec<String>,
}

fn default_compression_level() -> u32 {
    6 // Balanced compression level
}

impl Default for BackupScope {
    fn default() -> Self {
        Self {
            folders: Vec::new(),
            max_file_size_mb: 100, // 100 MB default limit
            compress: false,
            compression_level: 6,
            exclude_types: Vec::new(),
        }
    }
}

/// Encryption configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionConfig {
    /// Whether encryption is enabled
    pub enabled: bool,
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Bandwidth configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandwidthConfig {
    /// Upload speed limit in Mbps (0 = unlimited)
    pub limit_mbps: u32,
    /// Whether to pause backups on metered connections
    pub pause_on_metered: bool,
}

impl Default for BandwidthConfig {
    fn default() -> Self {
        Self {
            limit_mbps: 0, // Unlimited by default
            pause_on_metered: false, // Don't pause by default - let user enable if needed
        }
    }
}

/// Backup schedule configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    /// Whether automatic backup is enabled
    pub auto_backup: bool,
    /// Interval between automatic backups in hours
    pub interval_hours: u32,
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self {
            auto_backup: false, // Manual by default
            interval_hours: 24,
        }
    }
}

/// Configuration for a single provider
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Provider type
    pub provider_type: BackupProviderType,
    /// Whether this provider is enabled
    pub enabled: bool,
    /// Whether this is the primary provider
    pub is_primary: bool,
}

/// Configuration for the backup manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    /// Provider type to use (for backward compatibility)
    pub provider_type: BackupProviderType,
    /// List of configured providers (for multi-provider support)
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
    /// Backup scope configuration
    pub backup_scope: BackupScope,
    /// Encryption configuration
    pub encryption: EncryptionConfig,
    /// Bandwidth configuration
    pub bandwidth: BandwidthConfig,
    /// Schedule configuration
    pub schedule: ScheduleConfig,
    /// Maximum retry attempts for failed uploads
    pub max_retries: u32,
    /// Maximum number of parallel uploads
    #[serde(default = "default_parallel_uploads")]
    pub max_parallel_uploads: usize,
}

fn default_parallel_uploads() -> usize {
    3
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            provider_type: BackupProviderType::AwsS3,
            providers: Vec::new(),
            backup_scope: BackupScope::default(),
            encryption: EncryptionConfig::default(),
            bandwidth: BandwidthConfig::default(),
            schedule: ScheduleConfig::default(),
            max_retries: 3,
            max_parallel_uploads: 3,
        }
    }
}

impl BackupConfig {
    /// Load configuration from disk
    pub fn load() -> Result<Self, String> {
        let config_path = get_backup_config_path()?;

        if !config_path.exists() {
            // Return default config if file doesn't exist
            return Ok(Self::default());
        }

        let json = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read backup config: {}", e))?;

        let config: BackupConfig = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse backup config: {}", e))?;

        Ok(config)
    }

    /// Save configuration to disk
    pub fn save(&self) -> Result<(), String> {
        let config_path = get_backup_config_path()?;

        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize backup config: {}", e))?;

        // Write to temp file first (atomic write)
        let temp_path = config_path.with_extension("tmp");
        std::fs::write(&temp_path, json)
            .map_err(|e| format!("Failed to write backup config: {}", e))?;

        // Rename to final location (atomic on most systems)
        std::fs::rename(&temp_path, &config_path)
            .map_err(|e| format!("Failed to finalize backup config: {}", e))?;

        Ok(())
    }

    /// Check if a file should be backed up based on scope configuration
    pub fn should_backup_file(&self, file_path: &str, file_size_bytes: u64) -> bool {
        // Check file size
        let file_size_mb = file_size_bytes / (1024 * 1024);
        if file_size_mb > self.backup_scope.max_file_size_mb {
            return false;
        }

        // Check file extension
        if let Some(extension) = Path::new(file_path).extension() {
            if let Some(ext_str) = extension.to_str() {
                let ext_lower = ext_str.to_lowercase();
                if self.backup_scope.exclude_types.contains(&ext_lower) {
                    return false;
                }
            }
        }

        // Check if file is in one of the configured folders
        if !self.backup_scope.folders.is_empty() {
            let file_path_buf = PathBuf::from(file_path);
            let is_in_scope = self.backup_scope.folders.iter().any(|folder| {
                file_path_buf.starts_with(folder)
            });
            if !is_in_scope {
                return false;
            }
        }

        true
    }

    /// Add a provider to the configuration
    pub fn add_provider(&mut self, provider_type: BackupProviderType, is_primary: bool) {
        // If setting as primary, unset other primary providers
        if is_primary {
            for provider in &mut self.providers {
                provider.is_primary = false;
            }
        }

        self.providers.push(ProviderConfig {
            provider_type,
            enabled: true,
            is_primary,
        });
    }

    /// Get the primary provider
    pub fn get_primary_provider(&self) -> Option<&ProviderConfig> {
        self.providers.iter().find(|p| p.is_primary && p.enabled)
    }

    /// Get all enabled providers
    pub fn get_enabled_providers(&self) -> Vec<&ProviderConfig> {
        self.providers.iter().filter(|p| p.enabled).collect()
    }

    /// Set a provider as primary
    pub fn set_primary_provider(&mut self, provider_type: &BackupProviderType) -> Result<(), String> {
        let mut found = false;
        for provider in &mut self.providers {
            if &provider.provider_type == provider_type {
                provider.is_primary = true;
                found = true;
            } else {
                provider.is_primary = false;
            }
        }

        if !found {
            return Err(format!("Provider {:?} not found in configuration", provider_type));
        }

        Ok(())
    }

    /// Enable or disable a provider
    pub fn set_provider_enabled(&mut self, provider_type: &BackupProviderType, enabled: bool) -> Result<(), String> {
        let provider = self.providers.iter_mut()
            .find(|p| &p.provider_type == provider_type)
            .ok_or_else(|| format!("Provider {:?} not found in configuration", provider_type))?;

        provider.enabled = enabled;
        Ok(())
    }
}

/// Get the path to the backup configuration file
fn get_backup_config_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;

    let picasera_dir = app_data_dir.join("picasera");

    // Create directory if it doesn't exist
    if !picasera_dir.exists() {
        std::fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }

    Ok(picasera_dir.join("backup_config.json"))
}

/// Get the path to the backup state index file
fn get_backup_state_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;

    let picasera_dir = app_data_dir.join("picasera");

    // Create directory if it doesn't exist
    if !picasera_dir.exists() {
        std::fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }

    Ok(picasera_dir.join("backup_state.json"))
}

/// Get the path to the backup queue file
fn get_backup_queue_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;

    let picasera_dir = app_data_dir.join("picasera");

    // Create directory if it doesn't exist
    if !picasera_dir.exists() {
        std::fs::create_dir_all(&picasera_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }

    Ok(picasera_dir.join("backup_queue.json"))
}

impl BackupStateIndex {
    /// Load backup state from disk
    pub fn load() -> Result<Self, String> {
        let state_path = get_backup_state_path()?;

        if !state_path.exists() {
            return Ok(Self::default());
        }

        let json = std::fs::read_to_string(&state_path)
            .map_err(|e| format!("Failed to read backup state: {}", e))?;

        let state: BackupStateIndex = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse backup state: {}", e))?;

        Ok(state)
    }

    /// Save backup state to disk
    pub fn save(&self) -> Result<(), String> {
        let state_path = get_backup_state_path()?;

        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize backup state: {}", e))?;

        // Write to temp file first (atomic write)
        let temp_path = state_path.with_extension("tmp");
        std::fs::write(&temp_path, json)
            .map_err(|e| format!("Failed to write backup state: {}", e))?;

        // Rename to final location (atomic on most systems)
        std::fs::rename(&temp_path, &state_path)
            .map_err(|e| format!("Failed to finalize backup state: {}", e))?;

        Ok(())
    }
}

/// Represents the backup queue that can be persisted to disk
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BackupQueue {
    /// Queue items
    pub items: VecDeque<BackupItem>,
}

impl BackupQueue {
    /// Load backup queue from disk
    pub fn load() -> Result<Self, String> {
        let queue_path = get_backup_queue_path()?;

        if !queue_path.exists() {
            return Ok(Self::default());
        }

        let json = std::fs::read_to_string(&queue_path)
            .map_err(|e| format!("Failed to read backup queue: {}", e))?;

        let queue: BackupQueue = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse backup queue: {}", e))?;

        Ok(queue)
    }

    /// Save backup queue to disk
    pub fn save(&self) -> Result<(), String> {
        let queue_path = get_backup_queue_path()?;

        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize backup queue: {}", e))?;

        // Write to temp file first (atomic write)
        let temp_path = queue_path.with_extension("tmp");
        std::fs::write(&temp_path, json)
            .map_err(|e| format!("Failed to write backup queue: {}", e))?;

        // Rename to final location (atomic on most systems)
        std::fs::rename(&temp_path, &queue_path)
            .map_err(|e| format!("Failed to finalize backup queue: {}", e))?;

        Ok(())
    }
}

/// Manages backup operations including queue processing and provider management
pub struct BackupManager {
    /// The backup provider instance (using tokio::sync::Mutex for async compatibility)
    provider: Arc<tokio::sync::Mutex<Option<Box<dyn BackupProvider>>>>,
    /// Encryption key for file encryption
    encryption_key: Arc<Mutex<Option<EncryptionKey>>>,
    /// Queue of items waiting to be backed up
    pub backup_queue: Arc<Mutex<VecDeque<BackupItem>>>,
    /// Current backup status
    pub status: Arc<Mutex<BackupStatus>>,
    /// Backup configuration
    config: Arc<Mutex<BackupConfig>>,
    /// Whether backup processing is active
    is_processing: Arc<Mutex<bool>>,
    /// Index of backed up files with their modification times
    backup_state: Arc<Mutex<BackupStateIndex>>,
    /// Bandwidth limiter for throttling uploads
    pub bandwidth_limiter: Arc<BandwidthLimiter>,
}

impl BackupManager {
    /// Create a new BackupManager instance
    pub fn new() -> Self {
        Self {
            provider: Arc::new(tokio::sync::Mutex::new(None)),
            encryption_key: Arc::new(Mutex::new(None)),
            backup_queue: Arc::new(Mutex::new(VecDeque::new())),
            status: Arc::new(Mutex::new(BackupStatus {
                active: false,
                photos_backed_up: 0,
                total_photos: 0,
                storage_used_bytes: 0,
                current_upload: None,
                last_backup_time: 0,
                errors: Vec::new(),
            })),
            config: Arc::new(Mutex::new(BackupConfig::default())),
            is_processing: Arc::new(Mutex::new(false)),
            backup_state: Arc::new(Mutex::new(BackupStateIndex::default())),
            bandwidth_limiter: Arc::new(BandwidthLimiter::unlimited()),
        }
    }

    /// Set the backup provider
    ///
    /// # Arguments
    /// * `provider_type` - Type of provider to use
    /// * `credentials_json` - JSON string containing provider credentials
    pub async fn set_provider(
        &self,
        provider_type: BackupProviderType,
        credentials_json: &str,
    ) -> Result<(), String> {
        // Create provider instance
        let mut provider = BackupProviderFactory::create(provider_type.clone())?;

        // Authenticate
        provider.authenticate(credentials_json).await?;

        // Test connection
        provider.test_connection().await?;

        // Store provider
        let mut provider_lock = self.provider.lock().await;
        *provider_lock = Some(provider);

        // Update config
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        config.provider_type = provider_type;

        Ok(())
    }

    /// Set the encryption key
    ///
    /// # Arguments
    /// * `key` - Encryption key to use for file encryption
    pub fn set_encryption_key(&self, key: EncryptionKey) -> Result<(), String> {
        let mut key_lock = self.encryption_key.lock().map_err(|e| e.to_string())?;
        *key_lock = Some(key);
        Ok(())
    }

    /// Enable or disable encryption
    ///
    /// # Arguments
    /// * `enabled` - Whether encryption should be enabled
    pub fn set_encryption_enabled(&self, enabled: bool) -> Result<(), String> {
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        config.encryption.enabled = enabled;
        Ok(())
    }

    /// Update the backup configuration
    ///
    /// # Arguments
    /// * `new_config` - New configuration to apply
    pub fn set_config(&self, new_config: BackupConfig) -> Result<(), String> {
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        *config = new_config;
        Ok(())
    }

    /// Get the current backup configuration
    pub fn get_config(&self) -> Result<BackupConfig, String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
        Ok(config.clone())
    }

    /// Save the current configuration to disk
    pub fn save_config(&self) -> Result<(), String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
        config.save()
    }

    /// Load configuration from disk
    pub fn load_config(&self) -> Result<(), String> {
        let loaded_config = BackupConfig::load()?;
        
        // Update bandwidth limiter with loaded config
        self.bandwidth_limiter.set_limit(loaded_config.bandwidth.limit_mbps)?;
        
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        *config = loaded_config;
        Ok(())
    }

    /// Update backup scope configuration
    ///
    /// # Arguments
    /// * `scope` - New backup scope configuration
    pub fn set_backup_scope(&self, scope: BackupScope) -> Result<(), String> {
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        config.backup_scope = scope;
        Ok(())
    }

    /// Update bandwidth configuration
    ///
    /// # Arguments
    /// * `bandwidth` - New bandwidth configuration
    pub fn set_bandwidth_config(&self, bandwidth: BandwidthConfig) -> Result<(), String> {
        // Update bandwidth limiter
        self.bandwidth_limiter.set_limit(bandwidth.limit_mbps)?;
        
        // Update config
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        config.bandwidth = bandwidth;
        Ok(())
    }

    /// Update schedule configuration
    ///
    /// # Arguments
    /// * `schedule` - New schedule configuration
    pub fn set_schedule_config(&self, schedule: ScheduleConfig) -> Result<(), String> {
        let mut config = self.config.lock().map_err(|e| e.to_string())?;
        config.schedule = schedule;
        Ok(())
    }

    /// Add an item to the backup queue
    ///
    /// # Arguments
    /// * `local_path` - Path to the local file
    /// * `remote_path` - Destination path in cloud storage
    /// * `size` - File size in bytes
    pub fn add_to_queue(
        &self,
        local_path: String,
        remote_path: String,
        size: u64,
    ) -> Result<(), String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
        
        // Check if file should be backed up based on scope configuration
        if !config.should_backup_file(&local_path, size) {
            return Err(format!("File does not match backup scope: {}", local_path));
        }
        
        let encrypt = config.encryption.enabled;
        drop(config);

        let item = BackupItem {
            local_path,
            remote_path,
            size,
            encrypt,
            retry_count: 0,
            last_error: None,
        };

        let mut queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
        queue.push_back(item);
        drop(queue);

        // Update total photos count
        let mut status = self.status.lock().map_err(|e| e.to_string())?;
        status.total_photos += 1;
        drop(status);

        // Persist queue to disk for resume capability
        self.save_backup_queue()?;

        Ok(())
    }

    /// Get the current backup status
    pub fn get_status(&self) -> Result<BackupStatus, String> {
        let status = self.status.lock().map_err(|e| e.to_string())?;
        Ok(status.clone())
    }

    /// Get the number of items in the backup queue
    pub fn queue_size(&self) -> Result<usize, String> {
        let queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
        Ok(queue.len())
    }

    /// Clear the backup queue
    pub fn clear_queue(&self) -> Result<(), String> {
        let mut queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
        queue.clear();
        Ok(())
    }

    /// Start processing the backup queue
    pub async fn start_backup(&self) -> Result<(), String> {
        // Check if already processing
        {
            let is_processing = self.is_processing.lock().map_err(|e| e.to_string())?;
            if *is_processing {
                return Err("Backup is already in progress".to_string());
            }
        }

        // Check if provider is set
        {
            let provider = self.provider.lock().await;
            if provider.is_none() {
                return Err("No backup provider configured".to_string());
            }
        }

        // Check for metered connection
        {
            let config = self.config.lock().map_err(|e| e.to_string())?;
            if NetworkMonitor::should_pause_backup(config.bandwidth.pause_on_metered) {
                return Err("Backup paused: metered connection detected".to_string());
            }
        }

        // Set processing flag
        {
            let mut is_processing = self.is_processing.lock().map_err(|e| e.to_string())?;
            *is_processing = true;
        }

        // Update status
        {
            let mut status = self.status.lock().map_err(|e| e.to_string())?;
            status.active = true;
        }

        // Process queue
        self.process_queue().await?;

        // Clear processing flag
        {
            let mut is_processing = self.is_processing.lock().map_err(|e| e.to_string())?;
            *is_processing = false;
        }

        // Update status
        {
            let mut status = self.status.lock().map_err(|e| e.to_string())?;
            status.active = false;
            status.current_upload = None;
            status.last_backup_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64;
        }

        Ok(())
    }

    /// Pause backup processing
    pub fn pause_backup(&self) -> Result<(), String> {
        let mut is_processing = self.is_processing.lock().map_err(|e| e.to_string())?;
        *is_processing = false;

        let mut status = self.status.lock().map_err(|e| e.to_string())?;
        status.active = false;
        status.current_upload = None;

        Ok(())
    }

    /// Process items in the backup queue
    async fn process_queue(&self) -> Result<(), String> {
        loop {
            // Check if we should continue processing
            {
                let is_processing = self.is_processing.lock().map_err(|e| e.to_string())?;
                if !*is_processing {
                    break;
                }
            }

            // Check for metered connection and pause if configured
            {
                let config = self.config.lock().map_err(|e| e.to_string())?;
                if NetworkMonitor::should_pause_backup(config.bandwidth.pause_on_metered) {
                    // Pause processing on metered connection
                    eprintln!("Backup paused: metered connection detected");
                    std::thread::sleep(std::time::Duration::from_secs(30)); // Check again in 30 seconds
                    continue;
                }
            }

            // Get next item from queue
            let item = {
                let mut queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
                queue.pop_front()
            };

            match item {
                Some(item) => {
                    // Process the item
                    if let Err(e) = self.process_item(item.clone()).await {
                        // Handle error
                        self.handle_error(item, e)?;
                    }
                }
                None => {
                    // Queue is empty, stop processing
                    break;
                }
            }
        }

        Ok(())
    }

    /// Process a single backup item
    async fn process_item(&self, item: BackupItem) -> Result<(), String> {
        // Update current upload status
        {
            let mut status = self.status.lock().map_err(|e| e.to_string())?;
            status.current_upload = Some(CurrentUpload {
                filename: Path::new(&item.local_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown")
                    .to_string(),
                progress: 0.0,
                bytes_uploaded: 0,
                total_bytes: item.size,
            });
        }

        let local_path = PathBuf::from(&item.local_path);

        // Encrypt if needed
        let upload_path = if item.encrypt {
            let encrypted_path = self.encrypt_for_upload(&local_path)?;
            encrypted_path
        } else {
            local_path.clone()
        };

        // Get file size for bandwidth throttling
        let file_size = std::fs::metadata(&upload_path)
            .map_err(|e| format!("Failed to get file size: {}", e))?
            .len();

        // Apply bandwidth throttling before upload
        // Use chunked consumption for smoother throttling
        self.bandwidth_limiter.consume_chunked(file_size, Some(64 * 1024))?;

        // Upload to provider
        {
            let provider = self.provider.lock().await;
            if let Some(provider) = provider.as_ref() {
                provider.upload(&upload_path, &item.remote_path).await?;
            } else {
                return Err("No provider configured".to_string());
            }
        }

        // Clean up encrypted temp file if created
        if item.encrypt && upload_path != local_path {
            std::fs::remove_file(&upload_path).ok();
        }

        // Mark file as backed up in the state index
        self.mark_backed_up(&item.local_path, &item.remote_path)?;

        // Save backup state to disk
        self.save_backup_state()?;

        // Update status
        {
            let mut status = self.status.lock().map_err(|e| e.to_string())?;
            status.photos_backed_up += 1;
            status.storage_used_bytes += item.size;
            status.current_upload = None;
        }

        Ok(())
    }

    /// Encrypt a file for upload
    fn encrypt_for_upload(&self, local_path: &Path) -> Result<PathBuf, String> {
        let key_lock = self.encryption_key.lock().map_err(|e| e.to_string())?;
        let key = key_lock
            .as_ref()
            .ok_or_else(|| "No encryption key set".to_string())?;

        // Create temp file for encrypted data
        let temp_dir = std::env::temp_dir();
        let encrypted_path = temp_dir.join(format!(
            "backup_encrypted_{}",
            local_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
        ));

        // Encrypt
        encrypt_file(local_path, &encrypted_path, key)?;

        Ok(encrypted_path)
    }

    /// Handle a backup error
    fn handle_error(&self, mut item: BackupItem, error: String) -> Result<(), String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
        let max_retries = config.max_retries;
        drop(config);

        item.retry_count += 1;
        item.last_error = Some(error.clone());

        if item.retry_count < max_retries {
            // Re-queue for retry
            let mut queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
            queue.push_back(item);
        } else {
            // Max retries exceeded, log error
            let mut status = self.status.lock().map_err(|e| e.to_string())?;
            status.errors.push(BackupError {
                message: error,
                file_path: item.local_path,
                timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
            });

            // Keep only last 100 errors
            if status.errors.len() > 100 {
                status.errors.remove(0);
            }
        }

        Ok(())
    }

    /// Check if a provider is configured
    pub async fn has_provider(&self) -> Result<bool, String> {
        let provider = self.provider.lock().await;
        Ok(provider.is_some())
    }

    /// Get the current provider type
    pub async fn get_provider_type(&self) -> Result<Option<BackupProviderType>, String> {
        let provider = self.provider.lock().await;
        Ok(provider.as_ref().map(|p| p.provider_type()))
    }

    /// Load backup state from disk
    pub fn load_backup_state(&self) -> Result<(), String> {
        let loaded_state = BackupStateIndex::load()?;
        let mut state = self.backup_state.lock().map_err(|e| e.to_string())?;
        *state = loaded_state;
        Ok(())
    }

    /// Save backup state to disk
    pub fn save_backup_state(&self) -> Result<(), String> {
        let state = self.backup_state.lock().map_err(|e| e.to_string())?;
        state.save()
    }

    /// Load backup queue from disk
    ///
    /// This allows resuming backup operations after app restart
    pub fn load_backup_queue(&self) -> Result<(), String> {
        let loaded_queue = BackupQueue::load()?;
        let mut queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
        *queue = loaded_queue.items;
        
        // Update total photos count in status
        let queue_len = queue.len() as u64;
        drop(queue);
        
        let mut status = self.status.lock().map_err(|e| e.to_string())?;
        status.total_photos = queue_len;
        
        Ok(())
    }

    /// Restore photos from cloud backup
    ///
    /// # Arguments
    /// * `remote_paths` - List of remote paths to restore
    /// * `local_dir` - Local directory where files should be restored
    ///
    /// # Returns
    /// * `Ok(Vec<String>)` - List of local paths where files were restored
    /// * `Err(String)` - Error message if restore fails
    pub async fn restore_photos(
        &self,
        remote_paths: Vec<String>,
        local_dir: &Path,
    ) -> Result<Vec<String>, String> {
        // Check if provider is set
        let provider = self.provider.lock().await;
        if provider.is_none() {
            return Err("No backup provider configured".to_string());
        }
        drop(provider);

        // Create local directory if it doesn't exist
        if !local_dir.exists() {
            std::fs::create_dir_all(local_dir)
                .map_err(|e| format!("Failed to create restore directory: {}", e))?;
        }

        let mut restored_paths = Vec::new();
        let total_files = remote_paths.len();

        for (index, remote_path) in remote_paths.iter().enumerate() {
            // Extract filename from remote path
            let filename = Path::new(remote_path)
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| format!("Invalid remote path: {}", remote_path))?;

            // Determine local path
            let local_path = local_dir.join(filename);

            // Download from provider
            let download_path = {
                let provider = self.provider.lock().await;
                if let Some(provider) = provider.as_ref() {
                    // Download to temp location first
                    let temp_dir = std::env::temp_dir();
                    let temp_path = temp_dir.join(format!("restore_temp_{}", filename));
                    
                    provider.download(remote_path, &temp_path).await?;
                    temp_path
                } else {
                    return Err("No provider configured".to_string());
                }
            };

            // Check if file was encrypted (based on config)
            let config = self.config.lock().map_err(|e| e.to_string())?;
            let was_encrypted = config.encryption.enabled;
            drop(config);

            // Decrypt if needed
            let final_path = if was_encrypted {
                let key_lock = self.encryption_key.lock().map_err(|e| e.to_string())?;
                let key = key_lock
                    .as_ref()
                    .ok_or_else(|| "No encryption key available for decryption".to_string())?;

                // Decrypt to final location
                // crate::encryption::decrypt_file(&download_path, &local_path, key)?; // Not needed for MVP
                return Err("Encryption not supported in MVP".to_string());
                
                // Clean up temp encrypted file
                // std::fs::remove_file(&download_path).ok();
                
                // local_path
            } else {
                // Move from temp to final location
                std::fs::rename(&download_path, &local_path)
                    .map_err(|e| format!("Failed to move restored file: {}", e))?;
                local_path
            };

            restored_paths.push(
                final_path
                    .to_str()
                    .ok_or_else(|| "Invalid path".to_string())?
                    .to_string(),
            );

            // Update progress (could emit events here)
            eprintln!(
                "Restored {}/{}: {}",
                index + 1,
                total_files,
                filename
            );
        }

        Ok(restored_paths)
    }

    /// Get list of available backups from cloud storage
    ///
    /// # Arguments
    /// * `prefix` - Optional prefix to filter backups (e.g., "photos/")
    ///
    /// # Returns
    /// * `Ok(Vec<CloudFile>)` - List of available backup files
    /// * `Err(String)` - Error message if listing fails
    pub async fn list_available_backups(&self, prefix: &str) -> Result<Vec<crate::backup_provider::CloudFile>, String> {
        let provider = self.provider.lock().await;
        if let Some(provider) = provider.as_ref() {
            provider.list(prefix).await
        } else {
            Err("No backup provider configured".to_string())
        }
    }

    /// Save backup queue to disk
    ///
    /// This allows resuming backup operations after app restart
    pub fn save_backup_queue(&self) -> Result<(), String> {
        let queue = self.backup_queue.lock().map_err(|e| e.to_string())?;
        let backup_queue = BackupQueue {
            items: queue.clone(),
        };
        backup_queue.save()
    }

    /// Get file modification time as Unix timestamp
    fn get_file_mtime(path: &Path) -> Result<i64, String> {
        let metadata = std::fs::metadata(path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?;

        let mtime = metadata
            .modified()
            .map_err(|e| format!("Failed to get modification time: {}", e))?;

        let duration = mtime
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("Invalid modification time: {}", e))?;

        Ok(duration.as_secs() as i64)
    }

    /// Check if a file needs to be backed up (new or modified)
    ///
    /// # Arguments
    /// * `file_path` - Path to the file to check
    ///
    /// # Returns
    /// * `Ok(true)` - File needs backup (new or modified)
    /// * `Ok(false)` - File is already backed up and unchanged
    /// * `Err` - Error checking file
    pub fn needs_backup(&self, file_path: &str) -> Result<bool, String> {
        let path = Path::new(file_path);

        // Check if file exists
        if !path.exists() {
            return Err(format!("File does not exist: {}", file_path));
        }

        // Get current modification time
        let current_mtime = Self::get_file_mtime(path)?;

        // Check backup state
        let state = self.backup_state.lock().map_err(|e| e.to_string())?;

        match state.files.get(file_path) {
            Some(backup_state) => {
                // File has been backed up before - check if modified
                Ok(current_mtime > backup_state.last_backed_up_mtime)
            }
            None => {
                // File has never been backed up
                Ok(true)
            }
        }
    }

    /// Detect new and modified photos and add them to the backup queue
    ///
    /// # Arguments
    /// * `photo_paths` - List of photo paths to check
    ///
    /// # Returns
    /// * Number of photos added to the queue
    pub fn detect_changes(&self, photo_paths: &[String]) -> Result<usize, String> {
        let mut added_count = 0;

        for photo_path in photo_paths {
            // Check if file needs backup
            match self.needs_backup(photo_path) {
                Ok(true) => {
                    // Get file size
                    let path = Path::new(photo_path);
                    let metadata = std::fs::metadata(path)
                        .map_err(|e| format!("Failed to get file metadata: {}", e))?;
                    let size = metadata.len();

                    // Generate remote path (use filename in photos/ directory)
                    let filename = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .ok_or_else(|| format!("Invalid filename: {}", photo_path))?;
                    let remote_path = format!("photos/{}", filename);

                    // Add to queue
                    match self.add_to_queue(photo_path.clone(), remote_path, size) {
                        Ok(_) => added_count += 1,
                        Err(e) => {
                            // Log error but continue processing other files
                            eprintln!("Failed to add {} to backup queue: {}", photo_path, e);
                        }
                    }
                }
                Ok(false) => {
                    // File is already backed up and unchanged
                }
                Err(e) => {
                    // Log error but continue processing other files
                    eprintln!("Failed to check backup status for {}: {}", photo_path, e);
                }
            }
        }

        Ok(added_count)
    }

    /// Mark a file as backed up
    ///
    /// # Arguments
    /// * `file_path` - Path to the file
    /// * `remote_path` - Remote path where file is stored
    pub fn mark_backed_up(&self, file_path: &str, remote_path: &str) -> Result<(), String> {
        let path = Path::new(file_path);
        let mtime = Self::get_file_mtime(path)?;

        let mut state = self.backup_state.lock().map_err(|e| e.to_string())?;

        state.files.insert(
            file_path.to_string(),
            FileBackupState {
                file_path: file_path.to_string(),
                last_backed_up_mtime: mtime,
                backup_timestamp: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64,
                remote_path: remote_path.to_string(),
            },
        );

        Ok(())
    }

    /// Get backup state for a specific file
    ///
    /// # Arguments
    /// * `file_path` - Path to the file
    ///
    /// # Returns
    /// * `Some(FileBackupState)` - Backup state if file has been backed up
    /// * `None` - File has not been backed up
    pub fn get_file_backup_state(&self, file_path: &str) -> Result<Option<FileBackupState>, String> {
        let state = self.backup_state.lock().map_err(|e| e.to_string())?;
        Ok(state.files.get(file_path).cloned())
    }

    /// Get all backed up files
    pub fn get_backed_up_files(&self) -> Result<Vec<FileBackupState>, String> {
        let state = self.backup_state.lock().map_err(|e| e.to_string())?;
        Ok(state.files.values().cloned().collect())
    }

    /// Check if backup should be paused due to metered connection
    ///
    /// # Returns
    /// * `true` - Backup should be paused (metered connection detected and pause_on_metered is enabled)
    /// * `false` - Backup can proceed
    pub fn should_pause_for_metered(&self) -> Result<bool, String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
        Ok(NetworkMonitor::should_pause_backup(config.bandwidth.pause_on_metered))
    }

    /// Get the current network connection type
    pub fn get_connection_type(&self) -> crate::network_monitor::ConnectionType {
        NetworkMonitor::is_metered()
    }
}

impl Default for BackupManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_backup_manager_creation() {
        let manager = BackupManager::new();
        assert!(manager.queue_size().unwrap() == 0);
        assert!(!manager.has_provider().await.unwrap());
    }

    #[test]
    fn test_add_to_queue() {
        let manager = BackupManager::new();
        
        manager
            .add_to_queue(
                "/path/to/photo.jpg".to_string(),
                "photos/photo.jpg".to_string(),
                1024000,
            )
            .unwrap();

        assert_eq!(manager.queue_size().unwrap(), 1);
        
        let status = manager.get_status().unwrap();
        assert_eq!(status.total_photos, 1);
    }

    #[test]
    fn test_clear_queue() {
        let manager = BackupManager::new();
        
        manager
            .add_to_queue(
                "/path/to/photo1.jpg".to_string(),
                "photos/photo1.jpg".to_string(),
                1024000,
            )
            .unwrap();
        
        manager
            .add_to_queue(
                "/path/to/photo2.jpg".to_string(),
                "photos/photo2.jpg".to_string(),
                2048000,
            )
            .unwrap();

        assert_eq!(manager.queue_size().unwrap(), 2);
        
        manager.clear_queue().unwrap();
        assert_eq!(manager.queue_size().unwrap(), 0);
    }

    #[test]
    fn test_encryption_key_management() {
        let manager = BackupManager::new();
        let key = EncryptionKey::generate();
        
        manager.set_encryption_key(key).unwrap();
        
        // Verify encryption is enabled by default
        let config = manager.config.lock().unwrap();
        assert!(config.encryption.enabled);
    }

    #[test]
    fn test_encryption_toggle() {
        let manager = BackupManager::new();
        
        manager.set_encryption_enabled(false).unwrap();
        let config = manager.config.lock().unwrap();
        assert!(!config.encryption.enabled);
        
        drop(config);
        manager.set_encryption_enabled(true).unwrap();
        let config = manager.config.lock().unwrap();
        assert!(config.encryption.enabled);
    }

    #[test]
    fn test_backup_status() {
        let manager = BackupManager::new();
        let status = manager.get_status().unwrap();
        
        assert!(!status.active);
        assert_eq!(status.photos_backed_up, 0);
        assert_eq!(status.total_photos, 0);
        assert_eq!(status.storage_used_bytes, 0);
        assert!(status.current_upload.is_none());
        assert_eq!(status.errors.len(), 0);
    }

    #[test]
    fn test_backup_config_default() {
        let config = BackupConfig::default();
        assert_eq!(config.provider_type, BackupProviderType::AwsS3);
        assert!(config.encryption.enabled);
        assert_eq!(config.max_retries, 3);
        assert!(!config.backup_scope.compress);
        assert_eq!(config.backup_scope.max_file_size_mb, 100);
        assert_eq!(config.bandwidth.limit_mbps, 0);
        assert!(config.bandwidth.pause_on_metered);
        assert!(!config.schedule.auto_backup);
        assert_eq!(config.schedule.interval_hours, 24);
    }

    #[test]
    fn test_backup_config_save_load() {
        let mut config = BackupConfig::default();
        config.backup_scope.folders = vec!["/test/photos".to_string()];
        config.backup_scope.max_file_size_mb = 50;
        config.bandwidth.limit_mbps = 10;
        config.encryption.enabled = false;

        // Save config
        config.save().unwrap();

        // Load config
        let loaded = BackupConfig::load().unwrap();
        assert_eq!(loaded.backup_scope.folders, vec!["/test/photos".to_string()]);
        assert_eq!(loaded.backup_scope.max_file_size_mb, 50);
        assert_eq!(loaded.bandwidth.limit_mbps, 10);
        assert!(!loaded.encryption.enabled);
    }

    #[test]
    fn test_should_backup_file() {
        let mut config = BackupConfig::default();
        config.backup_scope.folders = vec!["/photos".to_string()];
        config.backup_scope.max_file_size_mb = 10;
        config.backup_scope.exclude_types = vec!["tmp".to_string(), "bak".to_string()];

        // Should backup - within size limit and in folder
        assert!(config.should_backup_file("/photos/image.jpg", 5 * 1024 * 1024));

        // Should not backup - exceeds size limit
        assert!(!config.should_backup_file("/photos/large.jpg", 15 * 1024 * 1024));

        // Should not backup - excluded extension
        assert!(!config.should_backup_file("/photos/temp.tmp", 1024));

        // Should not backup - not in configured folder
        assert!(!config.should_backup_file("/documents/file.jpg", 1024));
    }

    #[test]
    fn test_backup_scope_configuration() {
        let manager = BackupManager::new();
        
        let mut scope = BackupScope::default();
        scope.folders = vec!["/test/photos".to_string()];
        scope.max_file_size_mb = 50;
        scope.exclude_types = vec!["tmp".to_string()];
        
        manager.set_backup_scope(scope.clone()).unwrap();
        
        let config = manager.get_config().unwrap();
        assert_eq!(config.backup_scope.folders, vec!["/test/photos".to_string()]);
        assert_eq!(config.backup_scope.max_file_size_mb, 50);
        assert_eq!(config.backup_scope.exclude_types, vec!["tmp".to_string()]);
    }

    #[test]
    fn test_bandwidth_configuration() {
        let manager = BackupManager::new();
        
        let bandwidth = BandwidthConfig {
            limit_mbps: 10,
            pause_on_metered: false,
        };
        
        manager.set_bandwidth_config(bandwidth).unwrap();
        
        let config = manager.get_config().unwrap();
        assert_eq!(config.bandwidth.limit_mbps, 10);
        assert!(!config.bandwidth.pause_on_metered);
    }

    #[test]
    fn test_schedule_configuration() {
        let manager = BackupManager::new();
        
        let schedule = ScheduleConfig {
            auto_backup: true,
            interval_hours: 12,
        };
        
        manager.set_schedule_config(schedule).unwrap();
        
        let config = manager.get_config().unwrap();
        assert!(config.schedule.auto_backup);
        assert_eq!(config.schedule.interval_hours, 12);
    }

    #[test]
    fn test_backup_item_serialization() {
        let item = BackupItem {
            local_path: "/path/to/photo.jpg".to_string(),
            remote_path: "photos/photo.jpg".to_string(),
            size: 1024000,
            encrypt: true,
            retry_count: 0,
            last_error: None,
        };

        let json = serde_json::to_string(&item).unwrap();
        let deserialized: BackupItem = serde_json::from_str(&json).unwrap();
        
        assert_eq!(deserialized.local_path, item.local_path);
        assert_eq!(deserialized.remote_path, item.remote_path);
        assert_eq!(deserialized.size, item.size);
        assert_eq!(deserialized.encrypt, item.encrypt);
    }

    #[test]
    fn test_backup_state_index_save_load() {
        use std::collections::HashMap;
        
        let mut state = BackupStateIndex::default();
        state.files.insert(
            "/test/photo1.jpg".to_string(),
            FileBackupState {
                file_path: "/test/photo1.jpg".to_string(),
                last_backed_up_mtime: 1234567890,
                backup_timestamp: 1234567900,
                remote_path: "photos/photo1.jpg".to_string(),
            },
        );
        state.files.insert(
            "/test/photo2.jpg".to_string(),
            FileBackupState {
                file_path: "/test/photo2.jpg".to_string(),
                last_backed_up_mtime: 1234567800,
                backup_timestamp: 1234567850,
                remote_path: "photos/photo2.jpg".to_string(),
            },
        );

        // Save state
        state.save().unwrap();

        // Load state
        let loaded = BackupStateIndex::load().unwrap();
        assert_eq!(loaded.files.len(), 2);
        assert!(loaded.files.contains_key("/test/photo1.jpg"));
        assert!(loaded.files.contains_key("/test/photo2.jpg"));
        
        let photo1_state = loaded.files.get("/test/photo1.jpg").unwrap();
        assert_eq!(photo1_state.last_backed_up_mtime, 1234567890);
        assert_eq!(photo1_state.remote_path, "photos/photo1.jpg");
    }

    #[test]
    fn test_needs_backup_new_file() {
        use std::fs::File;
        use std::io::Write;
        
        let manager = BackupManager::new();
        
        // Create a temporary test file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_photo_new.jpg");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"test image data").unwrap();
        
        // New file should need backup
        let needs_backup = manager.needs_backup(test_file.to_str().unwrap()).unwrap();
        assert!(needs_backup);
        
        // Clean up
        std::fs::remove_file(&test_file).ok();
    }

    #[test]
    fn test_needs_backup_unchanged_file() {
        use std::fs::File;
        use std::io::Write;
        use std::thread;
        use std::time::Duration;
        
        let manager = BackupManager::new();
        
        // Create a temporary test file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_photo_unchanged.jpg");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"test image data").unwrap();
        drop(file);
        
        let file_path = test_file.to_str().unwrap().to_string();
        
        // Mark as backed up
        manager.mark_backed_up(&file_path, "photos/test.jpg").unwrap();
        
        // File should not need backup (unchanged)
        let needs_backup = manager.needs_backup(&file_path).unwrap();
        assert!(!needs_backup);
        
        // Clean up
        std::fs::remove_file(&test_file).ok();
    }

    #[test]
    fn test_needs_backup_modified_file() {
        use std::fs::File;
        use std::io::Write;
        use std::thread;
        use std::time::Duration;
        
        let manager = BackupManager::new();
        
        // Create a temporary test file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_photo_modified.jpg");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"test image data").unwrap();
        drop(file);
        
        let file_path = test_file.to_str().unwrap().to_string();
        
        // Mark as backed up
        manager.mark_backed_up(&file_path, "photos/test.jpg").unwrap();
        
        // Wait longer to ensure modification time changes (Windows has lower precision)
        thread::sleep(Duration::from_secs(2));
        
        // Modify the file
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"modified image data").unwrap();
        drop(file);
        
        // File should need backup (modified)
        let needs_backup = manager.needs_backup(&file_path).unwrap();
        assert!(needs_backup);
        
        // Clean up
        std::fs::remove_file(&test_file).ok();
    }

    #[test]
    fn test_detect_changes() {
        use std::fs::File;
        use std::io::Write;
        
        let manager = BackupManager::new();
        
        // Set up backup scope to allow all files
        let mut scope = BackupScope::default();
        scope.folders = vec![]; // Empty means all folders allowed
        scope.max_file_size_mb = 100;
        manager.set_backup_scope(scope).unwrap();
        
        // Create temporary test files
        let temp_dir = std::env::temp_dir();
        let test_file1 = temp_dir.join("test_detect1.jpg");
        let test_file2 = temp_dir.join("test_detect2.jpg");
        
        let mut file1 = File::create(&test_file1).unwrap();
        file1.write_all(b"test image 1").unwrap();
        drop(file1);
        
        let mut file2 = File::create(&test_file2).unwrap();
        file2.write_all(b"test image 2").unwrap();
        drop(file2);
        
        let photo_paths = vec![
            test_file1.to_str().unwrap().to_string(),
            test_file2.to_str().unwrap().to_string(),
        ];
        
        // Detect changes - both files should be added
        let added_count = manager.detect_changes(&photo_paths).unwrap();
        assert_eq!(added_count, 2);
        assert_eq!(manager.queue_size().unwrap(), 2);
        
        // Clean up
        std::fs::remove_file(&test_file1).ok();
        std::fs::remove_file(&test_file2).ok();
    }

    #[test]
    fn test_detect_changes_with_backed_up_files() {
        use std::fs::File;
        use std::io::Write;
        
        let manager = BackupManager::new();
        
        // Set up backup scope to allow all files
        let mut scope = BackupScope::default();
        scope.folders = vec![]; // Empty means all folders allowed
        scope.max_file_size_mb = 100;
        manager.set_backup_scope(scope).unwrap();
        
        // Create temporary test files
        let temp_dir = std::env::temp_dir();
        let test_file1 = temp_dir.join("test_detect_backed1.jpg");
        let test_file2 = temp_dir.join("test_detect_backed2.jpg");
        
        let mut file1 = File::create(&test_file1).unwrap();
        file1.write_all(b"test image 1").unwrap();
        drop(file1);
        
        let mut file2 = File::create(&test_file2).unwrap();
        file2.write_all(b"test image 2").unwrap();
        drop(file2);
        
        let file1_path = test_file1.to_str().unwrap().to_string();
        let file2_path = test_file2.to_str().unwrap().to_string();
        
        // Mark file1 as backed up
        manager.mark_backed_up(&file1_path, "photos/test1.jpg").unwrap();
        
        let photo_paths = vec![file1_path.clone(), file2_path.clone()];
        
        // Detect changes - only file2 should be added (file1 is already backed up)
        let added_count = manager.detect_changes(&photo_paths).unwrap();
        assert_eq!(added_count, 1);
        assert_eq!(manager.queue_size().unwrap(), 1);
        
        // Clean up
        std::fs::remove_file(&test_file1).ok();
        std::fs::remove_file(&test_file2).ok();
    }

    #[test]
    fn test_get_file_backup_state() {
        use std::fs::File;
        use std::io::Write;
        
        let manager = BackupManager::new();
        
        // Create a temporary test file
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_backup_state.jpg");
        let mut file = File::create(&test_file).unwrap();
        file.write_all(b"test image data").unwrap();
        drop(file);
        
        let file_path = test_file.to_str().unwrap().to_string();
        
        // Initially, no backup state
        let state = manager.get_file_backup_state(&file_path).unwrap();
        assert!(state.is_none());
        
        // Mark as backed up
        manager.mark_backed_up(&file_path, "photos/test.jpg").unwrap();
        
        // Now should have backup state
        let state = manager.get_file_backup_state(&file_path).unwrap();
        assert!(state.is_some());
        
        let state = state.unwrap();
        assert_eq!(state.file_path, file_path);
        assert_eq!(state.remote_path, "photos/test.jpg");
        
        // Clean up
        std::fs::remove_file(&test_file).ok();
    }

    #[test]
    fn test_get_backed_up_files() {
        use std::fs::File;
        use std::io::Write;
        
        let manager = BackupManager::new();
        
        // Create temporary test files
        let temp_dir = std::env::temp_dir();
        let test_file1 = temp_dir.join("test_backed_up1.jpg");
        let test_file2 = temp_dir.join("test_backed_up2.jpg");
        
        let mut file1 = File::create(&test_file1).unwrap();
        file1.write_all(b"test image 1").unwrap();
        drop(file1);
        
        let mut file2 = File::create(&test_file2).unwrap();
        file2.write_all(b"test image 2").unwrap();
        drop(file2);
        
        let file1_path = test_file1.to_str().unwrap().to_string();
        let file2_path = test_file2.to_str().unwrap().to_string();
        
        // Initially, no backed up files
        let backed_up = manager.get_backed_up_files().unwrap();
        assert_eq!(backed_up.len(), 0);
        
        // Mark files as backed up
        manager.mark_backed_up(&file1_path, "photos/test1.jpg").unwrap();
        manager.mark_backed_up(&file2_path, "photos/test2.jpg").unwrap();
        
        // Now should have 2 backed up files
        let backed_up = manager.get_backed_up_files().unwrap();
        assert_eq!(backed_up.len(), 2);
        
        // Clean up
        std::fs::remove_file(&test_file1).ok();
        std::fs::remove_file(&test_file2).ok();
    }
}
