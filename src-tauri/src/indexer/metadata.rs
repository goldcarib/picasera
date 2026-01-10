use crate::models::{ExifData, Photo};
use crate::raw_processor::RawProcessor;
use chrono::{DateTime, Datelike, Utc};
use exif::{In, Reader, Tag};
use std::fs;
use std::path::Path;

/// Normalizes a path string by removing Windows extended-length prefix
fn normalize_path_string(path: &Path) -> String {
    let path_str = path.to_string_lossy();
    
    #[cfg(windows)]
    {
        if let Some(stripped) = path_str.strip_prefix(r"\\?\") {
            return stripped.to_string();
        }
    }
    
    path_str.to_string()
}

/// Extracts metadata from an image file
pub fn extract_metadata(path: &Path) -> Result<Photo, String> {
    // Get file metadata
    let file_metadata = fs::metadata(path)
        .map_err(|e| format!("Failed to read file metadata: {}", e))?;
    
    let size = file_metadata.len();
    
    // Get modification time as fallback for date_created
    let modified = file_metadata
        .modified()
        .map_err(|e| format!("Failed to read modification time: {}", e))?;
    
    let date_created = modified
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    
    // Extract year and month from date
    let datetime = DateTime::<Utc>::from(modified);
    let year = Some(datetime.year());
    let month = Some(datetime.month());
    
    // Try to read image dimensions
    let (width, height) = match read_image_dimensions(path) {
        Ok((w, h)) => (w, h),
        Err(e) => {
            eprintln!("Warning: Could not read dimensions for {:?}: {}", path, e);
            (0, 0)
        }
    };
    
    // Skip EXIF extraction during initial scan for performance
    // EXIF can be extracted later when viewing individual photos
    let exif = None;
    
    // Check if it's a RAW file
    let is_raw = RawProcessor::is_raw_file(path);
    let raw_format = if is_raw {
        RawProcessor::get_format_name(path)
    } else {
        None
    };
    
    // Extract dominant colors (optional, may fail for some images)
    // NOTE: Color extraction is DISABLED during initial scan for performance
    // Colors will be extracted via the reindex_colors command when needed
    let dominant_colors = None;
    
    // Extract country from GPS coordinates if available
    // Note: We don't extract location during initial indexing to avoid slowing down the scan
    // Location data will be extracted via the reindex_locations command
    let (country, country_name) = (None, None);
    
    // Calculate aspect ratio (width / height)
    let aspect_ratio = if height > 0 {
        width as f64 / height as f64
    } else {
        1.0 // Default to square if height is 0
    };
    
    Ok(Photo {
        path: normalize_path_string(path),
        date_created,
        width,
        height,
        size,
        year,
        month,
        exif,
        is_raw,
        raw_format,
        dominant_colors,
        country,
        country_name,
        aspect_ratio,
        rating: 0, // Default to unrated
        tags: None, // No tags on initial scan
    })
}

/// Extracts EXIF data from an image
pub fn extract_exif(path: &Path) -> Result<ExifData, String> {
    let file = fs::File::open(path)
        .map_err(|e| format!("Failed to open file for EXIF: {}", e))?;
    
    let mut bufreader = std::io::BufReader::new(&file);
    let exifreader = Reader::new();
    let exif = exifreader
        .read_from_container(&mut bufreader)
        .map_err(|e| format!("Failed to read EXIF: {}", e))?;
    
    // Extract common EXIF fields
    let camera_make = exif
        .get_field(Tag::Make, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let camera_model = exif
        .get_field(Tag::Model, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let iso = exif
        .get_field(Tag::PhotographicSensitivity, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let aperture = exif
        .get_field(Tag::FNumber, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let shutter_speed = exif
        .get_field(Tag::ExposureTime, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let focal_length = exif
        .get_field(Tag::FocalLength, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let gps_latitude = exif
        .get_field(Tag::GPSLatitude, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let gps_longitude = exif
        .get_field(Tag::GPSLongitude, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let gps_latitude_ref = exif
        .get_field(Tag::GPSLatitudeRef, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    let gps_longitude_ref = exif
        .get_field(Tag::GPSLongitudeRef, In::PRIMARY)
        .map(|f| f.display_value().to_string());
    
    Ok(ExifData {
        camera_make,
        camera_model,
        iso,
        aperture,
        shutter_speed,
        focal_length,
        gps_latitude,
        gps_longitude,
        gps_latitude_ref,
        gps_longitude_ref,
    })
}

/// Reads image dimensions without loading the entire image
/// Uses imagesize crate which reads from headers only (fast!)
fn read_image_dimensions(path: &Path) -> Result<(u32, u32), String> {
    let size = imagesize::size(path)
        .map_err(|e| format!("Failed to read image dimensions: {}", e))?;
    
    Ok((size.width as u32, size.height as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    
    #[test]
    fn test_extract_metadata_invalid_path() {
        let path = PathBuf::from("nonexistent.jpg");
        let result = extract_metadata(&path);
        assert!(result.is_err());
    }
}
