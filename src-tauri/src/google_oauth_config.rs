// Google OAuth2 Configuration
// 
// SETUP INSTRUCTIONS:
// 1. Go to https://console.cloud.google.com/
// 2. Create a new project or select existing
// 3. Enable Google Drive API
// 4. Create OAuth2 credentials (Desktop app)
// 5. Copy your Client ID and Client Secret below

// TODO: Replace these with your actual Google OAuth credentials
// For now, using empty strings to allow compilation
pub const GOOGLE_CLIENT_ID: &str = "";
pub const GOOGLE_CLIENT_SECRET: &str = "";
pub const REDIRECT_URI: &str = "http://localhost:8080/oauth/callback";

// Required OAuth scopes
pub const SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/drive.file", // Access files created by this app
];