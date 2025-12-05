use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

/// Size of the encryption key in bytes (256 bits)
const KEY_SIZE: usize = 32;

/// Size of the nonce in bytes (96 bits for AES-GCM)
const NONCE_SIZE: usize = 12;

/// Encryption key wrapper
#[derive(Clone)]
pub struct EncryptionKey {
    key: [u8; KEY_SIZE],
}

impl EncryptionKey {
    /// Generate a new random encryption key
    pub fn generate() -> Self {
        let mut key = [0u8; KEY_SIZE];
        use aes_gcm::aead::rand_core::RngCore;
        OsRng.fill_bytes(&mut key);
        Self { key }
    }

    /// Create an encryption key from raw bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() != KEY_SIZE {
            return Err(format!(
                "Invalid key size: expected {} bytes, got {}",
                KEY_SIZE,
                bytes.len()
            ));
        }
        let mut key = [0u8; KEY_SIZE];
        key.copy_from_slice(bytes);
        Ok(Self { key })
    }

    /// Get the raw key bytes
    pub fn as_bytes(&self) -> &[u8] {
        &self.key
    }

    /// Convert key to hex string for storage
    pub fn to_hex(&self) -> String {
        hex::encode(&self.key)
    }

    /// Create key from hex string
    pub fn from_hex(hex_str: &str) -> Result<Self, String> {
        let bytes = hex::decode(hex_str).map_err(|e| format!("Invalid hex string: {}", e))?;
        Self::from_bytes(&bytes)
    }
}

/// Encrypt a file using AES-256-GCM
///
/// # Arguments
/// * `input_path` - Path to the file to encrypt
/// * `output_path` - Path where the encrypted file will be written
/// * `key` - Encryption key to use
///
/// # Returns
/// * `Ok(())` on success
/// * `Err(String)` with error message on failure
///
/// # File Format
/// The encrypted file contains:
/// - 12 bytes: nonce
/// - Remaining bytes: encrypted data (including authentication tag)
pub fn encrypt_file(
    input_path: &Path,
    output_path: &Path,
    key: &EncryptionKey,
) -> Result<(), String> {
    // Read input file
    let mut input_file = File::open(input_path)
        .map_err(|e| format!("Failed to open input file: {}", e))?;
    
    let mut plaintext = Vec::new();
    input_file
        .read_to_end(&mut plaintext)
        .map_err(|e| format!("Failed to read input file: {}", e))?;

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    use aes_gcm::aead::rand_core::RngCore;
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // Create cipher
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes())
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Encrypt data
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|e| format!("Encryption failed: {}", e))?;

    // Write encrypted file (nonce + ciphertext)
    let mut output_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_path)
        .map_err(|e| format!("Failed to create output file: {}", e))?;

    output_file
        .write_all(&nonce_bytes)
        .map_err(|e| format!("Failed to write nonce: {}", e))?;
    
    output_file
        .write_all(&ciphertext)
        .map_err(|e| format!("Failed to write ciphertext: {}", e))?;

    Ok(())
}

/// Decrypt a file using AES-256-GCM
///
/// # Arguments
/// * `input_path` - Path to the encrypted file
/// * `output_path` - Path where the decrypted file will be written
/// * `key` - Decryption key to use
///
/// # Returns
/// * `Ok(())` on success
/// * `Err(String)` with error message on failure
pub fn decrypt_file(
    input_path: &Path,
    output_path: &Path,
    key: &EncryptionKey,
) -> Result<(), String> {
    // Read encrypted file
    let mut input_file = File::open(input_path)
        .map_err(|e| format!("Failed to open input file: {}", e))?;
    
    let mut encrypted_data = Vec::new();
    input_file
        .read_to_end(&mut encrypted_data)
        .map_err(|e| format!("Failed to read input file: {}", e))?;

    // Validate file size
    if encrypted_data.len() < NONCE_SIZE {
        return Err("File too small to be encrypted".to_string());
    }

    // Extract nonce and ciphertext
    let (nonce_bytes, ciphertext) = encrypted_data.split_at(NONCE_SIZE);
    let nonce = Nonce::from_slice(nonce_bytes);

    // Create cipher
    let cipher = Aes256Gcm::new_from_slice(key.as_bytes())
        .map_err(|e| format!("Failed to create cipher: {}", e))?;

    // Decrypt data
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {}", e))?;

    // Write decrypted file
    let mut output_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(output_path)
        .map_err(|e| format!("Failed to create output file: {}", e))?;

    output_file
        .write_all(&plaintext)
        .map_err(|e| format!("Failed to write decrypted data: {}", e))?;

    Ok(())
}

/// Secure key storage using OS keychain
pub struct KeyStorage {
    service_name: String,
}

impl KeyStorage {
    /// Create a new key storage instance
    pub fn new(service_name: &str) -> Self {
        Self {
            service_name: service_name.to_string(),
        }
    }

    /// Store an encryption key in the OS keychain
    ///
    /// # Arguments
    /// * `key_name` - Unique identifier for this key
    /// * `key` - The encryption key to store
    pub fn store_key(&self, key_name: &str, key: &EncryptionKey) -> Result<(), String> {
        let entry = keyring::Entry::new(&self.service_name, key_name)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        entry
            .set_password(&key.to_hex())
            .map_err(|e| format!("Failed to store key: {}", e))?;
        
        Ok(())
    }

    /// Retrieve an encryption key from the OS keychain
    ///
    /// # Arguments
    /// * `key_name` - Unique identifier for the key to retrieve
    pub fn get_key(&self, key_name: &str) -> Result<EncryptionKey, String> {
        let entry = keyring::Entry::new(&self.service_name, key_name)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        let hex_key = entry
            .get_password()
            .map_err(|e| format!("Failed to retrieve key: {}", e))?;
        
        EncryptionKey::from_hex(&hex_key)
    }

    /// Delete an encryption key from the OS keychain
    ///
    /// # Arguments
    /// * `key_name` - Unique identifier for the key to delete
    pub fn delete_key(&self, key_name: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(&self.service_name, key_name)
            .map_err(|e| format!("Failed to create keyring entry: {}", e))?;
        
        entry
            .delete_password()
            .map_err(|e| format!("Failed to delete key: {}", e))?;
        
        Ok(())
    }

    /// Check if a key exists in the OS keychain
    ///
    /// # Arguments
    /// * `key_name` - Unique identifier for the key to check
    pub fn key_exists(&self, key_name: &str) -> bool {
        let entry = match keyring::Entry::new(&self.service_name, key_name) {
            Ok(e) => e,
            Err(_) => return false,
        };
        
        entry.get_password().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn create_temp_file(content: &[u8]) -> PathBuf {
        let temp_dir = std::env::temp_dir();
        let file_path = temp_dir.join(format!("test_encrypt_{}.dat", uuid::Uuid::new_v4()));
        fs::write(&file_path, content).unwrap();
        file_path
    }

    #[test]
    fn test_key_generation() {
        let key1 = EncryptionKey::generate();
        let key2 = EncryptionKey::generate();
        
        // Keys should be different
        assert_ne!(key1.as_bytes(), key2.as_bytes());
        
        // Keys should be the correct size
        assert_eq!(key1.as_bytes().len(), KEY_SIZE);
    }

    #[test]
    fn test_key_hex_conversion() {
        let key = EncryptionKey::generate();
        let hex = key.to_hex();
        let restored = EncryptionKey::from_hex(&hex).unwrap();
        
        assert_eq!(key.as_bytes(), restored.as_bytes());
    }

    #[test]
    fn test_encrypt_decrypt_round_trip() {
        let key = EncryptionKey::generate();
        let original_content = b"Hello, World! This is a test file with some content.";
        
        let input_path = create_temp_file(original_content);
        let encrypted_path = std::env::temp_dir().join(format!("encrypted_{}.dat", uuid::Uuid::new_v4()));
        let decrypted_path = std::env::temp_dir().join(format!("decrypted_{}.dat", uuid::Uuid::new_v4()));
        
        // Encrypt
        encrypt_file(&input_path, &encrypted_path, &key).unwrap();
        
        // Verify encrypted file is different from original
        let encrypted_content = fs::read(&encrypted_path).unwrap();
        assert_ne!(encrypted_content, original_content);
        
        // Decrypt
        decrypt_file(&encrypted_path, &decrypted_path, &key).unwrap();
        
        // Verify decrypted content matches original
        let decrypted_content = fs::read(&decrypted_path).unwrap();
        assert_eq!(decrypted_content, original_content);
        
        // Cleanup
        fs::remove_file(input_path).ok();
        fs::remove_file(encrypted_path).ok();
        fs::remove_file(decrypted_path).ok();
    }

    #[test]
    fn test_decrypt_with_wrong_key() {
        let key1 = EncryptionKey::generate();
        let key2 = EncryptionKey::generate();
        let original_content = b"Secret data";
        
        let input_path = create_temp_file(original_content);
        let encrypted_path = std::env::temp_dir().join(format!("encrypted_{}.dat", uuid::Uuid::new_v4()));
        let decrypted_path = std::env::temp_dir().join(format!("decrypted_{}.dat", uuid::Uuid::new_v4()));
        
        // Encrypt with key1
        encrypt_file(&input_path, &encrypted_path, &key1).unwrap();
        
        // Try to decrypt with key2 (should fail)
        let result = decrypt_file(&encrypted_path, &decrypted_path, &key2);
        assert!(result.is_err());
        
        // Cleanup
        fs::remove_file(input_path).ok();
        fs::remove_file(encrypted_path).ok();
        fs::remove_file(decrypted_path).ok();
    }

    #[test]
    fn test_encrypt_empty_file() {
        let key = EncryptionKey::generate();
        let original_content = b"";
        
        let input_path = create_temp_file(original_content);
        let encrypted_path = std::env::temp_dir().join(format!("encrypted_{}.dat", uuid::Uuid::new_v4()));
        let decrypted_path = std::env::temp_dir().join(format!("decrypted_{}.dat", uuid::Uuid::new_v4()));
        
        // Encrypt
        encrypt_file(&input_path, &encrypted_path, &key).unwrap();
        
        // Decrypt
        decrypt_file(&encrypted_path, &decrypted_path, &key).unwrap();
        
        // Verify
        let decrypted_content = fs::read(&decrypted_path).unwrap();
        assert_eq!(decrypted_content, original_content);
        
        // Cleanup
        fs::remove_file(input_path).ok();
        fs::remove_file(encrypted_path).ok();
        fs::remove_file(decrypted_path).ok();
    }

    #[test]
    fn test_key_storage() {
        let storage = KeyStorage::new("picasero_test");
        let key = EncryptionKey::generate();
        let key_name = format!("test_key_{}", uuid::Uuid::new_v4());
        
        // Store key
        storage.store_key(&key_name, &key).unwrap();
        
        // Verify key exists
        assert!(storage.key_exists(&key_name));
        
        // Retrieve key
        let retrieved_key = storage.get_key(&key_name).unwrap();
        assert_eq!(key.as_bytes(), retrieved_key.as_bytes());
        
        // Delete key
        storage.delete_key(&key_name).unwrap();
        
        // Verify key no longer exists
        assert!(!storage.key_exists(&key_name));
    }
}
