@echo off
setlocal
set "ROOT=%~dp0"
set "DATADIR=%ROOT%KinDriveData"
set "EXE=%ROOT%Code\target\release\kindrive.exe"
if not exist "%EXE%" (
    echo Binary not found. Run START.bat first to build.
    pause
    exit /b 1
)
set "KINDRIVE_ROOT=%DATADIR%"
cd /d "%DATADIR%"
"%EXE%"
endlocal