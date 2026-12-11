@echo off
setlocal EnableExtensions
cd /d "%~dp0"

echo.
echo Dyscora - install development environment
echo ----------------------------------------
echo.

call "%~dp0scripts\check-env.bat"
if errorlevel 1 goto :fail_environment

echo.
echo Installing frontend dependencies with npm ci...
call npm ci --no-audit --no-fund
if errorlevel 1 goto :fail_npm

echo.
echo Fetching Rust dependencies...
cargo fetch
if errorlevel 1 goto :fail_cargo

echo.
echo [DONE] The environment is ready.
echo        RUN.bat starts Dyscora in development mode.
echo        BUILD.bat creates Dyscora.exe and the installers.
exit /b 0

:fail_environment
echo.
echo [STOP] INSTALL.bat stopped because a required dependency is missing.
exit /b 10

:fail_npm
echo.
echo [STOP] npm ci failed. Read the messages above, then run INSTALL.bat again.
exit /b 20

:fail_cargo
echo.
echo [STOP] cargo fetch failed. Check your network connection and run INSTALL.bat again.
exit /b 21
