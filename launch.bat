@echo off
setlocal
set "ROOT=%~dp0"
set "DATADIR=%ROOT%KinDriveData"
set "KINDRIVE_ROOT=%DATADIR%"
if not exist "%ROOT%Code\target\release\kindrive.exe" (
    echo Binary not found. Run START.bat first to build.
    pause
    exit /b 1
)
start "" /d "%DATADIR%" "%ROOT%Code\target\release\kindrive.exe"
endlocal