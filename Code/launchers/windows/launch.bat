@echo off
setlocal
set "ROOT=%~dp0..\.."
pushd "%ROOT%"
if not exist "config\kindrive.toml" (
  mkdir config memory logs cache backups 2>nul
)
if exist "runtime\kindrive.exe" (
  start "" "runtime\kindrive.exe"
) else (
  echo kindrive.exe not found in runtime\
  pause
)
popd
endlocal