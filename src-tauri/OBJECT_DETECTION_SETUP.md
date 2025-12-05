# Object Detection Setup Guide

This guide explains how to set up YOLO object detection in Picasero.

## Overview

Picasero uses YOLOv5s (You Only Look Once) for real-time object detection. The system can detect 80 different object classes from the COCO dataset, including:

- **People**: person
- **Vehicles**: bicycle, car, motorcycle, airplane, bus, train, truck, boat
- **Animals**: bird, cat, dog, horse, sheep, cow, elephant, bear, zebra, giraffe
- **Sports**: frisbee, skis, snowboard, sports ball, kite, baseball bat, skateboard, surfboard, tennis racket
- **Kitchen**: bottle, wine glass, cup, fork, knife, spoon, bowl
- **Furniture**: chair, couch, potted plant, bed, dining table, toilet
- **Electronics**: tv, laptop, mouse, remote, keyboard, cell phone
- And many more...

## Prerequisites

1. **tract-onnx**: The project uses `tract-onnx`, a pure Rust ONNX runtime (no C++ dependencies)
2. **YOLOv5s Model**: A pre-trained ONNX model file (~28 MB)

## Installation Steps

### Step 1: Download the YOLO Model

Run the PowerShell script to download the YOLOv5s ONNX model:

```powershell
cd src-tauri
.\download_yolo_model.ps1
```

This will:
- Create the models directory at `%APPDATA%\picasero\models\`
- Download `yolov5s.onnx` from the official Ultralytics repository
- Verify the download

**Model Location:**
- Windows: `C:\Users\<YourUsername>\AppData\Roaming\picasero\models\yolov5s.onnx`
- Linux: `~/.local/share/picasero/models/yolov5s.onnx`
- macOS: `~/Library/Application Support/picasero/models/yolov5s.onnx`

### Step 2: Verify Installation

Run the tests to verify the object detector is working:

```bash
cargo test --test object_detection_test
```

You should see:
```
✓ Object detector initialized successfully
✓ COCO classes loaded correctly
✓ All COCO class names verified
```

### Step 3: Test with a Sample Image (Optional)

To test object detection on an actual image:

1. Create a `test_data` directory in `src-tauri/`
2. Add a sample image (e.g., `sample_image.jpg`)
3. Run the ignored test:

```bash
cargo test --test object_detection_test test_object_detection_on_image -- --ignored
```

## Model Information

**YOLOv5s Specifications:**
- **Size**: ~28 MB
- **Input**: 640x640 RGB images
- **Output**: Bounding boxes with class predictions
- **Classes**: 80 COCO object classes
- **Performance**: Fast inference suitable for real-time detection
- **Format**: ONNX (Open Neural Network Exchange)

## Architecture

The object detection system consists of:

1. **ObjectDetector** (`src/object_detector.rs`):
   - Loads and manages the YOLO ONNX model
   - Preprocesses images (resize, normalize)
   - Runs inference using ONNX Runtime
   - Post-processes results (NMS, coordinate conversion)

2. **Detection Results**:
   - Bounding box coordinates (x, y, width, height)
   - Class name and ID
   - Confidence score
   - Unique detection ID

3. **COCO Classes**:
   - 80 predefined object categories
   - Covers common objects in everyday photos

## Usage in Code

```rust
use picasero_temp_lib::object_detector::ObjectDetector;
use std::path::Path;

// Create detector
let detector = ObjectDetector::new()?;

// Detect objects in an image
let detections = detector.detect_objects_in_file(Path::new("photo.jpg"))?;

// Process results
for detection in detections {
    println!("Found {} at ({}, {}) with confidence {:.2}",
        detection.class_name,
        detection.bbox.x,
        detection.bbox.y,
        detection.confidence
    );
}
```

## Troubleshooting

### Model Not Found Error

If you see: `YOLO model not found at: ...`

**Solution**: Run the download script:
```powershell
.\download_yolo_model.ps1
```

### Download Failed

If the automatic download fails:

1. Manually download from: https://github.com/ultralytics/yolov5/releases/download/v7.0/yolov5s.onnx
2. Save to: `%APPDATA%\picasero\models\yolov5s.onnx`

### Build Errors

If you encounter build errors:

1. Ensure you have the latest Rust toolchain: `rustup update`
2. Clean and rebuild: `cargo clean && cargo build`
3. tract-onnx is pure Rust, so no C++ compiler is needed

### Low Detection Accuracy

If objects aren't being detected:

1. Check image quality (resolution, lighting)
2. Adjust confidence threshold (default: 0.5)
3. Ensure objects are in the COCO class list

## Performance Considerations

- **Input Size**: Images are resized to 640x640 for inference
- **Batch Processing**: Process photos in batches for efficiency
- **Background Processing**: Run detection in background threads
- **Caching**: Store detection results to avoid re-processing

## Next Steps

After setting up object detection:

1. Implement Tauri commands for detection (`detect_objects`)
2. Create background worker for batch processing
3. Build UI components for displaying detections
4. Add filtering and search by detected objects
5. Implement activity suggestion system

## References

- [YOLOv5 GitHub Repository](https://github.com/ultralytics/yolov5)
- [ONNX Runtime Documentation](https://onnxruntime.ai/)
- [COCO Dataset](https://cocodataset.org/)
- [ort Rust Crate](https://docs.rs/ort/)
