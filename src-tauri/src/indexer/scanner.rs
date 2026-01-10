use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use crate::raw_processor::{RawProcessor, RAW_EXTENSIONS};

/// Strips the Windows extended-length path prefix (\\?\) if present
/// This prefix is added by canonicalize() on Windows but causes issues
fn strip_windows_prefix(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let path_str = path.to_string_lossy();
        if path_str.starts_with(r"\\?\") {
            // Remove the \\?\ prefix
            let stripped = path_str.strip_prefix(r"\\?\").unwrap_or(&path_str);
            return PathBuf::from(stripped);
        }
    }
    path
}

const ALLOWED_EXTENSIONS: &[&str] = &[
    // Common formats
    "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif",
    // Additional supported formats
    "bmp",   // Windows Bitmap
    "gif",   // GIF (first frame for animated)
    "ico",   // Icon files
    "hdr",   // Radiance HDR
    "tga",   // Truevision TGA/TARGA
];

/// Validates that a path is safe to access and returns the canonicalized path
pub fn validate_path(path: &str) -> Result<PathBuf, String> {
    let path_buf = PathBuf::from(path);
    
    // Check if path exists
    if !path_buf.exists() {
        return Err(format!("Path does not exist: {}", path));
    }
    
    // Canonicalize to resolve symlinks and relative paths
    let canonical = path_buf
        .canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    
    // Strip Windows extended-length prefix (\\?\) for cleaner paths
    let canonical = strip_windows_prefix(canonical);
    
    // Additional validation: ensure path doesn't contain suspicious patterns
    let path_str = canonical.to_string_lossy();
    if path_str.contains("..") {
        return Err("Path traversal detected".to_string());
    }
    
    Ok(canonical)
}

/// Checks if a file has a supported image extension (including RAW formats)
pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let lower = ext.to_lowercase();
            ALLOWED_EXTENSIONS.contains(&lower.as_str()) || RAW_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

/// Checks if a file is a RAW format
pub fn is_raw_image(path: &Path) -> bool {
    RawProcessor::is_raw_file(path)
}

/// Scans a directory recursively for supported image files
pub fn scan_directory(path: &Path, recursive: bool) -> Result<Vec<PathBuf>, String> {
    let mut image_paths = Vec::new();
    
    let walker = if recursive {
        WalkDir::new(path).follow_links(false)
    } else {
        WalkDir::new(path).max_depth(1).follow_links(false)
    };
    
    for entry in walker {
        match entry {
            Ok(entry) => {
                let path = entry.path();
                
                // Skip directories
                if path.is_dir() {
                    continue;
                }
                
                // Skip Picasera's own thumbnail cache directory
                if let Ok(cache_dir) = crate::cache::get_cache_dir() {
                    if path.starts_with(&cache_dir) {
                        continue;
                    }
                }
                
                // Check if it's a supported image
                if is_supported_image(path) {
                    image_paths.push(path.to_path_buf());
                }
            }
            Err(e) => {
                // Log error but continue scanning
                eprintln!("Error scanning entry: {}", e);
            }
        }
    }
    
    Ok(image_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_is_supported_image() {
        // Common formats
        assert!(is_supported_image(Path::new("photo.jpg")));
        assert!(is_supported_image(Path::new("photo.JPG")));
        assert!(is_supported_image(Path::new("photo.png")));
        assert!(is_supported_image(Path::new("photo.webp")));
        assert!(is_supported_image(Path::new("photo.heic")));
        assert!(is_supported_image(Path::new("photo.avif")));
        assert!(is_supported_image(Path::new("photo.tiff")));
        assert!(is_supported_image(Path::new("photo.tif")));
        
        // Additional formats
        assert!(is_supported_image(Path::new("photo.bmp")));
        assert!(is_supported_image(Path::new("photo.BMP")));
        assert!(is_supported_image(Path::new("photo.gif")));
        assert!(is_supported_image(Path::new("photo.ico")));
        assert!(is_supported_image(Path::new("photo.hdr")));
        assert!(is_supported_image(Path::new("photo.tga")));
        
        // RAW formats (should also work)
        assert!(is_supported_image(Path::new("photo.cr2")));
        assert!(is_supported_image(Path::new("photo.nef")));
        assert!(is_supported_image(Path::new("photo.dng")));
        
        // Unsupported formats
        assert!(!is_supported_image(Path::new("video.mp4")));
        assert!(!is_supported_image(Path::new("document.pdf")));
        assert!(!is_supported_image(Path::new("noextension")));
    }
}
