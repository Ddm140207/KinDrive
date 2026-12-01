@echo off
setlocal
set "ROOT=%~dp0"
set "DATADIR=%ROOT%KinDriveData"
cd /d "%ROOT%Code"
if not exist "target\release\kindrive.exe" (
    echo Building KinDrive (first run, may take a few minutes)...
    cargo build --release
    if errorlevel 1 goto :fail
)
if not exist "%DATADIR%" mkdir "%DATADIR%"
set "KINDRIVE_ROOT=%DATADIR%"
echo Starting KinDrive...
target\release\kindrive.exe %*
goto :end
:fail
echo Build failed.
pause
exit /b 1
:end
endlocal