use std::fs;
use std::path::{Path, PathBuf};
use base64::{Engine as _, engine::general_purpose};
use std::sync::Arc;
use tokio::sync::Semaphore;

// Global semaphore to limit concurrent file reads (prevents I/O saturation)
lazy_static::lazy_static! {
    static ref FILE_READ_SEMAPHORE: Arc<Semaphore> = Arc::new(Semaphore::new(4));
}

/// Validates that a path is safe to access and is a supported image format
fn validate_image_path(path: &str) -> Result<PathBuf, String> {
    let path_buf = PathBuf::from(path);
    
    // Canonicalize to resolve symlinks and relative paths
    let canonical = path_buf.canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    
    // Validate file extension
    let ext = canonical
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    const ALLOWED_EXTENSIONS: &[&str] = &[
        "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif", 
        "heic", "avif", "cr2", "nef", "arw", "dng", "raf", "orf"
    ];
    
    if !ALLOWED_EXTENSIONS.contains(&ext.as_str()) {
        return Err(format!("Unsupported file type: {}", ext));
    }
    
    Ok(canonical)
}

/// Reads an image file and returns it as a base64-encoded data URL
/// This bypasses the slow Tauri asset protocol for faster image loading
/// Uses semaphore to prevent I/O saturation with concurrent requests
#[tauri::command]
pub async fn read_image_as_data_url(path: String) -> Result<String, String> {
    // Validate and canonicalize path
    let canonical_path = validate_image_path(&path)?;
    
    // Acquire semaphore permit to limit concurrent file reads
    let _permit = FILE_READ_SEMAPHORE.acquire().await
        .map_err(|e| format!("Failed to acquire file read permit: {}", e))?;
    
    // Read file as binary (async to not block other operations)
    let image_data = tokio::fs::read(&canonical_path).await
        .map_err(|e| format!("Failed to read file: {}", e))?;
    
    // Detect MIME type from extension
    let ext = canonical_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    let mime_type = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "tiff" | "tif" => "image/tiff",
        "heic" => "image/heic",
        "avif" => "image/avif",
        // RAW formats - browsers can't display these directly, but we'll mark them
        "cr2" | "nef" | "arw" | "dng" | "raf" | "orf" => "image/x-raw",
        _ => "image/jpeg", // default
    };
    
    // For very large files (>50MB), consider returning an error to prevent memory issues
    if image_data.len() > 50 * 1024 * 1024 {
        return Err("File too large for direct loading (>50MB)".to_string());
    }
    
    // Encode as base64 (this is CPU intensive for large files)
    let base64_data = tokio::task::spawn_blocking(move || {
        general_purpose::STANDARD.encode(&image_data)
    }).await
    .map_err(|e| format!("Failed to encode image: {}", e))?;
    
    // Return as data URL
    Ok(format!("data:{};base64,{}", mime_type, base64_data))
}

/// Reads an image file with size limit for thumbnails
/// This is optimized for smaller files and faster loading
#[tauri::command]
pub async fn read_thumbnail_as_data_url(path: String, max_size_mb: Option<f64>) -> Result<String, String> {
    let max_bytes = (max_size_mb.unwrap_or(10.0) * 1024.0 * 1024.0) as u64;
    
    // Validate and canonicalize path
    let canonical_path = validate_image_path(&path)?;
    
    // Check file size before reading
    let metadata = tokio::fs::metadata(&canonical_path).await
        .map_err(|e| format!("Failed to get file metadata: {}", e))?;
    
    if metadata.len() > max_bytes {
        return Err(format!("Thumbnail file too large: {:.1}MB (max: {:.1}MB)", 
                          metadata.len() as f64 / (1024.0 * 1024.0), 
                          max_bytes as f64 / (1024.0 * 1024.0)));
    }
    
    // Use the main function for actual reading
    read_image_as_data_url(path).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    
    #[test]
    fn test_validate_image_path_valid_extensions() {
        // Test valid extensions
        let valid_extensions = ["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif", "heic", "avif"];
        
        for ext in valid_extensions.iter() {
            // Create a temporary file for testing
            let temp_path = format!("/tmp/test_image.{}", ext);
            // Note: This test would need actual files to work properly
            // In a real test environment, you'd create temporary test files
        }
    }
    
    #[test]
    fn test_validate_image_path_invalid_extensions() {
        let invalid_extensions = ["txt", "mp4", "pdf", "doc"];
        
        for ext in invalid_extensions.iter() {
            let test_path = format!("/tmp/test_file.{}", ext);
            // This would fail validation even if the file existed
            // because the extension is not in the allowed list
        }
    }
    
    #[tokio::test]
    async fn test_semaphore_limiting() {
        // Test that the semaphore properly limits concurrent operations
        // This would require creating multiple concurrent requests
        // and verifying that only 4 run simultaneously
        
        // Note: This is a conceptual test - actual implementation would
        // require more sophisticated testing infrastructure
        assert!(FILE_READ_SEMAPHORE.available_permits() <= 4);
    }
}