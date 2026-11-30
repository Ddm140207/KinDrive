$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location (Join-Path $root "Code")
if (-not (Test-Path "target\release\kindrive.exe")) {
    Write-Host "Building KinDrive (first run, may take a few minutes)..."
    cargo build --release
}
Write-Host "Starting KinDrive..."
& "target\release\kindrive.exe" @args