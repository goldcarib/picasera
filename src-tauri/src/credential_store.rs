use keyring::{Entry, Error as KeyringError};
use serde::{Deserialize, Serialize};

/// Represents different types of cloud providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProviderType {
    AwsS3,
    GoogleDrive,
    Dropbox,
    Ssh,
    Ftp,
}

impl ProviderType {
    /// Returns the service name for keyring storage
    fn service_name(&self) -> &str {
        match self {
            ProviderType::AwsS3 => "picasero.backup.aws",
            ProviderType::GoogleDrive => "picasero.backup.google",
            ProviderType::Dropbox => "picasero.backup.dropbox",
            ProviderType::Ssh => "picasero.backup.ssh",
            ProviderType::Ftp => "picasero.backup.ftp",
        }
    }
}

/// Credentials for cloud providers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    pub provider: ProviderType,
    pub username: String,
    pub data: String, // JSON-encoded credential data
}

/// Secure credential storage using OS keychain
pub struct CredentialStore {
    // Future: Could be used for namespacing if we support multiple apps
    _app_name: String,
}

impl CredentialStore {
    /// Creates a new credential store
    pub fn new() -> Self {
        Self {
            _app_name: "picasero".to_string(),
        }
    }

    /// Stores credentials securely in the OS keychain
    /// 
    /// # Arguments
    /// * `credentials` - The credentials to store
    /// 
    /// # Returns
    /// * `Ok(())` - Credentials stored successfully
    /// * `Err(String)` - Error message if storage fails
    pub fn store_credentials(&self, credentials: &Credentials) -> Result<(), String> {
        let service = credentials.provider.service_name();
        let entry = Entry::new(service, &credentials.username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;

        entry
            .set_password(&credentials.data)
            .map_err(|e| format!("Failed to store credentials: {}", e))?;

        Ok(())
    }

    /// Retrieves credentials from the OS keychain
    /// 
    /// # Arguments
    /// * `provider` - The provider type
    /// * `username` - The username/identifier
    /// 
    /// # Returns
    /// * `Ok(Credentials)` - Retrieved credentials
    /// * `Err(String)` - Error message if retrieval fails
    pub fn get_credentials(
        &self,
        provider: ProviderType,
        username: &str,
    ) -> Result<Credentials, String> {
        let service = provider.service_name();
        let entry = Entry::new(service, username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;

        let data = entry
            .get_password()
            .map_err(|e| match e {
                KeyringError::NoEntry => format!("No credentials found for {}", username),
                _ => format!("Failed to retrieve credentials: {}", e),
            })?;

        Ok(Credentials {
            provider,
            username: username.to_string(),
            data,
        })
    }

    /// Deletes credentials from the OS keychain
    /// 
    /// # Arguments
    /// * `provider` - The provider type
    /// * `username` - The username/identifier
    /// 
    /// # Returns
    /// * `Ok(())` - Credentials deleted successfully
    /// * `Err(String)` - Error message if deletion fails
    pub fn delete_credentials(
        &self,
        provider: ProviderType,
        username: &str,
    ) -> Result<(), String> {
        let service = provider.service_name();
        let entry = Entry::new(service, username)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;

        match entry.delete_password() {
            Ok(()) => Ok(()),
            Err(KeyringError::NoEntry) => {
                // Already deleted or never existed - this is fine
                Ok(())
            }
            Err(e) => Err(format!("Failed to delete credentials: {}", e)),
        }
    }

    /// Lists all stored usernames for a given provider
    /// Note: This is a helper method, but keyring doesn't support enumeration
    /// We'll need to maintain a separate list of usernames in app config
    pub fn list_usernames(&self, _provider: ProviderType) -> Result<Vec<String>, String> {
        // Keyring doesn't support listing entries
        // This would need to be implemented by maintaining a separate list
        // in the app's configuration file
        Err("Listing credentials not supported by keyring".to_string())
    }
}

impl Default for CredentialStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_retrieve_credentials() {
        let store = CredentialStore::new();
        let test_username = format!("test_user_{}", uuid::Uuid::new_v4());

        let credentials = Credentials {
            provider: ProviderType::AwsS3,
            username: test_username.clone(),
            data: r#"{"access_key":"test_key","secret_key":"test_secret"}"#.to_string(),
        };

        // Store credentials
        let store_result = store.store_credentials(&credentials);
        assert!(store_result.is_ok(), "Failed to store credentials: {:?}", store_result.err());

        // Retrieve credentials
        let retrieved = store.get_credentials(ProviderType::AwsS3, &test_username);
        assert!(retrieved.is_ok(), "Failed to retrieve credentials: {:?}", retrieved.err());

        let retrieved_creds = retrieved.unwrap();
        assert_eq!(retrieved_creds.username, test_username);
        assert_eq!(retrieved_creds.data, credentials.data);

        // Clean up
        let _ = store.delete_credentials(ProviderType::AwsS3, &test_username);
    }

    #[test]
    fn test_delete_credentials() {
        let store = CredentialStore::new();
        let test_username = format!("test_user_{}", uuid::Uuid::new_v4());

        let credentials = Credentials {
            provider: ProviderType::GoogleDrive,
            username: test_username.clone(),
            data: r#"{"token":"test_token"}"#.to_string(),
        };

        // Store credentials
        store.store_credentials(&credentials).unwrap();

        // Delete credentials
        let delete_result = store.delete_credentials(ProviderType::GoogleDrive, &test_username);
        assert!(delete_result.is_ok(), "Failed to delete credentials: {:?}", delete_result.err());

        // Verify deletion
        let retrieve_result = store.get_credentials(ProviderType::GoogleDrive, &test_username);
        assert!(retrieve_result.is_err(), "Credentials should not exist after deletion");
    }

    #[test]
    fn test_retrieve_nonexistent_credentials() {
        let store = CredentialStore::new();
        let result = store.get_credentials(ProviderType::Dropbox, "nonexistent_user");
        assert!(result.is_err(), "Should fail to retrieve nonexistent credentials");
    }

    #[test]
    fn test_delete_nonexistent_credentials() {
        let store = CredentialStore::new();
        // Deleting nonexistent credentials should succeed (idempotent)
        let result = store.delete_credentials(ProviderType::Ssh, "nonexistent_user");
        assert!(result.is_ok(), "Deleting nonexistent credentials should succeed");
    }
}
