use picasera_extension_api::*;
use image::{ImageFormat, DynamicImage, ImageError};
use std::path::{Path, PathBuf};
use std::fs::File;

fn main() {
    run_extension(|input| {
        // Get settings from user (with defaults)
        let output_format = input
            .settings
            .get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("jpeg");
        
        let quality = input
            .settings
            .get("quality")
            .and_then(|v| v.as_u64())
            .unwrap_or(90) as u8;
        
        let resize_width = input
            .settings
            .get("resize_width")
            .and_then(|v| v.as_u64())
            .map(|v| v as u32);
        
        let output_folder = input
            .settings
            .get("output_folder")
            .and_then(|v| v.as_str());
        
        eprintln!("===========================================");
        eprintln!("Batch Converter Extension");
        eprintln!("===========================================");
        eprintln!("Converting {} photos to {}", input.photos.len(), output_format);
        eprintln!("Quality: {}%", quality);
        if let Some(width) = resize_width {
            eprintln!("Resize width: {}px", width);
        }
        if let Some(folder) = output_folder {
            if folder == "source" {
                eprintln!("Output: Same folder as originals");
            } else {
                eprintln!("Output folder: {}", folder);
            }
        }
        eprintln!("===========================================");
        
        let mut created_files = Vec::new();
        let mut errors = Vec::new();
        
        // Process each photo
        for (i, photo) in input.photos.iter().enumerate() {
            eprintln!("Processing {} of {}: {}", i + 1, input.photos.len(), photo.path);
            
            match convert_photo(
                &photo.path,
                output_format,
                quality,
                resize_width,
                output_folder,
            ) {
                Ok(output_path) => {
                    eprintln!("  ✓ Created: {}", output_path);
                    created_files.push(output_path);
                }
                Err(e) => {
                    eprintln!("  ✗ Failed: {}", e);
                    errors.push(format!("{}: {}", photo.path, e));
                }
            }
        }
        
        eprintln!("===========================================");
        eprintln!("Conversion complete!");
        eprintln!("Success: {}", created_files.len());
        eprintln!("Failed: {}", errors.len());
        eprintln!("===========================================");
        
        // Return results
        let success = errors.is_empty();
        let message = if success {
            format!("Successfully converted {} photos to {}", created_files.len(), output_format.to_uppercase())
        } else {
            format!(
                "Converted {} photos, {} failed",
                created_files.len(),
                errors.len()
            )
        };
        
        Ok(ExtensionOutput {
            success,
            message: Some(message),
            created_files,
            modified_files: vec![],
            data: if errors.is_empty() {
                None
            } else {
                Some(serde_json::json!({ "errors": errors }))
            },
        })
    });
}

fn convert_photo(
    input_path: &str,
    output_format: &str,
    quality: u8,
    resize_width: Option<u32>,
    output_folder: Option<&str>,
) -> Result<String, String> {
    // Load image
    let img = image::open(input_path)
        .map_err(|e| format!("Failed to open image: {}", e))?;
    
    // Resize if requested
    let img = if let Some(width) = resize_width {
        let aspect_ratio = img.height() as f32 / img.width() as f32;
        let height = (width as f32 * aspect_ratio) as u32;
        eprintln!("  Resizing to {}x{}", width, height);
        img.resize(width, height, image::imageops::FilterType::Lanczos3)
    } else {
        img
    };
    
    // Determine output path
    let input_path = Path::new(input_path);
    let file_stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Invalid filename".to_string())?;
    
    // Determine output directory
    let output_dir = if let Some(folder) = output_folder {
        if folder == "source" || folder.is_empty() {
            // Use same directory as input
            input_path
                .parent()
                .ok_or_else(|| "No parent directory".to_string())?
                .to_path_buf()
        } else {
            // Use specified output folder
            PathBuf::from(folder)
        }
    } else {
        // Default to source directory
        input_path
            .parent()
            .ok_or_else(|| "No parent directory".to_string())?
            .to_path_buf()
    };
    
    let output_filename = format!("{}_converted.{}", file_stem, output_format);
    let output_path = output_dir.join(output_filename);
    
    // Save with format-specific options
    match output_format {
        "jpeg" | "jpg" => {
            save_jpeg(&img, &output_path, quality)?;
        }
        "png" => {
            img.save_with_format(&output_path, ImageFormat::Png)
                .map_err(|e| format!("Failed to save PNG: {}", e))?;
        }
        "webp" => {
            img.save_with_format(&output_path, ImageFormat::WebP)
                .map_err(|e| format!("Failed to save WebP: {}", e))?;
        }
        "bmp" => {
            img.save_with_format(&output_path, ImageFormat::Bmp)
                .map_err(|e| format!("Failed to save BMP: {}", e))?;
        }
        "tiff" | "tif" => {
            img.save_with_format(&output_path, ImageFormat::Tiff)
                .map_err(|e| format!("Failed to save TIFF: {}", e))?;
        }
        _ => {
            return Err(format!("Unsupported format: {}", output_format));
        }
    }
    
    Ok(output_path.to_string_lossy().to_string())
}

fn save_jpeg(img: &DynamicImage, path: &PathBuf, quality: u8) -> Result<(), String> {
    use image::codecs::jpeg::JpegEncoder;
    
    let file = File::create(path)
        .map_err(|e| format!("Failed to create file: {}", e))?;
    
    let mut encoder = JpegEncoder::new_with_quality(file, quality);
    
    let color = img.color();
    encoder
        .encode(
            img.as_bytes(),
            img.width(),
            img.height(),
            color,
        )
        .map_err(|e| format!("Failed to encode JPEG: {}", e))?;
    
    Ok(())
}
