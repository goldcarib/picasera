// Google Drive OAuth2 commands
use crate::oauth2_client::OAuth2Client;
use crate::token_storage;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

/// State for OAuth2 client
pub struct OAuth2ClientState(pub Arc<Mutex<Option<OAuth2Client>>>);

/// State for storing CSRF token during OAuth flow
pub struct CsrfTokenState(pub Arc<Mutex<Option<String>>>);

/// Start Google Drive OAuth2 authentication
/// Returns the authorization URL for the user to visit
#[tauri::command]
pub async fn start_google_drive_auth(
    oauth_state: State<'_, OAuth2ClientState>,
    csrf_state: State<'_, CsrfTokenState>,
) -> Result<String, String> {
    // Create OAuth2 client
    let client = OAuth2Client::new()?;
    
    // Get authorization URL
    let (auth_url, csrf_token) = client.get_authorization_url().await?;
    
    // Store CSRF token for verification
    *csrf_state.0.lock().await = Some(csrf_token);
    
    // Store client for later use
    *oauth_state.0.lock().await = Some(client);
    
    Ok(auth_url)
}

/// Complete Google Drive OAuth2 authentication
/// Called after user authorizes and is redirected back with auth code
#[tauri::command]
pub async fn complete_google_drive_auth(
    code: String,
    oauth_state: State<'_, OAuth2ClientState>,
) -> Result<(), String> {
    // Get OAuth2 client
    let client_guard = oauth_state.0.lock().await;
    let client = client_guard
        .as_ref()
        .ok_or_else(|| "OAuth client not initialized. Call start_google_drive_auth first.".to_string())?;
    
    // Exchange code for tokens
    let (access_token, refresh_token) = client.exchange_code(code).await?;
    
    // Refresh token is required for long-term access
    let refresh_token = refresh_token
        .ok_or_else(|| "No refresh token received from Google".to_string())?;
    
    // Store tokens securely
    token_storage::store_tokens(&access_token, &refresh_token)?;
    
    Ok(())
}

/// Disconnect Google Drive (clear stored tokens)
#[tauri::command]
pub async fn disconnect_google_drive() -> Result<(), String> {
    token_storage::clear_tokens()?;
    Ok(())
}

/// Check if Google Drive is connected (tokens exist)
#[tauri::command]
pub async fn is_google_drive_connected() -> Result<bool, String> {
    Ok(token_storage::has_tokens())
}

/// Refresh access token if needed
#[tauri::command]
pub async fn refresh_google_drive_token(
    oauth_state: State<'_, OAuth2ClientState>,
) -> Result<String, String> {
    // Load refresh token
    let (_, refresh_token) = token_storage::load_tokens()?;
    
    // Get or create OAuth2 client
    let mut client_guard = oauth_state.0.lock().await;
    if client_guard.is_none() {
        *client_guard = Some(OAuth2Client::new()?);
    }
    
    let client = client_guard.as_ref().unwrap();
    
    // Refresh access token
    let new_access_token = client.refresh_access_token(refresh_token.clone()).await?;
    
    // Store updated tokens
    token_storage::store_tokens(&new_access_token, &refresh_token)?;
    
    Ok(new_access_token)
}
