@echo off
setlocal
title KinDrive
echo ============================================
echo    KinDrive - Portable AI Coding Agent
echo ============================================
echo.
echo [1/4] Checking environment...
pushd "%~dp0.."
set "ROOT=%CD%\"
popd
set "DATADIR=%ROOT%KinDriveData"
set "EXE=%ROOT%Code\target\release\kindrive.exe"
if not exist "%DATADIR%" mkdir "%DATADIR%"
echo       Data directory: %DATADIR%
echo.
if exist "%EXE%" goto have_exe
echo [2/4] Building KinDrive (first run, may take a few minutes)...
where cargo >nul 2>nul
if errorlevel 1 goto no_cargo
cd /d "%ROOT%Code"
cargo build --release -p kindrive
if errorlevel 1 goto fail
if not exist "%EXE%" goto fail
goto have_exe
:no_cargo
echo.
echo ERROR: Rust/cargo was not found.
echo Install it from https://rustup.rs and run WINDOWS_START.bat again.
echo.
pause
exit /b 1
:have_exe
echo [3/4] Preparing runtime...
set "KINDRIVE_ROOT=%DATADIR%"
cd /d "%DATADIR%"
echo.
echo [4/4] Opening KinDrive window...
echo       First launch can take a few seconds while the model loads.
echo       Keep this window open while KinDrive is running.
echo.
"%EXE%" %*
goto end
:fail
echo.
echo ERROR: KinDrive could not start.
echo Check the messages above and try again.
echo.
pause
exit /b 1
:end
endlocal
