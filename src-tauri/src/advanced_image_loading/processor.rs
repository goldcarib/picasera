use crate::advanced_image_loading::{ImageFormat, ImageSize, DecoderFactory};
use image::{DynamicImage, ImageFormat as ImageCrateFormat};
use std::io::Cursor;
use std::path::Path;

/// Image processing pipeline for resizing, format conversion, and optimization
pub struct ImageProcessor {
    decoder_factory: DecoderFactory,
}

impl ImageProcessor {
    pub fn new() -> Self {
        Self {
            decoder_factory: DecoderFactory::new(),
        }
    }
    
    /// Process image from file path to target size and format
    pub fn process_image(
        &self,
        path: &Path,
        target_size: ImageSize,
        output_format: ImageFormat,
    ) -> Result<Vec<u8>, String> {
        // Read file data
        let file_data = std::fs::read(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        // Decode with optimal decoder and target size
        let image = self.decoder_factory.decode_with_size(path, &file_data, target_size)?;
        
        // Apply EXIF orientation correction (simplified for now)
        let corrected_image = self.apply_orientation_correction(image, path)?;
        
        // Convert to target format
        self.encode_image(corrected_image, output_format)
    }
    
    /// Apply EXIF orientation correction (simplified implementation)
    fn apply_orientation_correction(&self, image: DynamicImage, _path: &Path) -> Result<DynamicImage, String> {
        // TODO: Integrate with existing EXIF parsing from kamadak-exif crate
        // For now, return image as-is
        Ok(image)
    }
    
    /// Encode image to target format with optimization
    fn encode_image(&self, image: DynamicImage, format: ImageFormat) -> Result<Vec<u8>, String> {
        let mut buffer = Vec::new();
        let mut cursor = Cursor::new(&mut buffer);
        
        match format {
            ImageFormat::Webp => {
                // Use WebP for cache storage with high quality
                image.write_to(&mut cursor, ImageCrateFormat::WebP)
                    .map_err(|e| format!("Failed to encode WebP: {}", e))?;
            }
            ImageFormat::Jpeg => {
                // Use JPEG with quality optimization
                image.write_to(&mut cursor, ImageCrateFormat::Jpeg)
                    .map_err(|e| format!("Failed to encode JPEG: {}", e))?;
            }
            ImageFormat::Png => {
                image.write_to(&mut cursor, ImageCrateFormat::Png)
                    .map_err(|e| format!("Failed to encode PNG: {}", e))?;
            }
            _ => {
                // Default to WebP for cache storage
                image.write_to(&mut cursor, ImageCrateFormat::WebP)
                    .map_err(|e| format!("Failed to encode to WebP: {}", e))?;
            }
        }
        
        Ok(buffer)
    }
    
    /// Get optimal cache format for storage
    pub fn get_cache_format(&self, original_format: ImageFormat, size: ImageSize) -> ImageFormat {
        match size {
            ImageSize::Thumbnail | ImageSize::Preview => {
                // Use WebP for thumbnails and previews for better compression
                ImageFormat::Webp
            }
            ImageSize::Full => {
                // Keep original format for full resolution
                original_format
            }
        }
    }
    
    /// Calculate target dimensions for size tier
    pub fn calculate_target_dimensions(&self, original_width: u32, original_height: u32, target_size: ImageSize) -> (u32, u32) {
        let max_dimension = match target_size {
            ImageSize::Thumbnail => 400,
            ImageSize::Preview => 1080,
            ImageSize::Full => return (original_width, original_height),
        };
        
        if original_width <= max_dimension && original_height <= max_dimension {
            return (original_width, original_height);
        }
        
        let aspect_ratio = original_width as f32 / original_height as f32;
        
        if original_width > original_height {
            let new_width = max_dimension;
            let new_height = (new_width as f32 / aspect_ratio) as u32;
            (new_width, new_height)
        } else {
            let new_height = max_dimension;
            let new_width = (new_height as f32 * aspect_ratio) as u32;
            (new_width, new_height)
        }
    }
    
    /// Check if TurboJPEG is available for performance optimization
    pub fn is_turbojpeg_available(&self) -> bool {
        self.decoder_factory.is_turbojpeg_available()
    }
}

impl Default for ImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}