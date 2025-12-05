use picasera_extension_api::*;
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use std::path::Path;

fn main() {
    run_extension(|input| {
        // Get settings from user (with defaults)
        let columns = input
            .settings
            .get("columns")
            .and_then(|v| v.as_u64())
            .unwrap_or(3) as u32;
        
        let spacing = input
            .settings
            .get("spacing")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as u32;
        
        let cell_size = input
            .settings
            .get("cell_size")
            .and_then(|v| v.as_u64())
            .unwrap_or(400) as u32;
        
        let background_color = input
            .settings
            .get("background_color")
            .and_then(|v| v.as_str())
            .unwrap_or("white");
        
        eprintln!("===========================================");
        eprintln!("Photo Collage Extension");
        eprintln!("===========================================");
        eprintln!("Creating collage from {} photos", input.photos.len());
        eprintln!("Grid: {} columns", columns);
        eprintln!("Cell size: {}x{} px", cell_size, cell_size);
        eprintln!("Spacing: {} px", spacing);
        eprintln!("Background: {}", background_color);
        eprintln!("===========================================");
        
        if input.photos.is_empty() {
            return Err("No photos provided".to_string());
        }
        
        // Load all images
        eprintln!("Loading images...");
        let mut images = Vec::new();
        for (i, photo) in input.photos.iter().enumerate() {
            eprintln!("  Loading {} of {}: {}", i + 1, input.photos.len(), photo.path);
            match image::open(&photo.path) {
                Ok(img) => images.push(img),
                Err(e) => {
                    eprintln!("  ✗ Failed to load: {}", e);
                    return Err(format!("Failed to load {}: {}", photo.path, e));
                }
            }
        }
        
        // Create collage
        eprintln!("Creating collage...");
        let collage = create_collage(&images, columns, cell_size, spacing, background_color)?;
        
        // Determine output path (save next to first photo)
        let first_photo_path = Path::new(&input.photos[0].path);
        let parent = first_photo_path
            .parent()
            .ok_or_else(|| "No parent directory".to_string())?;
        
        let output_path = parent.join("collage.jpg");
        
        eprintln!("Saving collage to: {}", output_path.display());
        collage
            .save(&output_path)
            .map_err(|e| format!("Failed to save collage: {}", e))?;
        
        eprintln!("===========================================");
        eprintln!("Collage created successfully!");
        eprintln!("Output: {}", output_path.display());
        eprintln!("===========================================");
        
        Ok(ExtensionOutput {
            success: true,
            message: Some(format!(
                "Created collage from {} photos",
                input.photos.len()
            )),
            created_files: vec![output_path.to_string_lossy().to_string()],
            modified_files: vec![],
            data: None,
        })
    });
}

fn create_collage(
    images: &[DynamicImage],
    columns: u32,
    cell_size: u32,
    spacing: u32,
    background_color: &str,
) -> Result<DynamicImage, String> {
    let rows = (images.len() as u32 + columns - 1) / columns;
    
    let width = columns * cell_size + (columns + 1) * spacing;
    let height = rows * cell_size + (rows + 1) * spacing;
    
    eprintln!("  Collage size: {}x{} px", width, height);
    eprintln!("  Grid: {} rows x {} columns", rows, columns);
    
    // Parse background color
    let bg_color = parse_color(background_color);
    
    // Create canvas
    let mut canvas: RgbaImage = ImageBuffer::from_pixel(width, height, bg_color);
    
    // Place each image
    for (i, img) in images.iter().enumerate() {
        let row = (i as u32) / columns;
        let col = (i as u32) % columns;
        
        let x = col * cell_size + (col + 1) * spacing;
        let y = row * cell_size + (row + 1) * spacing;
        
        eprintln!("  Placing image {} at ({}, {})", i + 1, x, y);
        
        // Resize image to fit cell
        let resized = img.resize_to_fill(
            cell_size,
            cell_size,
            image::imageops::FilterType::Lanczos3,
        );
        
        // Overlay on canvas
        image::imageops::overlay(&mut canvas, &resized.to_rgba8(), x as i64, y as i64);
    }
    
    Ok(DynamicImage::ImageRgba8(canvas))
}

fn parse_color(color: &str) -> Rgba<u8> {
    match color.to_lowercase().as_str() {
        "white" => Rgba([255, 255, 255, 255]),
        "black" => Rgba([0, 0, 0, 255]),
        "gray" | "grey" => Rgba([128, 128, 128, 255]),
        "red" => Rgba([255, 0, 0, 255]),
        "green" => Rgba([0, 255, 0, 255]),
        "blue" => Rgba([0, 0, 255, 255]),
        _ => Rgba([255, 255, 255, 255]), // Default to white
    }
}
