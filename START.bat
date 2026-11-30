@echo off
setlocal
cd /d "%~dp0Code"
if not exist "target\release\kindrive.exe" goto :build
goto :run
:build
echo Building KinDrive (first run, may take a few minutes)...
cargo build --release
if errorlevel 1 goto :fail
:run
echo Starting KinDrive...
target\release\kindrive.exe %*
goto :end
:fail
echo Build failed.
pause
exit /b 1
:end
endlocal