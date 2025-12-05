// OAuth2 client for Google Drive authentication
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    RedirectUrl, Scope, TokenResponse, TokenUrl,
};
use oauth2::basic::BasicClient;
use oauth2::reqwest::async_http_client;
use std::sync::Arc;
use tokio::sync::Mutex;

// Import config from google_oauth_config.rs
use crate::google_oauth_config::{GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET, REDIRECT_URI, SCOPES};

/// OAuth2 client for Google Drive
pub struct OAuth2Client {
    client: BasicClient,
    pkce_verifier: Arc<Mutex<Option<oauth2::PkceCodeVerifier>>>,
}

impl OAuth2Client {
    /// Create a new OAuth2 client
    pub fn new() -> Result<Self, String> {
        let client_id = ClientId::new(GOOGLE_CLIENT_ID.to_string());
        let client_secret = ClientSecret::new(GOOGLE_CLIENT_SECRET.to_string());
        let auth_url = AuthUrl::new("https://accounts.google.com/o/oauth2/v2/auth".to_string())
            .map_err(|e| format!("Invalid auth URL: {}", e))?;
        let token_url = TokenUrl::new("https://oauth2.googleapis.com/token".to_string())
            .map_err(|e| format!("Invalid token URL: {}", e))?;
        let redirect_url = RedirectUrl::new(REDIRECT_URI.to_string())
            .map_err(|e| format!("Invalid redirect URL: {}", e))?;

        let client = BasicClient::new(client_id, Some(client_secret), auth_url, Some(token_url))
            .set_redirect_uri(redirect_url);

        Ok(Self {
            client,
            pkce_verifier: Arc::new(Mutex::new(None)),
        })
    }

    /// Generate authorization URL for user to visit
    /// Returns (auth_url, csrf_token)
    pub async fn get_authorization_url(&self) -> Result<(String, String), String> {
        // Generate PKCE challenge for security
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        // Store verifier for later use
        *self.pkce_verifier.lock().await = Some(pkce_verifier);

        // Build authorization URL with required scopes
        let (auth_url, csrf_token) = self
            .client
            .authorize_url(CsrfToken::new_random)
            .add_scopes(
                SCOPES
                    .iter()
                    .map(|s| Scope::new(s.to_string())),
            )
            .set_pkce_challenge(pkce_challenge)
            .url();

        Ok((auth_url.to_string(), csrf_token.secret().clone()))
    }

    /// Exchange authorization code for access and refresh tokens
    pub async fn exchange_code(
        &self,
        code: String,
    ) -> Result<(String, Option<String>), String> {
        let pkce_verifier = self
            .pkce_verifier
            .lock()
            .await
            .take()
            .ok_or_else(|| "No PKCE verifier found. Call get_authorization_url first.".to_string())?;

        let token_result = self
            .client
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(pkce_verifier)
            .request_async(async_http_client)
            .await
            .map_err(|e| format!("Failed to exchange code for token: {}", e))?;

        let access_token = token_result.access_token().secret().clone();
        let refresh_token = token_result
            .refresh_token()
            .map(|t| t.secret().clone());

        Ok((access_token, refresh_token))
    }

    /// Refresh access token using refresh token
    pub async fn refresh_access_token(
        &self,
        refresh_token: String,
    ) -> Result<String, String> {
        let token_result = self
            .client
            .exchange_refresh_token(&oauth2::RefreshToken::new(refresh_token))
            .request_async(async_http_client)
            .await
            .map_err(|e| format!("Failed to refresh token: {}", e))?;

        Ok(token_result.access_token().secret().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_oauth_client_creation() {
        let client = OAuth2Client::new();
        assert!(client.is_ok());
    }

    #[tokio::test]
    async fn test_authorization_url_generation() {
        let client = OAuth2Client::new().unwrap();
        let result = client.get_authorization_url().await;
        assert!(result.is_ok());

        let (url, csrf) = result.unwrap();
        assert!(url.contains("accounts.google.com"));
        assert!(url.contains("client_id"));
        assert!(!csrf.is_empty());
    }
}
