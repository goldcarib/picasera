# PowerShell script to download the YOLOv5s ONNX model
# This model is required for object detection functionality

$ErrorActionPreference = "Stop"

# Determine the app data directory
$appDataDir = [Environment]::GetFolderPath('ApplicationData')
$modelDir = Join-Path $appDataDir "picasera\models"
$modelPath = Join-Path $modelDir "yolov5s.onnx"

Write-Host "YOLO Object Detection Model Setup" -ForegroundColor Cyan
Write-Host "==================================" -ForegroundColor Cyan
Write-Host ""

# Create the models directory if it doesn't exist
if (-not (Test-Path $modelDir)) {
    Write-Host "Creating models directory: $modelDir" -ForegroundColor Yellow
    New-Item -ItemType Directory -Path $modelDir -Force | Out-Null
}

# Check if model already exists
if (Test-Path $modelPath) {
    Write-Host "Model already exists at: $modelPath" -ForegroundColor Green
    Write-Host "File size: $((Get-Item $modelPath).Length / 1MB) MB" -ForegroundColor Green
    Write-Host ""
    Write-Host "If you want to re-download, delete the file first." -ForegroundColor Yellow
    exit 0
}

# Model download URL (YOLOv5s ONNX model from official Ultralytics repository)
$modelUrl = "https://github.com/ultralytics/yolov5/releases/download/v7.0/yolov5s.onnx"

Write-Host "Downloading YOLOv5s ONNX model..." -ForegroundColor Yellow
Write-Host "URL: $modelUrl" -ForegroundColor Gray
Write-Host "Destination: $modelPath" -ForegroundColor Gray
Write-Host ""
Write-Host "This may take a few minutes (model size: ~28 MB)..." -ForegroundColor Yellow
Write-Host ""

try {
    # Download the model with progress
    $ProgressPreference = 'Continue'
    Invoke-WebRequest -Uri $modelUrl -OutFile $modelPath -UseBasicParsing
    
    Write-Host ""
    Write-Host "Model downloaded successfully!" -ForegroundColor Green
    Write-Host "File size: $([math]::Round((Get-Item $modelPath).Length / 1MB, 2)) MB" -ForegroundColor Green
    Write-Host ""
    Write-Host "Object detection is now ready to use." -ForegroundColor Green
    Write-Host ""
    Write-Host "Model Information:" -ForegroundColor Cyan
    Write-Host "- Model: YOLOv5s (small)" -ForegroundColor Gray
    Write-Host "- Classes: 80 COCO classes" -ForegroundColor Gray
    Write-Host "- Input size: 640x640" -ForegroundColor Gray
    Write-Host "- Format: ONNX" -ForegroundColor Gray
}
catch {
    Write-Host ""
    Write-Host "Failed to download model: $_" -ForegroundColor Red
    Write-Host ""
    Write-Host "Manual download instructions:" -ForegroundColor Yellow
    Write-Host "1. Download the model from: $modelUrl" -ForegroundColor Gray
    Write-Host "2. Save it to: $modelPath" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Alternative: You can also download from the Ultralytics GitHub releases page:" -ForegroundColor Yellow
    Write-Host "https://github.com/ultralytics/yolov5/releases" -ForegroundColor Gray
    exit 1
}
