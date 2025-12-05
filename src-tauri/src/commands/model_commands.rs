use tauri::Window;
use crate::model_downloader::ModelDownloader;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatus {
    pub yolo_available: bool,
    pub face_available: bool,
    pub yolo_path: Option<String>,
    pub face_path: Option<String>,
}

/// Downloads the YOLO model for object detection
#[tauri::command]
pub async fn download_yolo_model_command(window: Window) -> Result<String, String> {
    let downloader = ModelDownloader::new()?;
    let path = downloader.download_yolo_model(window).await?;
    Ok(path.to_string_lossy().to_string())
}

/// Downloads the face detection model
#[tauri::command]
pub async fn download_face_model_command(window: Window) -> Result<String, String> {
    let downloader = ModelDownloader::new()?;
    let path = downloader.download_face_model(window).await?;
    Ok(path.to_string_lossy().to_string())
}

/// Checks the availability status of both models
#[tauri::command]
pub fn check_model_status() -> Result<ModelStatus, String> {
    let downloader = ModelDownloader::new()?;
    
    let yolo_available = downloader.is_model_available("yolov5s.onnx");
    let face_available = downloader.is_model_available("seeta_fd_frontal_v1.0.bin");
    
    let yolo_path = if yolo_available {
        downloader.get_model_path("yolov5s.onnx")
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    } else {
        None
    };
    
    let face_path = if face_available {
        downloader.get_model_path("seeta_fd_frontal_v1.0.bin")
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    } else {
        None
    };
    
    Ok(ModelStatus {
        yolo_available,
        face_available,
        yolo_path,
        face_path,
    })
}

/// Cleans up partial downloads on startup
#[tauri::command]
pub fn cleanup_partial_model_downloads() -> Result<(), String> {
    let downloader = ModelDownloader::new()?;
    downloader.cleanup_partial_downloads()
}

/// Verifies model file integrity
#[tauri::command]
pub fn verify_model_integrity(model_name: String, expected_min_size: u64) -> Result<bool, String> {
    let downloader = ModelDownloader::new()?;
    downloader.verify_model(&model_name, expected_min_size)
}
