// Google OAuth2 Configuration
// 
// SETUP INSTRUCTIONS:
// 1. Go to https://console.cloud.google.com/
// 2. Create a new project or select existing
// 3. Enable Google Drive API
// 4. Create OAuth2 credentials (Desktop app)
// 5. Set credentials via environment variables or config file

use std::env;

/// Get Google OAuth Client ID from environment or config
pub fn get_google_client_id() -> Result<String, String> {
    // Try environment variable first
    if let Ok(client_id) = env::var("GOOGLE_CLIENT_ID") {
        if !client_id.is_empty() {
            return Ok(client_id);
        }
    }
    
    // Fallback to compile-time constants (for development only)
    #[cfg(debug_assertions)]
    {
        const GOOGLE_CLIENT_ID: &str = "";
        if !GOOGLE_CLIENT_ID.is_empty() {
            return Ok(GOOGLE_CLIENT_ID.to_string());
        }
    }
    
    Err("Google Client ID not configured. Set GOOGLE_CLIENT_ID environment variable.".to_string())
}

/// Get Google OAuth Client Secret from environment or config
pub fn get_google_client_secret() -> Result<String, String> {
    // Try environment variable first
    if let Ok(client_secret) = env::var("GOOGLE_CLIENT_SECRET") {
        if !client_secret.is_empty() {
            return Ok(client_secret);
        }
    }
    
    // Fallback to compile-time constants (for development only)
    #[cfg(debug_assertions)]
    {
        const GOOGLE_CLIENT_SECRET: &str = "";
        if !GOOGLE_CLIENT_SECRET.is_empty() {
            return Ok(GOOGLE_CLIENT_SECRET.to_string());
        }
    }
    
    Err("Google Client Secret not configured. Set GOOGLE_CLIENT_SECRET environment variable.".to_string())
}
/// Get OAuth redirect URI (configurable for different environments)
pub fn get_redirect_uri() -> String {
    env::var("GOOGLE_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:8080/oauth/callback".to_string())
}

/// Get OAuth scopes for Google Drive access
pub fn get_oauth_scopes() -> Vec<String> {
    vec![
        "https://www.googleapis.com/auth/drive.file".to_string(), // Access files created by this app
    ]
}