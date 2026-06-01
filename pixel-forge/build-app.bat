@echo off
echo ==========================================
echo   PixelForge Build
echo ==========================================
echo.
echo [1/2] Building frontend...
call npm run build
if %errorlevel% neq 0 (
    echo.
    echo Frontend build FAILED!
    pause
    exit /b 1
)
echo.
echo [2/2] Building Tauri app...
call npm run tauri build
if %errorlevel% neq 0 (
    echo.
    echo Tauri build FAILED!
    pause
    exit /b 1
)
echo.
echo ==========================================
echo   Build SUCCESS!
echo ==========================================
echo.
echo exe: src-tauri\target\release\pixel-forge.exe
echo.
pause