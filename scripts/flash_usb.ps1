# Flash a USB drive as a KinDrive portable unit (Windows).
# WARNING: This ERASES the selected drive.
param(
    [Parameter(Mandatory=$true)] [string]$DriveLetter,
    [string]$SourceRoot = (Resolve-Path (Join-Path $PSScriptRoot ".."))
)
$ErrorActionPreference = "Stop"
$dl = $DriveLetter.TrimEnd(':').ToUpper()
$vol = Get-Volume -DriveLetter $dl -ErrorAction Stop
Write-Host "Target: $dl`: ($($vol.FileSystemLabel)) size=$([math]::Round($vol.Size/1GB,2)) GB"
$confirm = Read-Host "This will ERASE $dl`:. Type YES to continue"
if ($confirm -ne "YES") { Write-Host "Aborted."; exit 1 }
Format-Volume -DriveLetter $dl -FileSystem exFAT -NewFileSystemLabel KinDrive -Confirm:$false -Force | Out-Null
$root = "$dl`:\KinDrive"
New-Item -ItemType Directory -Force -Path $root | Out-Null
# copy tree
foreach ($d in "launchers","runtime","models","engine","memory","projects","tools","cache","config","logs","backups","scripts","docs") {
    New-Item -ItemType Directory -Force -Path (Join-Path $root $d) | Out-Null
}
if (Test-Path (Join-Path $SourceRoot "target\release\kindrive.exe")) {
    Copy-Item (Join-Path $SourceRoot "target\release\kindrive.exe") (Join-Path $root "runtime\kindrive.exe") -Force
}
Copy-Item (Join-Path $SourceRoot "launchers") (Join-Path $root "launchers") -Recurse -Force
Copy-Item (Join-Path $SourceRoot "scripts") (Join-Path $root "scripts") -Recurse -Force
if (Test-Path (Join-Path $SourceRoot "README.md")) { Copy-Item (Join-Path $SourceRoot "README.md") (Join-Path $root "README.md") -Force }
& (Join-Path $root "runtime\kindrive.exe") init --root $root
Write-Host "KinDrive flashed to $dl`:\KinDrive"