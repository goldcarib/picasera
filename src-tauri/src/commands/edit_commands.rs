use std::path::Path;
use crate::image_processor::ImageProcessor;
use crate::filename_generator::FilenameGenerator;
use crate::color_grading::{ColorGradingParams, apply_all_color_grading, LUT3D};

/// Rotates an image by the specified degrees and saves as a new file
/// 
/// # Arguments
/// * `photo_path` - Path to the source image
/// * `degrees` - Rotation angle (must be multiple of 90)
/// 
/// # Returns
/// * `Ok(String)` - Path to the newly created rotated image
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn rotate_image_command(photo_path: String, degrees: i32) -> Result<String, String> {
    let source_path = Path::new(&photo_path);
    
    // Validate source exists
    if !source_path.exists() {
        return Err(format!("Source file not found: {}", photo_path));
    }
    
    // Validate rotation angle
    if degrees % 90 != 0 {
        return Err(format!("Rotation angle must be a multiple of 90 degrees, got {}", degrees));
    }
    
    // Create image processor
    let processor = ImageProcessor::new();
    
    // Load image
    let img = processor.load_image(source_path)?;
    
    // Rotate image
    let rotated = processor.rotate(img, degrees)?;
    
    // Generate unique output filename
    let output_path = FilenameGenerator::generate_unique_edited_name(source_path, "rotated");
    
    // Save with EXIF metadata preservation
    processor.save_with_metadata(&rotated, &output_path, Some(source_path))?;
    
    Ok(output_path.to_string_lossy().to_string())
}

/// Crops an image to the specified rectangle and saves as a new file
/// 
/// # Arguments
/// * `photo_path` - Path to the source image
/// * `x` - X coordinate of crop rectangle
/// * `y` - Y coordinate of crop rectangle
/// * `width` - Width of crop rectangle
/// * `height` - Height of crop rectangle
/// 
/// # Returns
/// * `Ok(String)` - Path to the newly created cropped image
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn crop_image_command(
    photo_path: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<String, String> {
    let source_path = Path::new(&photo_path);
    
    // Validate source exists
    if !source_path.exists() {
        return Err(format!("Source file not found: {}", photo_path));
    }
    
    // Create image processor
    let processor = ImageProcessor::new();
    
    // Load image
    let img = processor.load_image(source_path)?;
    
    // Crop image (bounds validation happens inside)
    let cropped = processor.crop(img, x, y, width, height)?;
    
    // Generate unique output filename
    let output_path = FilenameGenerator::generate_unique_edited_name(source_path, "cropped");
    
    // Save with EXIF metadata preservation
    processor.save_with_metadata(&cropped, &output_path, Some(source_path))?;
    
    Ok(output_path.to_string_lossy().to_string())
}

/// Applies filters to an image and saves as a new file
/// 
/// # Arguments
/// * `photo_path` - Path to the source image
/// * `brightness` - Brightness adjustment (-100 to 100)
/// * `contrast` - Contrast adjustment (-100 to 100)
/// * `saturation` - Saturation adjustment (-100 to 100)
/// 
/// # Returns
/// * `Ok(String)` - Path to the newly created filtered image
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn apply_filters_command(
    photo_path: String,
    brightness: f32,
    contrast: f32,
    saturation: f32,
) -> Result<String, String> {
    let source_path = Path::new(&photo_path);
    
    // Validate source exists
    if !source_path.exists() {
        return Err(format!("Source file not found: {}", photo_path));
    }
    
    // Create image processor
    let processor = ImageProcessor::new();
    
    // Load image
    let mut img = processor.load_image(source_path)?;
    
    // Apply all filters in sequence
    if brightness != 0.0 {
        img = processor.adjust_brightness(img, brightness);
    }
    if contrast != 0.0 {
        img = processor.adjust_contrast(img, contrast);
    }
    if saturation != 0.0 {
        img = processor.adjust_saturation(img, saturation);
    }
    
    // Generate unique output filename
    let output_path = FilenameGenerator::generate_unique_edited_name(source_path, "filtered");
    
    // Save with EXIF metadata preservation
    processor.save_with_metadata(&img, &output_path, Some(source_path))?;
    
    Ok(output_path.to_string_lossy().to_string())
}

/// Applies advanced color grading to an image and saves as a new file
/// 
/// # Arguments
/// * `photo_path` - Path to the source image
/// * `params` - Color grading parameters (HSL, curves, split toning, color wheels, LUT)
/// 
/// # Returns
/// * `Ok(String)` - Path to the newly created graded image
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn apply_color_grading_command(
    photo_path: String,
    params: ColorGradingParams,
) -> Result<String, String> {
    let source_path = Path::new(&photo_path);
    
    // Validate source exists
    if !source_path.exists() {
        return Err(format!("Source file not found: {}", photo_path));
    }
    
    // Create image processor
    let processor = ImageProcessor::new();
    
    // Load image
    let img = processor.load_image(source_path)?;
    
    // Load LUT if specified
    let lut = if let Some(_lut_path) = &params.lut_path {
        // For now, use identity LUT
        // TODO: Implement .cube file parsing
        Some(LUT3D::identity(33))
    } else {
        None
    };
    
    // Apply all color grading adjustments
    let graded = apply_all_color_grading(&img, &params, lut.as_ref());
    
    // Generate unique output filename
    let output_path = FilenameGenerator::generate_unique_edited_name(source_path, "graded");
    
    // Save with EXIF metadata preservation
    processor.save_with_metadata(&graded, &output_path, Some(source_path))?;
    
    Ok(output_path.to_string_lossy().to_string())
}
