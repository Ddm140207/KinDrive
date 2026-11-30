$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location (Join-Path $root "Code")
if (-not (Test-Path "target\release\kindrive.exe")) {
    Write-Host "Building KinDrive (first run, may take a few minutes)..."
    cargo build --release
}
$dataDir = Join-Path $root "KinDriveData"
New-Item -ItemType Directory -Force -Path $dataDir | Out-Null
Write-Host "Starting KinDrive..."
& "target\release\kindrive.exe" --root $dataDir @args