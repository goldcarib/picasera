# Face Detection Setup

This document describes the face detection setup for Picasero.

## Overview

Picasero uses the `rustface` library for face detection, which is based on the SeetaFace detection algorithm. The system can detect human faces in photos and provide bounding box coordinates.

## Components

### 1. Face Detector Module (`src/face_detector.rs`)

The `FaceDetector` struct wraps the rustface detector and provides:
- Face detection in image files
- Face detection in DynamicImage objects
- Simplified face information output

### 2. Pre-trained Model

The face detection requires a pre-trained model file:
- **Model**: SeetaFace frontal face detection model v1.0
- **Location**: `%APPDATA%\picasero\models\seeta_fd_frontal_v1.0.bin` (Windows)
- **Size**: ~1.15 MB

### 3. Download Script

Use the PowerShell script to download the model:

```powershell
cd src-tauri
powershell -ExecutionPolicy Bypass -File download_face_model.ps1
```

The script will:
1. Create the models directory if needed
2. Download the model from the SeetaFace repository
3. Verify the download

## Usage

### Basic Face Detection

```rust
use crate::face_detector::FaceDetector;
use std::path::Path;

// Create a face detector
let mut detector = FaceDetector::new()?;

// Detect faces in an image
let faces = detector.detect_faces_simple(Path::new("photo.jpg"))?;

// Process detected faces
for face in faces {
    println!("Face at ({}, {}), size: {}x{}, confidence: {:.2}",
             face.x, face.y, face.width, face.height, face.confidence);
}
```

### Configuration

The detector is configured with the following settings:
- **Minimum face size**: 20 pixels
- **Score threshold**: 2.0
- **Pyramid scale factor**: 0.8
- **Slide window step**: 4x4 pixels

These settings balance detection accuracy with performance.

## Testing

Run the face detection tests:

```bash
# Test detector initialization
cargo test test_face_detector_initialization -- --nocapture

# Test with actual images (requires test images)
cargo test test_face_detection_with_image -- --ignored --nocapture
```

## Model Information

- **Algorithm**: SeetaFace Detection
- **Type**: Frontal face detection
- **Input**: Grayscale images
- **Output**: Bounding boxes with confidence scores
- **License**: BSD 2-Clause (SeetaFace)

## Troubleshooting

### Model Not Found Error

If you see "Face detection model not found", run the download script:

```powershell
powershell -ExecutionPolicy Bypass -File download_face_model.ps1
```

### Manual Model Download

If the script fails, manually download:
1. URL: https://raw.githubusercontent.com/seetaface/SeetaFaceEngine/master/FaceDetection/model/seeta_fd_frontal_v1.0.bin
2. Save to: `%APPDATA%\picasero\models\seeta_fd_frontal_v1.0.bin`

### Performance Issues

If face detection is slow:
- Reduce image resolution before detection
- Increase the minimum face size setting
- Increase the slide window step size
- Process images in batches with parallel processing

## Next Steps

After setting up face detection, the next tasks are:
1. Create Face data models (Task 2)
2. Implement face detection Tauri commands (Task 3)
3. Create face database persistence (Task 4)
4. Implement background face detection (Task 5)

## References

- [rustface crate](https://crates.io/crates/rustface)
- [SeetaFace Engine](https://github.com/seetaface/SeetaFaceEngine)
