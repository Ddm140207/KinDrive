@echo off
setlocal
set "ROOT=%~dp0"
set "DATADIR=%ROOT%KinDriveData"
set "EXE=%ROOT%Code\target\release\kindrive.exe"
if not exist "%DATADIR%" mkdir "%DATADIR%"
if exist "%EXE%" goto run
echo Building KinDrive (first run, may take a few minutes)...
cd /d "%ROOT%Code"
cargo build --release
if errorlevel 1 goto fail
if not exist "%EXE%" goto fail
:run
set "KINDRIVE_ROOT=%DATADIR%"
cd /d "%DATADIR%"
echo Starting KinDrive...
"%EXE%" %*
goto end
:fail
echo Build failed or binary missing.
pause
exit /b 1
:end
endlocal