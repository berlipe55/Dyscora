@echo off
setlocal EnableExtensions
cd /d "%~dp0"

set "RELEASE_DIR=%~dp0release"
set "PORTABLE_DIR=%RELEASE_DIR%\portable"
set "INSTALLER_DIR=%RELEASE_DIR%\installers"
set "BUILT_EXE=%~dp0target\release\Dyscora.exe"
set "BUNDLE_DIR=%~dp0target\release\bundle"

echo.
echo Dyscora - build
echo ---------------
echo.

echo [1/6] Checking the environment
call "%~dp0scripts\check-env.bat"
if errorlevel 1 goto :fail_environment

echo.
echo [2/6] Verifying frontend dependencies
if exist "%~dp0node_modules\.package-lock.json" goto :dependencies_ready
call npm ci --no-audit --no-fund
if errorlevel 1 goto :fail_dependencies
:dependencies_ready

echo.
echo [3/6] Type checking and compiling the interface
call npm run build
if errorlevel 1 goto :fail_frontend

echo.
echo [4/6] Running the automated test suite
cargo test -p dyscora-core
if errorlevel 1 goto :fail_tests

echo.
echo [5/6] Compiling the Rust application and creating installers
call npm run tauri -- build
if errorlevel 1 goto :fail_bundle

echo.
echo [6/6] Collecting the output
if not exist "%BUILT_EXE%" goto :fail_missing_exe
if not exist "%PORTABLE_DIR%" mkdir "%PORTABLE_DIR%"
if errorlevel 1 goto :fail_output
copy /y "%BUILT_EXE%" "%PORTABLE_DIR%\Dyscora.exe" >nul
if errorlevel 1 goto :fail_output

if not exist "%INSTALLER_DIR%" mkdir "%INSTALLER_DIR%"
if errorlevel 1 goto :fail_output
set "INSTALLER_COUNT=0"
if exist "%BUNDLE_DIR%\msi\*.msi" set /a INSTALLER_COUNT+=1
if exist "%BUNDLE_DIR%\msi\*.msi" copy /y "%BUNDLE_DIR%\msi\*.msi" "%INSTALLER_DIR%\" >nul
if exist "%BUNDLE_DIR%\nsis\*-setup.exe" set /a INSTALLER_COUNT+=1
if exist "%BUNDLE_DIR%\nsis\*-setup.exe" copy /y "%BUNDLE_DIR%\nsis\*-setup.exe" "%INSTALLER_DIR%\" >nul

echo.
echo [DONE] Build finished successfully.
echo        Executable : %PORTABLE_DIR%\Dyscora.exe
if "%INSTALLER_COUNT%"=="0" goto :done_portable_only
echo        Installers : %INSTALLER_DIR%
echo.
exit /b 0

:done_portable_only
echo [WARN] No installer was produced, so only the executable is available.
echo.
exit /b 0

:fail_environment
echo.
echo [STOP] Build aborted: the environment check failed.
exit /b 10

:fail_dependencies
echo.
echo [STOP] Build aborted: npm ci failed.
exit /b 20

:fail_frontend
echo.
echo [STOP] Build aborted: the interface failed to compile.
exit /b 30

:fail_tests
echo.
echo [STOP] Build aborted: automated tests failed.
exit /b 40

:fail_bundle
echo.
echo [STOP] Build aborted: the Rust application or installers could not be built.
exit /b 50

:fail_missing_exe
echo.
echo [STOP] Build aborted: Dyscora.exe was not produced at %BUILT_EXE%
exit /b 51

:fail_output
echo.
echo [STOP] Build aborted: the output folder could not be prepared at %RELEASE_DIR%
exit /b 60
