// Secure token storage using OS keychain
use keyring::Entry;

const SERVICE_NAME: &str = "Picasero";
const ACCESS_TOKEN_KEY: &str = "google_drive_access_token";
const REFRESH_TOKEN_KEY: &str = "google_drive_refresh_token";

/// Store OAuth tokens securely in OS keychain
pub fn store_tokens(access_token: &str, refresh_token: &str) -> Result<(), String> {
    // Store access token
    let access_entry = Entry::new(SERVICE_NAME, ACCESS_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for access token: {}", e))?;
    
    access_entry
        .set_password(access_token)
        .map_err(|e| format!("Failed to store access token: {}", e))?;

    // Store refresh token
    let refresh_entry = Entry::new(SERVICE_NAME, REFRESH_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for refresh token: {}", e))?;
    
    refresh_entry
        .set_password(refresh_token)
        .map_err(|e| format!("Failed to store refresh token: {}", e))?;

    Ok(())
}

/// Load OAuth tokens from OS keychain
/// Returns (access_token, refresh_token)
pub fn load_tokens() -> Result<(String, String), String> {
    // Load access token
    let access_entry = Entry::new(SERVICE_NAME, ACCESS_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for access token: {}", e))?;
    
    let access_token = access_entry
        .get_password()
        .map_err(|e| format!("Failed to load access token: {}", e))?;

    // Load refresh token
    let refresh_entry = Entry::new(SERVICE_NAME, REFRESH_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for refresh token: {}", e))?;
    
    let refresh_token = refresh_entry
        .get_password()
        .map_err(|e| format!("Failed to load refresh token: {}", e))?;

    Ok((access_token, refresh_token))
}

/// Clear OAuth tokens from OS keychain
pub fn clear_tokens() -> Result<(), String> {
    // Clear access token
    let access_entry = Entry::new(SERVICE_NAME, ACCESS_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for access token: {}", e))?;
    
    access_entry
        .delete_password()
        .map_err(|e| format!("Failed to clear access token: {}", e))?;

    // Clear refresh token
    let refresh_entry = Entry::new(SERVICE_NAME, REFRESH_TOKEN_KEY)
        .map_err(|e| format!("Failed to create keychain entry for refresh token: {}", e))?;
    
    refresh_entry
        .delete_password()
        .map_err(|e| format!("Failed to clear refresh token: {}", e))?;

    Ok(())
}

/// Check if tokens exist in keychain
pub fn has_tokens() -> bool {
    load_tokens().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_load_tokens() {
        let access = "test_access_token";
        let refresh = "test_refresh_token";

        // Store tokens
        let store_result = store_tokens(access, refresh);
        assert!(store_result.is_ok());

        // Load tokens
        let load_result = load_tokens();
        assert!(load_result.is_ok());

        let (loaded_access, loaded_refresh) = load_result.unwrap();
        assert_eq!(loaded_access, access);
        assert_eq!(loaded_refresh, refresh);

        // Clean up
        clear_tokens().ok();
    }

    #[test]
    fn test_clear_tokens() {
        let access = "test_access_token_2";
        let refresh = "test_refresh_token_2";

        // Store tokens
        store_tokens(access, refresh).ok();

        // Clear tokens
        let clear_result = clear_tokens();
        assert!(clear_result.is_ok());

        // Verify tokens are gone
        let load_result = load_tokens();
        assert!(load_result.is_err());
    }

    #[test]
    fn test_has_tokens() {
        // Clear any existing tokens
        clear_tokens().ok();

        // Should be false initially
        assert!(!has_tokens());

        // Store tokens
        store_tokens("test_access", "test_refresh").ok();

        // Should be true now
        assert!(has_tokens());

        // Clean up
        clear_tokens().ok();
    }
}
