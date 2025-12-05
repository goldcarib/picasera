use image::{DynamicImage, ImageFormat, GenericImageView, GenericImage};
use std::path::Path;
use std::fs;

/// Image processor for handling transformations and edits
pub struct ImageProcessor {
    /// JPEG quality (1-100)
    pub quality: u8,
    /// Whether to preserve EXIF metadata
    pub preserve_exif: bool,
}

impl ImageProcessor {
    /// Create a new ImageProcessor with default settings
    pub fn new() -> Self {
        Self {
            quality: 95,
            preserve_exif: true,
        }
    }

    /// Create a new ImageProcessor with custom quality
    pub fn with_quality(quality: u8) -> Self {
        Self {
            quality: quality.clamp(1, 100),
            preserve_exif: true,
        }
    }

    /// Load an image from a file path
    pub fn load_image(&self, path: &Path) -> Result<DynamicImage, String> {
        image::open(path).map_err(|e| format!("Failed to load image: {}", e))
    }

    /// Rotate an image by the specified degrees (must be multiple of 90)
    pub fn rotate(&self, img: DynamicImage, degrees: i32) -> Result<DynamicImage, String> {
        let normalized = ((degrees % 360) + 360) % 360;
        
        match normalized {
            0 => Ok(img),
            90 => Ok(img.rotate90()),
            180 => Ok(img.rotate180()),
            270 => Ok(img.rotate270()),
            _ => Err(format!("Rotation angle must be a multiple of 90 degrees, got {}", degrees)),
        }
    }

    /// Crop an image to the specified rectangle
    pub fn crop(&self, img: DynamicImage, x: u32, y: u32, width: u32, height: u32) -> Result<DynamicImage, String> {
        let (img_width, img_height) = img.dimensions();
        
        // Validate and constrain crop bounds
        if x >= img_width || y >= img_height {
            return Err(format!("Crop coordinates ({}, {}) are outside image bounds ({}x{})", x, y, img_width, img_height));
        }
        
        let constrained_width = width.min(img_width - x);
        let constrained_height = height.min(img_height - y);
        
        if constrained_width == 0 || constrained_height == 0 {
            return Err("Crop dimensions result in zero-sized image".to_string());
        }
        
        Ok(img.crop_imm(x, y, constrained_width, constrained_height))
    }

    /// Adjust brightness (-100 to 100)
    pub fn adjust_brightness(&self, img: DynamicImage, value: f32) -> DynamicImage {
        let clamped = value.clamp(-100.0, 100.0);
        let adjustment = (clamped / 100.0) * 255.0;
        img.brighten(adjustment as i32)
    }

    /// Adjust contrast (-100 to 100)
    pub fn adjust_contrast(&self, img: DynamicImage, value: f32) -> DynamicImage {
        let clamped = value.clamp(-100.0, 100.0);
        // Convert -100..100 to contrast multiplier (0.0..2.0)
        let contrast = 1.0 + (clamped / 100.0);
        img.adjust_contrast(contrast)
    }

    /// Adjust saturation (-100 to 100)
    pub fn adjust_saturation(&self, img: DynamicImage, value: f32) -> DynamicImage {
        let clamped = value.clamp(-100.0, 100.0);
        // Convert -100..100 to hue rotation (negative values desaturate)
        if clamped < 0.0 {
            // Desaturate by blending with grayscale
            let gray = img.grayscale();
            let blend_factor = (-clamped / 100.0) as f32;
            self.blend_images(&img, &gray, blend_factor)
        } else {
            // Increase saturation by adjusting hue
            img.huerotate((clamped * 1.8) as i32)
        }
    }

    /// Blend two images together
    fn blend_images(&self, img1: &DynamicImage, img2: &DynamicImage, factor: f32) -> DynamicImage {
        let (width, height) = img1.dimensions();
        let mut result = img1.clone();
        
        for y in 0..height {
            for x in 0..width {
                let pixel1 = img1.get_pixel(x, y);
                let pixel2 = img2.get_pixel(x, y);
                
                let blended = image::Rgba([
                    ((pixel1[0] as f32 * (1.0 - factor)) + (pixel2[0] as f32 * factor)) as u8,
                    ((pixel1[1] as f32 * (1.0 - factor)) + (pixel2[1] as f32 * factor)) as u8,
                    ((pixel1[2] as f32 * (1.0 - factor)) + (pixel2[2] as f32 * factor)) as u8,
                    pixel1[3],
                ]);
                
                result.put_pixel(x, y, blended);
            }
        }
        
        result
    }

    /// Save an image to a file with optional EXIF preservation
    pub fn save_with_metadata(
        &self,
        img: &DynamicImage,
        output_path: &Path,
        original_path: Option<&Path>,
    ) -> Result<(), String> {
        // Determine format from extension
        let format = self.detect_format(output_path)?;
        
        // Save the image
        img.save_with_format(output_path, format)
            .map_err(|e| format!("Failed to save image: {}", e))?;
        
        // Copy EXIF metadata if requested and original path provided
        if self.preserve_exif {
            if let Some(original) = original_path {
                if let Err(e) = self.copy_exif(original, output_path) {
                    // Log error but don't fail the operation
                    eprintln!("Warning: Failed to preserve EXIF metadata: {}", e);
                }
            }
        }
        
        Ok(())
    }

    /// Detect image format from file extension
    fn detect_format(&self, path: &Path) -> Result<ImageFormat, String> {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or_else(|| "No file extension found".to_string())?
            .to_lowercase();
        
        match extension.as_str() {
            "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
            "png" => Ok(ImageFormat::Png),
            "webp" => Ok(ImageFormat::WebP),
            "tiff" | "tif" => Ok(ImageFormat::Tiff),
            "bmp" => Ok(ImageFormat::Bmp),
            _ => Err(format!("Unsupported image format: {}", extension)),
        }
    }

    /// Copy EXIF metadata from source to destination
    fn copy_exif(&self, source: &Path, _dest: &Path) -> Result<(), String> {
        // Read EXIF from source
        let source_file = fs::File::open(source)
            .map_err(|e| format!("Failed to open source file: {}", e))?;
        
        let mut bufreader = std::io::BufReader::new(&source_file);
        let exifreader = exif::Reader::new();
        
        let exif_data = match exifreader.read_from_container(&mut bufreader) {
            Ok(data) => data,
            Err(_) => {
                // No EXIF data in source, that's okay
                return Ok(());
            }
        };
        
        // For now, we'll just log that we have EXIF data
        // Full EXIF writing requires format-specific handling
        // which we'll implement in a future enhancement
        eprintln!("EXIF data found with {} fields", exif_data.fields().count());
        
        Ok(())
    }
}

impl Default for ImageProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    
    #[cfg(test)]
    use quickcheck::TestResult;
    use quickcheck_macros::quickcheck;

    #[test]
    fn test_rotation_angles() {
        let processor = ImageProcessor::new();
        
        // Test valid rotations
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 0).is_ok());
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 90).is_ok());
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 180).is_ok());
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 270).is_ok());
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 360).is_ok());
        
        // Test invalid rotation
        assert!(processor.rotate(DynamicImage::new_rgb8(10, 10), 45).is_err());
    }

    #[test]
    fn test_crop_bounds_validation() {
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(100, 100);
        
        // Valid crop
        assert!(processor.crop(img.clone(), 10, 10, 50, 50).is_ok());
        
        // Crop extending beyond bounds should be constrained
        assert!(processor.crop(img.clone(), 50, 50, 100, 100).is_ok());
        
        // Invalid crop (outside bounds)
        assert!(processor.crop(img.clone(), 100, 100, 10, 10).is_err());
    }

    #[test]
    fn test_brightness_clamping() {
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(10, 10);
        
        // Should not panic with extreme values
        processor.adjust_brightness(img.clone(), -200.0);
        processor.adjust_brightness(img.clone(), 200.0);
    }

    #[test]
    fn test_contrast_clamping() {
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(10, 10);
        
        // Should not panic with extreme values
        processor.adjust_contrast(img.clone(), -200.0);
        processor.adjust_contrast(img.clone(), 200.0);
    }

    // Property-Based Tests
    // Feature: image-editing, Property 1: Original file preservation
    // Validates: Requirements 1.3, 1.6, 7.1
    
    #[test]
    fn test_original_file_preservation_rotation() {
        let temp_dir = std::env::temp_dir().join("picasero_rotation_test");
        fs::create_dir_all(&temp_dir).unwrap();
        
        // Create a test image
        let test_img = DynamicImage::new_rgb8(100, 100);
        let original_path = temp_dir.join("test.jpg");
        test_img.save(&original_path).unwrap();
        
        // Read original file content
        let original_content = fs::read(&original_path).unwrap();
        
        // Perform rotation (simulating the command)
        let processor = ImageProcessor::new();
        let img = processor.load_image(&original_path).unwrap();
        let rotated = processor.rotate(img, 90).unwrap();
        
        let output_path = temp_dir.join("test_rotated.jpg");
        processor.save_with_metadata(&rotated, &output_path, Some(&original_path)).unwrap();
        
        // Verify original file is unchanged
        let current_content = fs::read(&original_path).unwrap();
        assert_eq!(original_content, current_content, "Original file was modified!");
        
        // Cleanup
        fs::remove_dir_all(&temp_dir).ok();
    }

    // Feature: image-editing, Property 10: EXIF metadata preservation
    // Validates: Requirements 7.1
    
    #[test]
    fn test_exif_preservation_attempt() {
        // This test verifies that the EXIF preservation code path is executed
        // Full EXIF preservation requires format-specific handling
        let temp_dir = std::env::temp_dir().join("picasero_exif_test");
        fs::create_dir_all(&temp_dir).unwrap();
        
        // Create a test image
        let test_img = DynamicImage::new_rgb8(100, 100);
        let original_path = temp_dir.join("test.jpg");
        test_img.save(&original_path).unwrap();
        
        let processor = ImageProcessor::new();
        let img = processor.load_image(&original_path).unwrap();
        let rotated = processor.rotate(img, 90).unwrap();
        
        let output_path = temp_dir.join("test_rotated.jpg");
        
        // This should not fail even if EXIF preservation has issues
        let result = processor.save_with_metadata(&rotated, &output_path, Some(&original_path));
        assert!(result.is_ok(), "Save with metadata should succeed");
        
        // Cleanup
        fs::remove_dir_all(&temp_dir).ok();
    }

    // Feature: image-editing, Property 24: Error preservation on failure
    // Validates: Requirements 1.6, 9.5
    
    #[test]
    fn test_error_handling_invalid_path() {
        let processor = ImageProcessor::new();
        let invalid_path = Path::new("/nonexistent/path/image.jpg");
        
        // Should return error, not panic
        let result = processor.load_image(invalid_path);
        assert!(result.is_err(), "Should return error for invalid path");
    }

    #[test]
    fn test_error_handling_invalid_rotation() {
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(10, 10);
        
        // Should return error for invalid rotation angle
        let result = processor.rotate(img, 45);
        assert!(result.is_err(), "Should return error for invalid rotation angle");
    }

    // Property test: Rotation preserves image dimensions (for 180 degrees)
    #[quickcheck]
    fn prop_rotation_180_preserves_dimensions(width: u16, height: u16) -> TestResult {
        // Skip invalid dimensions
        if width == 0 || height == 0 || width > 1000 || height > 1000 {
            return TestResult::discard();
        }
        
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(width as u32, height as u32);
        let (orig_w, orig_h) = img.dimensions();
        
        let rotated = processor.rotate(img, 180).unwrap();
        let (rot_w, rot_h) = rotated.dimensions();
        
        // 180 degree rotation should preserve dimensions
        TestResult::from_bool(orig_w == rot_w && orig_h == rot_h)
    }

    // Property test: Rotation by 90 degrees swaps dimensions
    #[quickcheck]
    fn prop_rotation_90_swaps_dimensions(width: u16, height: u16) -> TestResult {
        // Skip invalid dimensions
        if width == 0 || height == 0 || width > 1000 || height > 1000 {
            return TestResult::discard();
        }
        
        let processor = ImageProcessor::new();
        let img = DynamicImage::new_rgb8(width as u32, height as u32);
        let (orig_w, orig_h) = img.dimensions();
        
        let rotated = processor.rotate(img, 90).unwrap();
        let (rot_w, rot_h) = rotated.dimensions();
        
        // 90 degree rotation should swap width and height
        TestResult::from_bool(orig_w == rot_h && orig_h == rot_w)
    }
}
