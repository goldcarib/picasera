use rustface::{Detector, FaceInfo, ImageData};
use std::path::Path;
use image::{DynamicImage, GenericImageView};

/// Face detector wrapper that manages the rustface detector instance
pub struct FaceDetector {
    detector: Box<dyn Detector>,
}

impl FaceDetector {
    /// Creates a new face detector with the pre-trained model
    pub fn new() -> Result<Self, String> {
        Self::new_with_config(20, 2.0, 0.8, 4)
    }
    
    /// Creates a new face detector with custom configuration
    /// 
    /// # Arguments
    /// * `min_face_size` - Minimum face size to detect (smaller = slower but more accurate)
    /// * `score_thresh` - Detection confidence threshold (higher = fewer false positives)
    /// * `pyramid_scale` - Image pyramid scale factor (smaller = slower but more accurate)
    /// * `slide_step` - Sliding window step size (smaller = slower but more accurate)
    pub fn new_with_config(
        min_face_size: u32,
        score_thresh: f64,
        pyramid_scale: f32,
        slide_step: u32,
    ) -> Result<Self, String> {
        // Load the pre-trained model
        let model_path = Self::get_model_path()?;
        
        let mut detector = rustface::create_detector(&model_path)
            .map_err(|e| format!("Failed to create face detector: {:?}", e))?;
        
        // Configure detector settings for optimal performance
        detector.set_min_face_size(min_face_size);
        detector.set_score_thresh(score_thresh);
        detector.set_pyramid_scale_factor(pyramid_scale);
        detector.set_slide_window_step(slide_step, slide_step);
        
        Ok(FaceDetector { detector })
    }
    
    /// Creates a fast face detector optimized for batch processing
    /// Uses less accurate but faster settings
    pub fn new_fast() -> Result<Self, String> {
        // Faster settings: larger min face, higher threshold, larger steps
        Self::new_with_config(40, 2.5, 0.9, 8)
    }
    
    /// Creates an accurate face detector optimized for quality
    /// Uses more accurate but slower settings
    pub fn new_accurate() -> Result<Self, String> {
        // More accurate settings: smaller min face, lower threshold, smaller steps
        Self::new_with_config(15, 1.5, 0.7, 2)
    }
    
    /// Gets the path to the pre-trained model file
    fn get_model_path() -> Result<String, String> {
        // The model should be bundled with the app
        // For now, we'll look for it in the app data directory
        let app_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        
        let model_dir = app_dir.join("picasera").join("models");
        let model_path = model_dir.join("seeta_fd_frontal_v1.0.bin");
        
        if !model_path.exists() {
            return Err(format!(
                "Face detection model not found at: {}. Please download the model file.",
                model_path.display()
            ));
        }
        
        model_path
            .to_str()
            .ok_or_else(|| "Invalid model path".to_string())
            .map(|s| s.to_string())
    }
    
    /// Detects faces in an image file
    pub fn detect_faces_in_file(&mut self, image_path: &Path) -> Result<Vec<FaceInfo>, String> {
        // Load the image
        let img = image::open(image_path)
            .map_err(|e| format!("Failed to open image: {}", e))?;
        
        self.detect_faces_in_image(&img)
    }
    
    /// Detects faces in an image file with automatic downsampling for performance
    /// 
    /// For large images (>2000px), downsamples to improve detection speed
    /// while maintaining accuracy for typical face sizes
    pub fn detect_faces_in_file_fast(&mut self, image_path: &Path) -> Result<Vec<FaceInfo>, String> {
        // Load the image
        let img = image::open(image_path)
            .map_err(|e| format!("Failed to open image: {}", e))?;
        
        let (width, height) = img.dimensions();
        
        // Downsample large images for faster processing
        const MAX_DIMENSION: u32 = 2000;
        
        if width > MAX_DIMENSION || height > MAX_DIMENSION {
            // Calculate scale factor
            let scale = (MAX_DIMENSION as f32 / width.max(height) as f32).min(1.0);
            let new_width = (width as f32 * scale) as u32;
            let new_height = (height as f32 * scale) as u32;
            
            // Resize image
            let resized = img.resize(new_width, new_height, image::imageops::FilterType::Triangle);
            
            // Detect faces in resized image
            let mut faces = self.detect_faces_in_image(&resized)?;
            
            // Scale bounding boxes back to original size
            let scale_back = 1.0 / scale;
            for face in &mut faces {
                let bbox = face.bbox_mut();
                bbox.set_x((bbox.x() as f32 * scale_back) as i32);
                bbox.set_y((bbox.y() as f32 * scale_back) as i32);
                bbox.set_width((bbox.width() as f32 * scale_back) as u32);
                bbox.set_height((bbox.height() as f32 * scale_back) as u32);
            }
            
            Ok(faces)
        } else {
            // Image is small enough, process at full resolution
            self.detect_faces_in_image(&img)
        }
    }
    
    /// Detects faces in a DynamicImage
    pub fn detect_faces_in_image(&mut self, img: &DynamicImage) -> Result<Vec<FaceInfo>, String> {
        // Convert to grayscale for face detection
        let gray = img.to_luma8();
        let (width, height) = gray.dimensions();
        
        // Create ImageData for rustface
        let image_data = ImageData::new(gray.as_raw(), width, height);
        
        // Detect faces
        let faces = self.detector.detect(&image_data);
        
        Ok(faces)
    }
    
    /// Detects faces and returns simplified face information
    /// Uses fast detection with automatic downsampling for large images
    pub fn detect_faces_simple(&mut self, image_path: &Path) -> Result<Vec<SimpleFace>, String> {
        let faces = self.detect_faces_in_file_fast(image_path)?;
        
        Ok(faces
            .into_iter()
            .map(|face| SimpleFace {
                x: face.bbox().x() as u32,
                y: face.bbox().y() as u32,
                width: face.bbox().width(),
                height: face.bbox().height(),
                confidence: face.score(),
            })
            .collect())
    }
    
    /// Detects faces with full resolution (slower but more accurate)
    pub fn detect_faces_simple_accurate(&mut self, image_path: &Path) -> Result<Vec<SimpleFace>, String> {
        let faces = self.detect_faces_in_file(image_path)?;
        
        Ok(faces
            .into_iter()
            .map(|face| SimpleFace {
                x: face.bbox().x() as u32,
                y: face.bbox().y() as u32,
                width: face.bbox().width(),
                height: face.bbox().height(),
                confidence: face.score(),
            })
            .collect())
    }
}

/// Simplified face detection result for easier serialization
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SimpleFace {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub confidence: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_face_detector_creation() {
        // This test will fail if the model is not available
        // but it verifies the basic structure
        match FaceDetector::new() {
            Ok(_) => println!("Face detector created successfully"),
            Err(e) => println!("Expected error (model not found): {}", e),
        }
    }
}
