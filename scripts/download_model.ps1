param(
    [Parameter(Mandatory=$true)] [string]$Url,
    [string]$FileName = "",
    [string]$Root = (Resolve-Path (Join-Path $PSScriptRoot ".."))
)
$ErrorActionPreference = "Stop"
$modelsDir = Join-Path $Root "models"
New-Item -ItemType Directory -Force -Path $modelsDir | Out-Null
if ([string]::IsNullOrWhiteSpace($FileName)) {
    $FileName = [System.IO.Path]::GetFileName(([System.Uri]$Url).LocalPath)
}
$dest = Join-Path $modelsDir $FileName
Write-Host "Downloading $Url -> $dest"
Invoke-WebRequest -Uri $Url -OutFile $dest
Write-Host "Done. Set model_file = `"$FileName`" in config/kindrive.toml"
