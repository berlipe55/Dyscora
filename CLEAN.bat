@echo off
setlocal EnableExtensions
cd /d "%~dp0"

echo.
echo Dyscora - clean generated files
echo -------------------------------
echo Source code, documentation, configuration and user data are never touched.
echo.

call :remove_folder "%~dp0target"
call :remove_folder "%~dp0dist"
call :remove_folder "%~dp0release"
call :remove_folder "%~dp0src-tauri\gen"
if /i "%~1"=="/all" call :remove_folder "%~dp0node_modules"

echo.
echo [DONE] Generated files were removed.
if /i "%~1"=="/all" goto :done_all
echo        Use CLEAN.bat /all to also remove node_modules.
:done_all
exit /b 0

:remove_folder
if not exist %1 goto :eof
echo Removing %~1
rd /s /q %1
if exist %1 goto :remove_failed
goto :eof
:remove_failed
echo [ERROR] Could not remove %~1. Close any program that uses it and run CLEAN.bat again.
exit /b 1
