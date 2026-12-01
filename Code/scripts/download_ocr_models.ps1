# Download OCR models for KinDrive (ocrs / pure Rust OCR).
# Usage: .\download_ocr_models.ps1 [-Root D:\KinDrive\KinDriveData]
param(
    [string]$Root = ""
)
$ErrorActionPreference = "Stop"
if ([string]::IsNullOrWhiteSpace($Root)) {
    $Root = Join-Path (Resolve-Path (Join-Path $PSScriptRoot "..\..")) "KinDriveData"
}
$ocrDir = Join-Path $Root "models\ocr"
New-Item -ItemType Directory -Force -Path $ocrDir | Out-Null

$base = "https://ocrs-models.s3-accelerate.amazonaws.com"
$files = @(
    @{ Name = "text-detection.onnx"; Url = "$base/text-detection.onnx" },
    @{ Name = "text-recognition.onnx"; Url = "$base/text-recognition.onnx" }
)
foreach ($f in $files) {
    $dest = Join-Path $ocrDir $f.Name
    if (Test-Path $dest) { Write-Host "exists: $dest"; continue }
    Write-Host "downloading $($f.Name)..."
    Invoke-WebRequest -Uri $f.Url -OutFile $dest
}
Write-Host "OCR models ready in $ocrDir"
Write-Host "Set KINDRIVE_OCR_MODELS=$ocrDir before launching KinDrive with the OCR build."
