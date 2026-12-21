@echo off
setlocal
cd /d "%~dp0"
if not exist "web\index.html" (
  echo Extract the whole PocketFit folder before starting.
  pause
  exit /b 1
)
if exist ".env" (
  echo This demo folder must not contain a .env file.
  pause
  exit /b 1
)
set "CI=true"
set "POCKETFIT_TRYON_MODE=mock"
set "CLOTHSY_API_KEY="
set "POCKETFIT_ACCESS_CODE="
set "POCKETFIT_ADMIN_TOKEN="
set "POCKETFIT_POOL=smoke"
set "POCKETFIT_PUBLIC_ORIGIN="
set "POCKETFIT_STATIC_DIR=web"
set "POCKETFIT_DATA_DIR=.data"
echo PocketFit by Team Peach
echo After PocketFit starts, open http://127.0.0.1:8000/ in your browser.
echo To stop, close this window or press Ctrl+C.
echo Local demo. No portrait or live preview is needed.
"%~dp0pocketfit-server.exe" --bind 127.0.0.1:8000
if errorlevel 1 (
  echo Could not start. Check whether another PocketFit window is already running.
  pause
  exit /b 1
)
endlocal
