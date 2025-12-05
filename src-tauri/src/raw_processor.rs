use image::{DynamicImage, GenericImageView, ImageBuffer, Rgb};
use std::path::Path;

/// List of supported RAW file extensions
pub const RAW_EXTENSIONS: &[&str] = &[
    "cr2", "cr3",           // Canon
    "nef", "nrw",          // Nikon
    "arw", "srf", "sr2",   // Sony
    "dng",                 // Adobe Digital Negative (universal)
    "raf",                 // Fujifilm
    "orf",                 // Olympus
    "rw2",                 // Panasonic
    "pef", "ptx",          // Pentax
    "3fr",                 // Hasselblad
    "fff",                 // Imacon
    "iiq",                 // Phase One
    "k25", "kdc",          // Kodak
    "mrw",                 // Minolta
    "raw", "rwl",          // Leica
    "x3f",                 // Sigma
];

pub struct RawProcessor;

impl RawProcessor {
    pub fn new() -> Self {
        Self
    }

    /// Check if a file is a RAW format based on extension
    pub fn is_raw_file(path: &Path) -> bool {
        if let Some(extension) = path.extension() {
            if let Some(ext_str) = extension.to_str() {
                return RAW_EXTENSIONS.contains(&ext_str.to_lowercase().as_str());
            }
        }
        false
    }

    /// Process a RAW file and return a DynamicImage
    pub fn process_raw(&self, path: &Path) -> Result<DynamicImage, String> {
        // Try to decode the RAW file
        let raw_image = rawloader::decode_file(path)
            .map_err(|e| format!("Failed to decode RAW file {}: {}", path.display(), e))?;

        // Get image dimensions
        let width = raw_image.width;
        let height = raw_image.height;

        // Convert to RGB data
        // rawloader provides data as RawImageData enum
        let raw_data = match raw_image.data {
            rawloader::RawImageData::Integer(data) => data,
            rawloader::RawImageData::Float(data) => {
                // Convert float data to u16
                data.iter().map(|&f| (f * 65535.0) as u16).collect()
            }
        };
        
        // Ensure we have RGB data (3 channels)
        if raw_data.len() != width * height * 3 {
            return Err(format!(
                "Unexpected RAW data size: expected {}, got {}",
                width * height * 3,
                raw_data.len()
            ));
        }

        let mut rgb_data = Vec::with_capacity(width * height * 3);

        // Convert from 16-bit to 8-bit RGB
        // This is a simple conversion - in a real application you'd want proper tone mapping
        for &value in &raw_data {
            // Simple 16-bit to 8-bit conversion (divide by 256)
            rgb_data.push((value >> 8) as u8);
        }

        // Create RGB image
        let rgb_image: ImageBuffer<Rgb<u8>, Vec<u8>> = 
            ImageBuffer::from_raw(width as u32, height as u32, rgb_data)
                .ok_or_else(|| "Failed to create RGB image from RAW data".to_string())?;

        Ok(DynamicImage::ImageRgb8(rgb_image))
    }

    /// Generate a thumbnail from a RAW file
    pub fn generate_raw_thumbnail(&self, path: &Path, max_size: u32) -> Result<DynamicImage, String> {
        // Process the RAW file
        let mut img = self.process_raw(path)?;

        // Resize to thumbnail size
        let (width, height) = img.dimensions();
        let (thumb_width, thumb_height) = if width > height {
            let ratio = max_size as f32 / width as f32;
            (max_size, (height as f32 * ratio) as u32)
        } else {
            let ratio = max_size as f32 / height as f32;
            ((width as f32 * ratio) as u32, max_size)
        };

        img = img.resize(
            thumb_width,
            thumb_height,
            image::imageops::FilterType::Lanczos3,
        );

        Ok(img)
    }

    /// Get RAW file format name from extension
    pub fn get_format_name(path: &Path) -> Option<String> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| {
                let ext_lower = ext.to_lowercase();
                match ext_lower.as_str() {
                    "cr2" | "cr3" => Some("Canon RAW"),
                    "nef" | "nrw" => Some("Nikon RAW"),
                    "arw" | "srf" | "sr2" => Some("Sony RAW"),
                    "dng" => Some("Adobe DNG"),
                    "raf" => Some("Fujifilm RAW"),
                    "orf" => Some("Olympus RAW"),
                    "rw2" => Some("Panasonic RAW"),
                    "pef" | "ptx" => Some("Pentax RAW"),
                    "3fr" => Some("Hasselblad RAW"),
                    "fff" => Some("Imacon RAW"),
                    "iiq" => Some("Phase One RAW"),
                    "k25" | "kdc" => Some("Kodak RAW"),
                    "mrw" => Some("Minolta RAW"),
                    "raw" | "rwl" => Some("Leica RAW"),
                    "x3f" => Some("Sigma RAW"),
                    _ => None,
                }
                .map(|s| s.to_string())
            })
    }
}

impl Default for RawProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_is_raw_file() {
        assert!(RawProcessor::is_raw_file(Path::new("photo.cr2")));
        assert!(RawProcessor::is_raw_file(Path::new("photo.NEF")));
        assert!(RawProcessor::is_raw_file(Path::new("photo.dng")));
        assert!(!RawProcessor::is_raw_file(Path::new("photo.jpg")));
        assert!(!RawProcessor::is_raw_file(Path::new("photo.png")));
    }

    #[test]
    fn test_get_format_name() {
        assert_eq!(
            RawProcessor::get_format_name(Path::new("photo.cr2")),
            Some("Canon RAW".to_string())
        );
        assert_eq!(
            RawProcessor::get_format_name(Path::new("photo.nef")),
            Some("Nikon RAW".to_string())
        );
        assert_eq!(
            RawProcessor::get_format_name(Path::new("photo.dng")),
            Some("Adobe DNG".to_string())
        );
        assert_eq!(
            RawProcessor::get_format_name(Path::new("photo.jpg")),
            None
        );
    }
}
