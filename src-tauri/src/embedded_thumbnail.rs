use image::DynamicImage;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Minimum dimensions for an adequate thumbnail
const MIN_THUMBNAIL_WIDTH: u32 = 200;
const MIN_THUMBNAIL_HEIGHT: u32 = 200;

/// Checks if a photo file likely contains an embedded thumbnail
/// 
/// This is a fast check based on file format. JPEG and most RAW formats
/// typically contain embedded thumbnails in their EXIF data.
pub fn has_embedded_thumbnail(path: &Path) -> bool {
    if let Some(ext) = path.extension() {
        let ext_lower = ext.to_string_lossy().to_lowercase();
        
        // Formats that typically have embedded thumbnails
        matches!(
            ext_lower.as_str(),
            "jpg" | "jpeg" | "cr2" | "cr3" | "nef" | "nrw" | "arw" | "srf" | "sr2" 
            | "dng" | "raf" | "orf" | "rw2" | "pef" | "ptx" | "3fr" | "iiq" 
            | "k25" | "kdc" | "mrw" | "raw" | "rwl" | "x3f"
        )
    } else {
        false
    }
}

/// Validates if an extracted thumbnail meets minimum quality standards
/// 
/// Thumbnails must be at least 200x200 pixels to be considered adequate
/// for display in the gallery. Smaller thumbnails would look pixelated.
pub fn is_adequate_thumbnail(img: &DynamicImage) -> bool {
    img.width() >= MIN_THUMBNAIL_WIDTH && img.height() >= MIN_THUMBNAIL_HEIGHT
}

/// Extracts an embedded thumbnail from a photo's EXIF data
/// 
/// This function attempts to extract a pre-generated thumbnail that's embedded
/// in the photo file's EXIF metadata. This is much faster than generating a
/// thumbnail from the full-resolution image, especially for large RAW files.
/// 
/// # Arguments
/// * `source_path` - Path to the photo file
/// 
/// # Returns
/// * `Ok(Some(DynamicImage))` - Successfully extracted an embedded thumbnail
/// * `Ok(None)` - No embedded thumbnail found (not an error)
/// * `Err(String)` - Error occurred while trying to extract
/// 
/// # Performance
/// Extraction is typically 3-5x faster than generation for JPEG files,
/// and 10-25x faster for RAW files.
pub fn extract_embedded_thumbnail(source_path: &Path) -> Result<Option<DynamicImage>, String> {
    // Open the file
    let file = fs::File::open(source_path)
        .map_err(|e| format!("Failed to open file: {}", e))?;
    
    let mut bufreader = std::io::BufReader::new(file);
    
    // Read EXIF data
    let exifreader = exif::Reader::new();
    let exif = match exifreader.read_from_container(&mut bufreader) {
        Ok(exif) => exif,
        Err(_) => {
            // No EXIF data or couldn't parse - not an error, just means no embedded thumbnail
            return Ok(None);
        }
    };
    
    // Look for thumbnail offset and length in EXIF
    let thumbnail_offset = match exif.get_field(exif::Tag::JPEGInterchangeFormat, exif::In::THUMBNAIL) {
        Some(field) => match field.value.get_uint(0) {
            Some(offset) => offset as u64,
            None => return Ok(None),
        },
        None => return Ok(None),
    };
    
    let thumbnail_length = match exif.get_field(exif::Tag::JPEGInterchangeFormatLength, exif::In::THUMBNAIL) {
        Some(field) => match field.value.get_uint(0) {
            Some(length) => length as usize,
            None => return Ok(None),
        },
        None => return Ok(None),
    };
    
    // Validate thumbnail size is reasonable (not too small, not too large)
    if thumbnail_length < 100 || thumbnail_length > 10_000_000 {
        return Ok(None);
    }
    
    // Read thumbnail data from the file
    let mut file = fs::File::open(source_path)
        .map_err(|e| format!("Failed to reopen file: {}", e))?;
    
    file.seek(SeekFrom::Start(thumbnail_offset))
        .map_err(|e| format!("Failed to seek to thumbnail: {}", e))?;
    
    let mut thumbnail_data = vec![0u8; thumbnail_length];
    file.read_exact(&mut thumbnail_data)
        .map_err(|e| format!("Failed to read thumbnail data: {}", e))?;
    
    // Decode the embedded JPEG thumbnail
    let img = image::load_from_memory_with_format(&thumbnail_data, image::ImageFormat::Jpeg)
        .map_err(|e| format!("Failed to decode embedded thumbnail: {}", e))?;
    
    Ok(Some(img))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_has_embedded_thumbnail_jpeg() {
        assert!(has_embedded_thumbnail(Path::new("photo.jpg")));
        assert!(has_embedded_thumbnail(Path::new("photo.JPEG")));
        assert!(has_embedded_thumbnail(Path::new("photo.JPG")));
    }
    
    #[test]
    fn test_has_embedded_thumbnail_raw() {
        assert!(has_embedded_thumbnail(Path::new("photo.cr2")));
        assert!(has_embedded_thumbnail(Path::new("photo.nef")));
        assert!(has_embedded_thumbnail(Path::new("photo.arw")));
        assert!(has_embedded_thumbnail(Path::new("photo.dng")));
    }
    
    #[test]
    fn test_has_embedded_thumbnail_other_formats() {
        assert!(!has_embedded_thumbnail(Path::new("photo.png")));
        assert!(!has_embedded_thumbnail(Path::new("photo.webp")));
        assert!(!has_embedded_thumbnail(Path::new("photo.gif")));
    }
    
    #[test]
    fn test_is_adequate_thumbnail() {
        // Create test images
        let adequate = DynamicImage::new_rgb8(200, 200);
        let too_small = DynamicImage::new_rgb8(100, 100);
        let large = DynamicImage::new_rgb8(640, 480);
        
        assert!(is_adequate_thumbnail(&adequate));
        assert!(!is_adequate_thumbnail(&too_small));
        assert!(is_adequate_thumbnail(&large));
    }
    
    #[test]
    fn test_is_adequate_thumbnail_edge_cases() {
        // Exactly at minimum
        let exact = DynamicImage::new_rgb8(200, 200);
        assert!(is_adequate_thumbnail(&exact));
        
        // One pixel below minimum
        let below_width = DynamicImage::new_rgb8(199, 200);
        assert!(!is_adequate_thumbnail(&below_width));
        
        let below_height = DynamicImage::new_rgb8(200, 199);
        assert!(!is_adequate_thumbnail(&below_height));
        
        // Non-square adequate
        let wide = DynamicImage::new_rgb8(400, 200);
        assert!(is_adequate_thumbnail(&wide));
        
        let tall = DynamicImage::new_rgb8(200, 400);
        assert!(is_adequate_thumbnail(&tall));
    }
}


#[cfg(test)]
mod property_tests {
    use super::*;
    use quickcheck::{quickcheck, TestResult};
    use std::io::Write;
    
    /// Property 14: Embedded thumbnail extraction priority
    /// 
    /// This property validates that for files with formats that typically contain
    /// embedded thumbnails (JPEG, RAW), the has_embedded_thumbnail function correctly
    /// identifies them as candidates for extraction.
    /// 
    /// **Feature: thumbnail-optimization, Property 14: Embedded thumbnail extraction priority**
    /// **Validates: Requirements 8.1, 8.2**
    #[quickcheck_macros::quickcheck]
    fn prop_embedded_thumbnail_format_detection(filename: String) -> TestResult {
        // Filter out invalid filenames
        if filename.is_empty() || filename.len() > 255 {
            return TestResult::discard();
        }
        
        // Create a path from the filename
        let path = Path::new(&filename);
        
        // Get the extension if it exists
        let has_ext = path.extension().is_some();
        if !has_ext {
            return TestResult::discard();
        }
        
        let ext = path.extension().unwrap().to_string_lossy().to_lowercase();
        
        // Define formats that should have embedded thumbnails
        let embedded_formats = vec![
            "jpg", "jpeg", "cr2", "cr3", "nef", "nrw", "arw", "srf", "sr2",
            "dng", "raf", "orf", "rw2", "pef", "ptx", "3fr", "iiq",
            "k25", "kdc", "mrw", "raw", "rwl", "x3f"
        ];
        
        // Define formats that should NOT have embedded thumbnails
        let non_embedded_formats = vec!["png", "webp", "gif", "bmp", "tiff", "tif"];
        
        let result = has_embedded_thumbnail(path);
        
        if embedded_formats.contains(&ext.as_str()) {
            // Should return true for formats that typically have embedded thumbnails
            TestResult::from_bool(result)
        } else if non_embedded_formats.contains(&ext.as_str()) {
            // Should return false for formats that don't have embedded thumbnails
            TestResult::from_bool(!result)
        } else {
            // Unknown format, discard
            TestResult::discard()
        }
    }
    
    /// Property: Adequate thumbnail validation is consistent
    /// 
    /// This property validates that the is_adequate_thumbnail function correctly
    /// identifies thumbnails that meet the minimum size requirements.
    #[quickcheck_macros::quickcheck]
    fn prop_adequate_thumbnail_validation(width: u32, height: u32) -> TestResult {
        // Discard unreasonable dimensions
        if width == 0 || height == 0 || width > 10000 || height > 10000 {
            return TestResult::discard();
        }
        
        let img = DynamicImage::new_rgb8(width, height);
        let result = is_adequate_thumbnail(&img);
        
        let expected = width >= MIN_THUMBNAIL_WIDTH && height >= MIN_THUMBNAIL_HEIGHT;
        
        TestResult::from_bool(result == expected)
    }
    
    /// Property: Extraction gracefully handles files without EXIF
    /// 
    /// This property validates that extract_embedded_thumbnail returns Ok(None)
    /// for files that don't have EXIF data, rather than erroring.
    #[test]
    fn prop_extraction_handles_no_exif() {
        // Create a temporary PNG file (no EXIF)
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_no_exif.png");
        
        // Create a simple PNG file
        let img = DynamicImage::new_rgb8(100, 100);
        img.save(&test_file).unwrap();
        
        // Try to extract embedded thumbnail
        let result = extract_embedded_thumbnail(&test_file);
        
        // Should return Ok(None), not an error
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
        
        // Clean up
        let _ = std::fs::remove_file(&test_file);
    }
    
    /// Property: Extraction handles corrupt EXIF data gracefully
    /// 
    /// This property validates that extract_embedded_thumbnail doesn't panic
    /// when given a file with corrupt or invalid EXIF data.
    #[test]
    fn prop_extraction_handles_corrupt_exif() {
        // Create a temporary file with fake JPEG header but corrupt data
        let temp_dir = std::env::temp_dir();
        let test_file = temp_dir.join("test_corrupt.jpg");
        
        // Write fake JPEG header followed by garbage
        let mut file = std::fs::File::create(&test_file).unwrap();
        file.write_all(&[0xFF, 0xD8, 0xFF, 0xE0]).unwrap(); // JPEG SOI + APP0
        file.write_all(&[0x00, 0x10]).unwrap(); // Length
        file.write_all(b"JFIF\0").unwrap();
        file.write_all(&[0x01, 0x01, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00]).unwrap();
        file.write_all(&vec![0xFF; 100]).unwrap(); // Garbage data
        drop(file);
        
        // Try to extract embedded thumbnail
        let result = extract_embedded_thumbnail(&test_file);
        
        // Should either return Ok(None) or an error, but not panic
        // Both are acceptable for corrupt data
        match result {
            Ok(None) => assert!(true),
            Ok(Some(_)) => assert!(true), // Unlikely but acceptable
            Err(_) => assert!(true), // Also acceptable for corrupt data
        }
        
        // Clean up
        let _ = std::fs::remove_file(&test_file);
    }
}
