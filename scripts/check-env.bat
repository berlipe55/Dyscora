@echo off
setlocal EnableExtensions EnableDelayedExpansion
set "FAILED=0"

call :check_architecture
call :check_windows_build
call :check_command cargo "Rust toolchain (cargo)" "https://rustup.rs"
call :check_command rustc "Rust compiler (rustc)" "https://rustup.rs"
call :check_command node "Node.js 20 or newer" "https://nodejs.org"
call :check_command npm "npm" "https://nodejs.org"
call :check_node_version
call :check_msvc
call :check_webview2

echo.
if "%FAILED%"=="1" goto :env_failed
echo [OK] All required dependencies are available.
exit /b 0

:env_failed
echo [ERROR] Required dependencies are missing. Install them as described above, open a new terminal and run this script again.
exit /b 1

:check_architecture
if /i "%PROCESSOR_ARCHITECTURE%"=="AMD64" goto :architecture_ok
if /i "%PROCESSOR_ARCHITEW6432%"=="AMD64" goto :architecture_ok
echo [ERROR] Dyscora requires 64-bit Windows (x64).
set "FAILED=1"
goto :eof
:architecture_ok
echo [OK] Processor architecture: x64
goto :eof

:check_windows_build
set "WINBUILD="
for /f "usebackq delims=" %%b in (`powershell -NoProfile -ExecutionPolicy Bypass -Command "[System.Environment]::OSVersion.Version.Build"`) do set "WINBUILD=%%b"
if not defined WINBUILD goto :build_unknown
if %WINBUILD% LSS 17763 goto :build_too_old
echo [OK] Windows build %WINBUILD% (Windows 10 1809 or Windows 11)
goto :eof
:build_unknown
echo [WARN] The Windows build number could not be determined. Dyscora supports Windows 10 64-bit and Windows 11 64-bit only.
goto :eof
:build_too_old
echo [ERROR] Windows 10 version 1809 or Windows 11 is required. Detected build %WINBUILD%.
set "FAILED=1"
goto :eof

:check_command
where %~1 >nul 2>&1
if errorlevel 1 goto :command_missing
for /f "usebackq delims=" %%v in (`%~1 --version 2^>nul`) do set "COMMAND_VERSION=%%v"
echo [OK] %~2 found: !COMMAND_VERSION!
goto :eof
:command_missing
echo [MISSING] %~2 was not found on PATH. Install it from %~3 and open a new terminal.
set "FAILED=1"
goto :eof

:check_node_version
node -e "process.exit(Number(process.versions.node.split('.')[0]) >= 20 ? 0 : 1)" >nul 2>&1
if errorlevel 1 goto :node_too_old
goto :eof
:node_too_old
echo [ERROR] Node.js 20 or newer is required. Update it from https://nodejs.org
set "FAILED=1"
goto :eof

:check_msvc
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" goto :msvc_missing
set "VSPATH="
for /f "usebackq delims=" %%p in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSPATH=%%p"
if not defined VSPATH goto :msvc_missing
echo [OK] Microsoft C++ build tools: !VSPATH!
goto :eof
:msvc_missing
echo [MISSING] Microsoft C++ Build Tools are required by Rust on Windows.
echo           Install "Build Tools for Visual Studio" from https://visualstudio.microsoft.com/visual-cpp-build-tools/
echo           and select the "Desktop development with C++" workload.
set "FAILED=1"
goto :eof

:check_webview2
reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" >nul 2>&1 && goto :webview2_ok
reg query "HKCU\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" >nul 2>&1 && goto :webview2_ok
echo [WARN] Microsoft Edge WebView2 Runtime was not detected. It ships with Windows 11 and is needed to run Dyscora.
echo        Download it from https://developer.microsoft.com/microsoft-edge/webview2/
goto :eof
:webview2_ok
echo [OK] Microsoft Edge WebView2 Runtime detected.
goto :eof
