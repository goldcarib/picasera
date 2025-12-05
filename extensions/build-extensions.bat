@echo off
echo ========================================
echo Building Picasera Extensions
echo ========================================
echo.

REM Build Batch Converter
echo Building Batch Converter...
cd batch-converter
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo Failed to build Batch Converter
    pause
    exit /b 1
)
copy /Y target\release\batch-converter.exe .
echo ✓ Batch Converter built successfully
cd ..
echo.

REM Build Photo Collage
echo Building Photo Collage...
cd photo-collage
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo Failed to build Photo Collage
    pause
    exit /b 1
)
copy /Y target\release\photo-collage.exe .
echo ✓ Photo Collage built successfully
cd ..
echo.

REM Build Duplicate Finder (if not already built)
echo Building Duplicate Finder...
cd duplicate-finder
cargo build --release
if %ERRORLEVEL% NEQ 0 (
    echo Failed to build Duplicate Finder
    pause
    exit /b 1
)
copy /Y target\release\duplicate-finder.exe .
echo ✓ Duplicate Finder built successfully
cd ..
echo.

echo ========================================
echo All extensions built successfully!
echo ========================================
echo.
echo Next steps:
echo 1. Copy extensions to app directory:
echo    xcopy /E /I batch-converter "%%APPDATA%%\picasera\extensions\com.picasera.batch-converter"
echo    xcopy /E /I photo-collage "%%APPDATA%%\picasera\extensions\com.picasera.photo-collage"
echo    xcopy /E /I duplicate-finder "%%APPDATA%%\picasera\extensions\com.picasera.duplicate-finder"
echo.
echo 2. Restart Picasera or click "Scan for New" in Settings
echo.
pause
