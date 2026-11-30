@echo off
setlocal
cd /d "%~dp0Code"
if not exist "target\release\kindrive.exe" (
    echo Building KinDrive (first run, may take a few minutes)...
    cargo build --release
    if errorlevel 1 (
        echo Build failed.
        pause
        exit /b 1
    )
)
echo Starting KinDrive...
target\release\kindrive.exe %*
endlocal