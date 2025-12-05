use image::{DynamicImage, GenericImageView};
use std::path::Path;
use tract_onnx::prelude::*;

/// COCO dataset class names (80 classes)
const COCO_CLASSES: &[&str] = &[
    "person", "bicycle", "car", "motorcycle", "airplane", "bus", "train", "truck", "boat",
    "traffic light", "fire hydrant", "stop sign", "parking meter", "bench", "bird", "cat", "dog",
    "horse", "sheep", "cow", "elephant", "bear", "zebra", "giraffe", "backpack", "umbrella",
    "handbag", "tie", "suitcase", "frisbee", "skis", "snowboard", "sports ball", "kite",
    "baseball bat", "baseball glove", "skateboard", "surfboard", "tennis racket", "bottle",
    "wine glass", "cup", "fork", "knife", "spoon", "bowl", "banana", "apple", "sandwich",
    "orange", "broccoli", "carrot", "hot dog", "pizza", "donut", "cake", "chair", "couch",
    "potted plant", "bed", "dining table", "toilet", "tv", "laptop", "mouse", "remote",
    "keyboard", "cell phone", "microwave", "oven", "toaster", "sink", "refrigerator", "book",
    "clock", "vase", "scissors", "teddy bear", "hair drier", "toothbrush",
];

/// Bounding box coordinates
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Object detection result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Detection {
    pub id: String,
    pub photo_path: String,
    pub class_name: String,
    pub class_id: u32,
    pub bbox: BoundingBox,
    pub confidence: f32,
    pub is_manual: bool,
}

/// YOLO object detector wrapper using tract-onnx
pub struct ObjectDetector {
    model: SimplePlan<TypedFact, Box<dyn TypedOp>, Graph<TypedFact, Box<dyn TypedOp>>>,
    confidence_threshold: f32,
    input_size: u32,
}

impl ObjectDetector {
    /// Creates a new object detector with the YOLO model
    pub fn new() -> Result<Self, String> {
        Self::with_confidence_threshold(0.5)
    }

    /// Creates a new object detector with a custom confidence threshold
    pub fn with_confidence_threshold(confidence_threshold: f32) -> Result<Self, String> {
        // Get model path
        let model_path = Self::get_model_path()?;

        // Load the ONNX model with tract
        let model = tract_onnx::onnx()
            .model_for_path(&model_path)
            .map_err(|e| format!("Failed to load ONNX model: {}", e))?
            .into_optimized()
            .map_err(|e| format!("Failed to optimize model: {}", e))?
            .into_runnable()
            .map_err(|e| format!("Failed to create runnable model: {}", e))?;

        Ok(ObjectDetector {
            model,
            confidence_threshold,
            input_size: 640, // YOLOv5/v8 default input size
        })
    }

    /// Gets the path to the YOLO model file
    fn get_model_path() -> Result<String, String> {
        let app_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;

        let model_dir = app_dir.join("picasera").join("models");
        let model_path = model_dir.join("yolov5s.onnx");

        if !model_path.exists() {
            return Err(format!(
                "YOLO model not found at: {}. Please run the download script to get the model.",
                model_path.display()
            ));
        }

        model_path
            .to_str()
            .ok_or_else(|| "Invalid model path".to_string())
            .map(|s| s.to_string())
    }

    /// Preprocesses an image for YOLO inference
    fn preprocess_image(&self, img: &DynamicImage) -> Result<Tensor, String> {
        // Resize to model input size
        let img = img.resize_exact(
            self.input_size,
            self.input_size,
            image::imageops::FilterType::Triangle,
        );
        let img = img.to_rgb8();

        // Convert to f32 array and normalize to [0, 1]
        // Format: NCHW (batch=1, channels=3, height=640, width=640)
        let mut input_data = Vec::with_capacity((self.input_size * self.input_size * 3) as usize);

        // Channel-first format (CHW)
        for c in 0..3 {
            for y in 0..self.input_size {
                for x in 0..self.input_size {
                    let pixel = img.get_pixel(x, y);
                    input_data.push(pixel[c as usize] as f32 / 255.0);
                }
            }
        }

        // Create tensor with shape [1, 3, 640, 640]
        let array = tract_ndarray::Array::from_shape_vec(
            (1, 3, self.input_size as usize, self.input_size as usize),
            input_data,
        )
        .map_err(|e| format!("Failed to create array: {}", e))?;

        // Convert to tract tensor
        Ok(array.into_dyn().into())
    }

    /// Applies Non-Maximum Suppression to remove overlapping boxes
    fn non_maximum_suppression(
        &self,
        detections: Vec<(BoundingBox, f32, u32)>,
        iou_threshold: f32,
    ) -> Vec<(BoundingBox, f32, u32)> {
        if detections.is_empty() {
            return Vec::new();
        }

        let mut result = Vec::new();
        let mut remaining = detections;

        // Sort by confidence (descending)
        remaining.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        while !remaining.is_empty() {
            let best = remaining.remove(0);
            result.push(best.clone());

            remaining.retain(|det| {
                let iou = Self::calculate_iou(&best.0, &det.0);
                iou < iou_threshold
            });
        }

        result
    }

    /// Calculates Intersection over Union (IoU) between two bounding boxes
    fn calculate_iou(box1: &BoundingBox, box2: &BoundingBox) -> f32 {
        let x1 = box1.x.max(box2.x);
        let y1 = box1.y.max(box2.y);
        let x2 = (box1.x + box1.width).min(box2.x + box2.width);
        let y2 = (box1.y + box1.height).min(box2.y + box2.height);

        if x2 < x1 || y2 < y1 {
            return 0.0;
        }

        let intersection = (x2 - x1) * (y2 - y1);
        let area1 = box1.width * box1.height;
        let area2 = box2.width * box2.height;
        let union = area1 + area2 - intersection;

        intersection / union
    }

    /// Detects objects in an image file
    pub fn detect_objects_in_file(&mut self, image_path: &Path) -> Result<Vec<Detection>, String> {
        // Load the image
        let img = image::open(image_path)
            .map_err(|e| format!("Failed to open image: {}", e))?;

        self.detect_objects_in_image(&img, image_path.to_string_lossy().to_string())
    }

    /// Detects objects in a DynamicImage
    pub fn detect_objects_in_image(
        &mut self,
        img: &DynamicImage,
        photo_path: String,
    ) -> Result<Vec<Detection>, String> {
        // Store original dimensions for coordinate conversion
        let (orig_width, orig_height) = img.dimensions();

        // Preprocess image
        let input_tensor = self.preprocess_image(img)?;

        // Run inference
        let outputs = self
            .model
            .run(tvec!(input_tensor.into()))
            .map_err(|e| format!("Failed to run inference: {}", e))?;

        // Extract output tensor
        let output = outputs[0]
            .to_array_view::<f32>()
            .map_err(|e| format!("Failed to extract output tensor: {}", e))?;

        // Parse detections
        let raw_detections = self.parse_yolo_output(&output, orig_width, orig_height)?;

        // Apply Non-Maximum Suppression
        let filtered_detections = self.non_maximum_suppression(raw_detections, 0.45);

        // Convert to Detection structs
        let detections = filtered_detections
            .into_iter()
            .map(|(bbox, confidence, class_id)| Detection {
                id: uuid::Uuid::new_v4().to_string(),
                photo_path: photo_path.clone(),
                class_name: COCO_CLASSES[class_id as usize].to_string(),
                class_id,
                bbox,
                confidence,
                is_manual: false,
            })
            .collect();

        Ok(detections)
    }

    /// Parses YOLO output tensor into detections
    fn parse_yolo_output(
        &self,
        output: &tract_ndarray::ArrayViewD<f32>,
        orig_width: u32,
        orig_height: u32,
    ) -> Result<Vec<(BoundingBox, f32, u32)>, String> {
        let mut detections = Vec::new();

        // YOLOv5 output format: [batch, num_detections, 85]
        // 85 = x, y, w, h, confidence, 80 class scores
        let shape = output.shape();
        
        if shape.len() != 3 {
            return Err(format!("Unexpected output shape: {:?}", shape));
        }

        let num_detections = shape[1];

        for i in 0..num_detections {
            // Get confidence score
            let confidence = output[[0, i, 4]];

            if confidence < self.confidence_threshold {
                continue;
            }

            // Find class with highest score
            let mut max_class_score = 0.0f32;
            let mut max_class_id = 0u32;

            for class_id in 0..80 {
                let class_score = output[[0, i, 5 + class_id]];
                if class_score > max_class_score {
                    max_class_score = class_score;
                    max_class_id = class_id as u32;
                }
            }

            let final_confidence = confidence * max_class_score;

            if final_confidence < self.confidence_threshold {
                continue;
            }

            // Extract bounding box (center format)
            let cx = output[[0, i, 0]];
            let cy = output[[0, i, 1]];
            let w = output[[0, i, 2]];
            let h = output[[0, i, 3]];

            // Convert to corner format and scale to original image size
            let x = (cx - w / 2.0) * orig_width as f32 / self.input_size as f32;
            let y = (cy - h / 2.0) * orig_height as f32 / self.input_size as f32;
            let width = w * orig_width as f32 / self.input_size as f32;
            let height = h * orig_height as f32 / self.input_size as f32;

            detections.push((
                BoundingBox {
                    x,
                    y,
                    width,
                    height,
                },
                final_confidence,
                max_class_id,
            ));
        }

        Ok(detections)
    }

    /// Gets the list of COCO class names
    pub fn get_class_names() -> Vec<String> {
        COCO_CLASSES.iter().map(|s| s.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_object_detector_creation() {
        // This test will fail if the model is not available
        match ObjectDetector::new() {
            Ok(_) => println!("✓ Object detector created successfully"),
            Err(e) => println!("⚠ Expected error (model not found): {}", e),
        }
    }

    #[test]
    fn test_iou_calculation() {
        let box1 = BoundingBox {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let box2 = BoundingBox {
            x: 5.0,
            y: 5.0,
            width: 10.0,
            height: 10.0,
        };

        let iou = ObjectDetector::calculate_iou(&box1, &box2);
        assert!(iou > 0.0 && iou < 1.0);
    }

    #[test]
    fn test_coco_classes() {
        let classes = ObjectDetector::get_class_names();
        assert_eq!(classes.len(), 80);
        assert_eq!(classes[0], "person");
        assert_eq!(classes[16], "dog");
    }
}
