use picasero_temp_lib::backup_provider::{BackupProvider, BackupProviderFactory, BackupProviderType};
use picasero_temp_lib::ssh_provider::{SshAuthMethod, SshCredentials};
use std::path::Path;

/// Test SSH provider creation through factory
#[test]
fn test_ssh_provider_factory_creation() {
    let result = BackupProviderFactory::create(BackupProviderType::Ssh);
    assert!(result.is_ok(), "Failed to create SSH provider");
    
    let provider = result.unwrap();
    assert_eq!(provider.provider_type(), BackupProviderType::Ssh);
    assert!(!provider.is_authenticated(), "Provider should not be authenticated initially");
}

/// Test SSH credentials with password authentication
#[test]
fn test_ssh_credentials_password_auth() {
    let creds = SshCredentials {
        hostname: "sftp.example.com".to_string(),
        port: 22,
        username: "testuser".to_string(),
        auth_method: SshAuthMethod::Password {
            password: "securepassword".to_string(),
        },
    };

    let json = serde_json::to_string(&creds).unwrap();
    assert!(json.contains("sftp.example.com"));
    assert!(json.contains("testuser"));
    assert!(json.contains("Password"));
    
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, "sftp.example.com");
    assert_eq!(deserialized.port, 22);
    assert_eq!(deserialized.username, "testuser");
}

/// Test SSH credentials with private key authentication
#[test]
fn test_ssh_credentials_private_key_auth() {
    let creds = SshCredentials {
        hostname: "sftp.example.com".to_string(),
        port: 2222,
        username: "keyuser".to_string(),
        auth_method: SshAuthMethod::PrivateKey {
            key_path: "/home/user/.ssh/id_rsa".to_string(),
            passphrase: Some("keypassphrase".to_string()),
        },
    };

    let json = serde_json::to_string(&creds).unwrap();
    assert!(json.contains("PrivateKey"));
    assert!(json.contains("/home/user/.ssh/id_rsa"));
    
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, "sftp.example.com");
    assert_eq!(deserialized.port, 2222);
}

/// Test SSH credentials with agent authentication
#[test]
fn test_ssh_credentials_agent_auth() {
    let creds = SshCredentials {
        hostname: "sftp.example.com".to_string(),
        port: 22,
        username: "agentuser".to_string(),
        auth_method: SshAuthMethod::Agent,
    };

    let json = serde_json::to_string(&creds).unwrap();
    assert!(json.contains("Agent"));
    
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, "sftp.example.com");
    assert_eq!(deserialized.username, "agentuser");
}

/// Test authentication with invalid credentials format
#[tokio::test]
async fn test_authenticate_invalid_json() {
    let mut provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    let result = provider.authenticate("invalid json").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid credentials format"));
}

/// Test authentication with empty hostname
#[tokio::test]
async fn test_authenticate_empty_hostname() {
    let mut provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    let creds = SshCredentials {
        hostname: "".to_string(),
        port: 22,
        username: "testuser".to_string(),
        auth_method: SshAuthMethod::Password {
            password: "password".to_string(),
        },
    };
    
    let json = serde_json::to_string(&creds).unwrap();
    let result = provider.authenticate(&json).await;
    
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Hostname cannot be empty"));
}

/// Test authentication with empty username
#[tokio::test]
async fn test_authenticate_empty_username() {
    let mut provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    let creds = SshCredentials {
        hostname: "example.com".to_string(),
        port: 22,
        username: "".to_string(),
        auth_method: SshAuthMethod::Password {
            password: "password".to_string(),
        },
    };
    
    let json = serde_json::to_string(&creds).unwrap();
    let result = provider.authenticate(&json).await;
    
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Username cannot be empty"));
}

/// Test authentication with invalid port
#[tokio::test]
async fn test_authenticate_invalid_port() {
    let mut provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    let creds = SshCredentials {
        hostname: "example.com".to_string(),
        port: 0,
        username: "testuser".to_string(),
        auth_method: SshAuthMethod::Password {
            password: "password".to_string(),
        },
    };
    
    let json = serde_json::to_string(&creds).unwrap();
    let result = provider.authenticate(&json).await;
    
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Invalid port"));
}

/// Test operations without authentication
#[tokio::test]
async fn test_operations_require_authentication() {
    let provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    // Test connection
    let result = provider.test_connection().await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Not authenticated"));
    
    // Test upload
    let result = provider.upload(Path::new("/tmp/test.txt"), "/remote/test.txt").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Not authenticated"));
    
    // Test download
    let result = provider.download("/remote/test.txt", Path::new("/tmp/test.txt")).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Not authenticated"));
    
    // Test list
    let result = provider.list("/").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Not authenticated"));
    
    // Test delete
    let result = provider.delete("/remote/test.txt").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("Not authenticated"));
}

/// Test provider type identification
#[test]
fn test_provider_type() {
    let provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    assert_eq!(provider.provider_type(), BackupProviderType::Ssh);
}

/// Test authentication state tracking
#[test]
fn test_authentication_state() {
    let provider = BackupProviderFactory::create(BackupProviderType::Ssh)
        .expect("Failed to create provider");
    
    assert!(!provider.is_authenticated(), "New provider should not be authenticated");
}

/// Test credentials serialization round-trip with all auth methods
#[test]
fn test_credentials_serialization_roundtrip() {
    // Test password auth
    let password_creds = SshCredentials {
        hostname: "host1.com".to_string(),
        port: 22,
        username: "user1".to_string(),
        auth_method: SshAuthMethod::Password {
            password: "pass123".to_string(),
        },
    };
    
    let json = serde_json::to_string(&password_creds).unwrap();
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, password_creds.hostname);
    
    // Test private key auth
    let key_creds = SshCredentials {
        hostname: "host2.com".to_string(),
        port: 2222,
        username: "user2".to_string(),
        auth_method: SshAuthMethod::PrivateKey {
            key_path: "/path/to/key".to_string(),
            passphrase: None,
        },
    };
    
    let json = serde_json::to_string(&key_creds).unwrap();
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, key_creds.hostname);
    assert_eq!(deserialized.port, 2222);
    
    // Test agent auth
    let agent_creds = SshCredentials {
        hostname: "host3.com".to_string(),
        port: 22,
        username: "user3".to_string(),
        auth_method: SshAuthMethod::Agent,
    };
    
    let json = serde_json::to_string(&agent_creds).unwrap();
    let deserialized: SshCredentials = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized.hostname, agent_creds.hostname);
}
