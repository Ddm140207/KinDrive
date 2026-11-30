$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $root
if (-not (Test-Path "config\kindrive.toml")) {
    New-Item -ItemType Directory -Force -Path config,memory,logs,cache,backups | Out-Null
}
$exe = Join-Path $root "runtime\kindrive.exe"
if (Test-Path $exe) {
    Start-Process -FilePath $exe
} else {
    Write-Host "kindrive.exe not found in runtime\"
    Read-Host "Press Enter to exit"
}