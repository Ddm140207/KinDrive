# KinDrive first-run setup (Windows).
# Downloads the model, builds KinDrive locally (avoids AV false positives), and launches.
$ErrorActionPreference = "Stop"
$Root = Resolve-Path (Join-Path $PSScriptRoot ".")
Set-Location $Root

function Ensure-Rust {
    if (Get-Command cargo -ErrorAction SilentlyContinue) { return }
    Write-Host "Rust not found. Installing rustup..."
    Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"
    & "$env:TEMP\rustup-init.exe" -y
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
}

Ensure-Rust

# Prepare portable tree
$UsbRoot = Read-Host "Enter USB root path (e.g. D:\KinDrive) [default: $Root]"
if ([string]::IsNullOrWhiteSpace($UsbRoot)) { $UsbRoot = $Root }
$UsbRoot = $UsbRoot.TrimEnd('\')
New-Item -ItemType Directory -Force -Path $UsbRoot | Out-Null
foreach ($d in "launchers","runtime","models","engine","memory","projects","tools","cache","config","logs","backups","scripts") {
    New-Item -ItemType Directory -Force -Path (Join-Path $UsbRoot $d) | Out-Null
}

# Build locally
Write-Host "Building KinDrive (release)..."
cargo build --release
Copy-Item "$Root\target\release\kindrive.exe" (Join-Path $UsbRoot "runtime\kindrive.exe") -Force

# Download model
$modelUrl = "https://huggingface.co/bartowski/Qwen2.5-Coder-7B-Instruct-GGUF/resolve/main/Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf"
$modelFile = "Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf"
$modelPath = Join-Path $UsbRoot "models\$modelFile"
if (-not (Test-Path $modelPath)) {
    Write-Host "Downloading model (~4.7 GB)..."
    & (Join-Path $Root "scripts\download_model.ps1") -Url $modelUrl -FileName $modelFile -Root $UsbRoot
}

# Init config
& (Join-Path $UsbRoot "runtime\kindrive.exe") init --root $UsbRoot

# Update config
$cfg = Join-Path $UsbRoot "config\kindrive.toml"
$c = Get-Content $cfg -Raw
$c = $c -replace 'profile = "minimal"', 'profile = "medium"'
if ($c -notmatch 'model_file') { $c = $c -replace 'profile = "medium"', "profile = `"medium`"`nmodel_file = `"$modelFile`"" }
Set-Content -Path $cfg -Value $c

# Copy launchers
Copy-Item "$Root\launchers" (Join-Path $UsbRoot "launchers") -Recurse -Force
Copy-Item "$Root\scripts" (Join-Path $UsbRoot "scripts") -Recurse -Force

Write-Host "Setup complete. Launching KinDrive..."
& (Join-Path $UsbRoot "runtime\kindrive.exe")