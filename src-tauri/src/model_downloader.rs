use std::path::{Path, PathBuf};
use std::fs;
use tauri::{Emitter, Window};
use reqwest;
use futures_util::StreamExt;
use std::io::Write;

/// Model downloader for AI features (YOLO and Face Detection)
pub struct ModelDownloader {
    model_dir: PathBuf,
}

impl ModelDownloader {
    /// Creates a new ModelDownloader instance
    pub fn new() -> Result<Self, String> {
        let app_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        
        let model_dir = app_dir.join("picasera").join("models");
        
        // Create models directory if it doesn't exist
        if !model_dir.exists() {
            fs::create_dir_all(&model_dir)
                .map_err(|e| format!("Failed to create models directory: {}", e))?;
        }
        
        Ok(ModelDownloader { model_dir })
    }
    
    /// Checks if a model is available in the cache
    pub fn is_model_available(&self, model_name: &str) -> bool {
        let model_path = self.model_dir.join(model_name);
        model_path.exists() && model_path.is_file()
    }
    
    /// Gets the path to a cached model
    pub fn get_model_path(&self, model_name: &str) -> Result<PathBuf, String> {
        let model_path = self.model_dir.join(model_name);
        
        if !model_path.exists() {
            return Err(format!("Model not found: {}", model_name));
        }
        
        Ok(model_path)
    }
    
    /// Downloads the YOLO model for object detection
    pub async fn download_yolo_model(&self, window: Window) -> Result<PathBuf, String> {
        let model_name = "yolov5s.onnx";
        let url = "https://github.com/ultralytics/yolov5/releases/download/v7.0/yolov5s.onnx";
        
        self.download_model(url, model_name, "YOLO", window).await
    }
    
    /// Downloads the face detection model
    pub async fn download_face_model(&self, window: Window) -> Result<PathBuf, String> {
        let model_name = "seeta_fd_frontal_v1.0.bin";
        // SeetaFace model from official repository
        let url = "https://raw.githubusercontent.com/seetaface/SeetaFaceEngine/master/FaceDetection/model/seeta_fd_frontal_v1.0.bin";
        
        self.download_model(url, model_name, "Face Detection", window).await
    }
    
    /// Generic model download function with progress tracking
    async fn download_model(
        &self,
        url: &str,
        model_name: &str,
        display_name: &str,
        window: Window,
    ) -> Result<PathBuf, String> {
        let dest_path = self.model_dir.join(model_name);
        
        // Check if already exists
        if dest_path.exists() {
            return Ok(dest_path);
        }
        
        // Create temporary file path
        let temp_path = self.model_dir.join(format!("{}.tmp", model_name));
        
        // Download with progress tracking
        let client = reqwest::Client::new();
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Failed to start download: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Download failed with status: {}", response.status()));
        }
        
        let total_size = response.content_length().unwrap_or(0);
        
        // Emit download start event
        let _ = window.emit("model-download-start", serde_json::json!({
            "model": display_name,
            "size": total_size,
        }));
        
        let mut file = fs::File::create(&temp_path)
            .map_err(|e| format!("Failed to create temporary file: {}", e))?;
        
        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();
        let mut last_progress = 0.0;
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Download error: {}", e))?;
            
            file.write_all(&chunk)
                .map_err(|e| format!("Failed to write to file: {}", e))?;
            
            downloaded += chunk.len() as u64;
            
            // Calculate progress
            let progress = if total_size > 0 {
                (downloaded as f32 / total_size as f32) * 100.0
            } else {
                0.0
            };
            
            // Emit progress every 1%
            if progress - last_progress >= 1.0 || downloaded == total_size {
                let _ = window.emit("model-download-progress", serde_json::json!({
                    "model": display_name,
                    "progress": progress,
                    "downloaded": downloaded,
                    "total": total_size,
                }));
                last_progress = progress;
            }
        }
        
        // Verify download completed
        if total_size > 0 && downloaded != total_size {
            let _ = fs::remove_file(&temp_path);
            return Err(format!(
                "Download incomplete: expected {} bytes, got {} bytes",
                total_size, downloaded
            ));
        }
        
        // Move temp file to final location
        fs::rename(&temp_path, &dest_path)
            .map_err(|e| format!("Failed to finalize download: {}", e))?;
        
        // Emit completion event
        let _ = window.emit("model-download-complete", serde_json::json!({
            "model": display_name,
            "path": dest_path.to_string_lossy().to_string(),
        }));
        
        Ok(dest_path)
    }
    
    /// Cleans up partial downloads on startup
    pub fn cleanup_partial_downloads(&self) -> Result<(), String> {
        let entries = fs::read_dir(&self.model_dir)
            .map_err(|e| format!("Failed to read models directory: {}", e))?;
        
        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext == "tmp" {
                        let _ = fs::remove_file(&path);
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Verifies model file integrity
    pub fn verify_model(&self, model_name: &str, expected_min_size: u64) -> Result<bool, String> {
        let model_path = self.model_dir.join(model_name);
        
        if !model_path.exists() {
            return Ok(false);
        }
        
        let metadata = fs::metadata(&model_path)
            .map_err(|e| format!("Failed to read model metadata: {}", e))?;
        
        // Check if file size is reasonable (not corrupted/incomplete)
        Ok(metadata.len() >= expected_min_size)
    }
}
