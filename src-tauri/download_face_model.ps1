# PowerShell script to download the SeetaFace face detection model
# This model is required for face detection functionality

$ErrorActionPreference = "Stop"

# Determine the app data directory
$appDataDir = [Environment]::GetFolderPath('ApplicationData')
$modelDir = Join-Path $appDataDir "picasero\models"
$modelPath = Join-Path $modelDir "seeta_fd_frontal_v1.0.bin"

Write-Host "Face Detection Model Setup" -ForegroundColor Cyan
Write-Host "=========================" -ForegroundColor Cyan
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

# Model download URL (SeetaFace frontal face detection model)
$modelUrl = "https://raw.githubusercontent.com/seetaface/SeetaFaceEngine/master/FaceDetection/model/seeta_fd_frontal_v1.0.bin"

Write-Host "Downloading face detection model..." -ForegroundColor Yellow
Write-Host "URL: $modelUrl" -ForegroundColor Gray
Write-Host "Destination: $modelPath" -ForegroundColor Gray
Write-Host ""

try {
    # Download the model
    Invoke-WebRequest -Uri $modelUrl -OutFile $modelPath -UseBasicParsing
    
    Write-Host "Model downloaded successfully!" -ForegroundColor Green
    Write-Host "File size: $((Get-Item $modelPath).Length / 1MB) MB" -ForegroundColor Green
    Write-Host ""
    Write-Host "Face detection is now ready to use." -ForegroundColor Green
}
catch {
    Write-Host "Failed to download model: $_" -ForegroundColor Red
    Write-Host ""
    Write-Host "Manual download instructions:" -ForegroundColor Yellow
    Write-Host "1. Download the model from: $modelUrl" -ForegroundColor Gray
    Write-Host "2. Save it to: $modelPath" -ForegroundColor Gray
    exit 1
}
