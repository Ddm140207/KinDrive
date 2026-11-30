@echo off
setlocal
set "ROOT=%~dp0"
cd /d "%ROOT%Code"
if not exist "target\release\kindrive.exe" goto :build
goto :run
:build
echo Building KinDrive (first run, may take a few minutes)...
cargo build --release
if errorlevel 1 goto :fail
:run
set "DATADIR=%ROOT%KinDriveData"
if not exist "%DATADIR%" mkdir "%DATADIR%"
echo Starting KinDrive...
target\release\kindrive.exe --root "%DATADIR%" %*
goto :end
:fail
echo Build failed.
pause
exit /b 1
:end
endlocal