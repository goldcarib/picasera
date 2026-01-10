use crate::models::RgbColor;
use image::{DynamicImage, GenericImageView};
use std::collections::HashMap;
use std::path::Path;

/// Extracts dominant colors from an image using a simple k-means-like approach
/// Returns up to 5 dominant colors sorted by frequency
/// PERFORMANCE OPTIMIZATION: Uses cached thumbnails when available to avoid reading large original files
pub fn extract_dominant_colors(path: &Path, max_colors: usize) -> Result<Vec<RgbColor>, String> {
   
    // Try to use cached thumbnail first for much better performance
    let img = if let Ok(Some(thumbnail_path)) = crate::cache::get_cached_thumbnail(&path.to_string_lossy()) {
        // Use cached thumbnail - much faster than original file
        image::open(&thumbnail_path)
            .map_err(|e| format!("Failed to open cached thumbnail for color extraction: {}", e))?
    } else {
        // Fallback to original file if no thumbnail available
        let img = image::open(path)
            .map_err(|e| format!("Failed to open image for color extraction: {}", e))?;
         // If the image is tiny, it's probably an icon
        if img.width() < 100 || img.height() < 100 {
            return Err("Image dimensions too small for color extraction".into());
        }
        // Resize to max 200x200 for faster processing (same as thumbnail size)
        resize_for_analysis(&img)
    };
    
    // Sample pixels and quantize colors (img is already resized if from thumbnail)
    let color_histogram = build_color_histogram(&img);
    
    // Get top N colors by frequency
    let dominant_colors = get_top_colors(color_histogram, max_colors);
    
    Ok(dominant_colors)
}

/// Resize image to reasonable size for color analysis
fn resize_for_analysis(img: &DynamicImage) -> DynamicImage {
    let (width, height) = img.dimensions();
    let max_dimension = 200;
    
    if width > max_dimension || height > max_dimension {
        img.thumbnail(max_dimension, max_dimension)
    } else {
        img.clone()
    }
}

/// Build a histogram of quantized colors
fn build_color_histogram(img: &DynamicImage) -> HashMap<RgbColor, u32> {
    let mut histogram: HashMap<RgbColor, u32> = HashMap::new();
    
    // Sample every pixel (image is already small)
    for (_x, _y, pixel) in img.pixels() {
        // Quantize color to reduce palette (group similar colors)
        let quantized = quantize_color(pixel[0], pixel[1], pixel[2]);
        
        *histogram.entry(quantized).or_insert(0) += 1;
    }
    
    histogram
}

/// Quantize RGB color to reduce palette size
/// Groups colors into buckets (e.g., 0-31, 32-63, etc.)
fn quantize_color(r: u8, g: u8, b: u8) -> RgbColor {
    const BUCKET_SIZE: u8 = 32; // 256 / 32 = 8 buckets per channel
    
    RgbColor {
        r: (r / BUCKET_SIZE) * BUCKET_SIZE,
        g: (g / BUCKET_SIZE) * BUCKET_SIZE,
        b: (b / BUCKET_SIZE) * BUCKET_SIZE,
    }
}

/// Get top N colors by frequency, excluding very dark/light colors
fn get_top_colors(histogram: HashMap<RgbColor, u32>, max_colors: usize) -> Vec<RgbColor> {
    let mut color_counts: Vec<(RgbColor, u32)> = histogram.into_iter().collect();
    
    // Filter out very dark (near black) and very light (near white) colors
    color_counts.retain(|(color, _count)| {
        let brightness = (color.r as u32 + color.g as u32 + color.b as u32) / 3;
        brightness > 30 && brightness < 225 // Exclude very dark and very light
    });
    
    // Sort by frequency (descending)
    color_counts.sort_by(|a, b| b.1.cmp(&a.1));
    
    // Take top N colors
    color_counts
        .into_iter()
        .take(max_colors)
        .map(|(color, _count)| color)
        .collect()
}

/// Calculate color distance using simple Euclidean distance in RGB space
/// Returns a value from 0 (identical) to ~441 (opposite corners of RGB cube)
pub fn color_distance(c1: &RgbColor, c2: &RgbColor) -> f32 {
    let dr = (c1.r as f32 - c2.r as f32).powi(2);
    let dg = (c1.g as f32 - c2.g as f32).powi(2);
    let db = (c1.b as f32 - c2.b as f32).powi(2);
    
    (dr + dg + db).sqrt()
}

/// Check if a photo matches a target color within a threshold
/// threshold: 0-100, where lower is more strict
pub fn matches_color(photo_colors: &[RgbColor], target_color: &RgbColor, threshold: f32) -> bool {
    // Convert threshold (0-100) to distance (0-441)
    let max_distance = (threshold / 100.0) * 150.0; // Scale to reasonable range
    
    photo_colors.iter().any(|color| {
        color_distance(color, target_color) <= max_distance
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_quantize_color() {
        let color = quantize_color(45, 128, 200);
        assert_eq!(color.r, 32);  // 45 / 32 = 1, 1 * 32 = 32
        assert_eq!(color.g, 128); // 128 / 32 = 4, 4 * 32 = 128
        assert_eq!(color.b, 192); // 200 / 32 = 6, 6 * 32 = 192
    }
    
    #[test]
    fn test_color_distance() {
        let c1 = RgbColor { r: 255, g: 0, b: 0 };
        let c2 = RgbColor { r: 255, g: 0, b: 0 };
        assert_eq!(color_distance(&c1, &c2), 0.0);
        
        let c3 = RgbColor { r: 0, g: 0, b: 0 };
        let distance = color_distance(&c1, &c3);
        assert!(distance > 0.0);
    }
    
    #[test]
    fn test_matches_color() {
        let photo_colors = vec![
            RgbColor { r: 255, g: 0, b: 0 },
            RgbColor { r: 0, g: 255, b: 0 },
        ];
        
        let red = RgbColor { r: 250, g: 5, b: 5 };
        assert!(matches_color(&photo_colors, &red, 50.0));
        
        let blue = RgbColor { r: 0, g: 0, b: 255 };
        assert!(!matches_color(&photo_colors, &blue, 10.0));
    }
}
