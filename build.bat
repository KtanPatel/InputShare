@echo off
echo Building InputShare for Windows...
cargo build --release

if %ERRORLEVEL% EQU 0 (
    echo.
    echo ========================================
    echo Build successful!
    echo ========================================
    echo Windows binary: target\release\inputshare.exe
    echo.
    echo To build for Linux/macOS:
    echo 1. Copy entire InputShare folder to target machine
    echo 2. Run build.sh on Linux/macOS
    echo.
) else (
    echo Build failed!
    exit /b 1
)
