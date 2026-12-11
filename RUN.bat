@echo off
setlocal EnableExtensions
cd /d "%~dp0"

echo.
echo Dyscora - development mode
echo --------------------------
echo.

call "%~dp0scripts\check-env.bat"
if errorlevel 1 goto :fail_environment

if exist "%~dp0node_modules\.package-lock.json" goto :start_app
echo Frontend dependencies are missing, installing them first...
call npm ci --no-audit --no-fund
if errorlevel 1 goto :fail_dependencies

:start_app
echo.
echo Starting Dyscora. Close the application window to stop it.
call npm run tauri -- dev
if errorlevel 1 goto :fail_run
exit /b 0

:fail_environment
echo.
echo [STOP] RUN.bat stopped because a required dependency is missing.
exit /b 10

:fail_dependencies
echo.
echo [STOP] npm ci failed. Run INSTALL.bat for details.
exit /b 20

:fail_run
echo.
echo [STOP] Dyscora development mode exited with an error.
exit /b 30
