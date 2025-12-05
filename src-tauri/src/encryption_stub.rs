// Encryption stub for MVP - encryption not implemented yet
// This module provides stub types and functions to allow compilation
// without the full encryption implementation

use std::path::Path;

/// Stub encryption key type
#[derive(Clone)]
pub struct EncryptionKey;

impl EncryptionKey {
    pub fn new() -> Self {
        EncryptionKey
    }
    
    pub fn generate() -> Self {
        EncryptionKey
    }
}

/// Stub encrypt_file function - returns error for MVP
pub fn encrypt_file(_input: &Path, _output: &Path, _key: &EncryptionKey) -> Result<(), String> {
    Err("Encryption not supported in MVP".to_string())
}

/// Stub decrypt_file function - returns error for MVP
pub fn decrypt_file(_input: &Path, _output: &Path, _key: &EncryptionKey) -> Result<(), String> {
    Err("Decryption not supported in MVP".to_string())
}
