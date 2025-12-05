@echo off
echo ========================================
echo Batch Converter Extension Installer
echo ========================================
echo.

REM Create extension directory
echo Creating extension directory...
mkdir "%LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter" 2>nul

REM Copy executable
echo Copying executable...
copy /Y "batch-converter\target\release\batch-converter.exe" "%LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter\" >nul
if errorlevel 1 (
    echo ERROR: Failed to copy executable
    echo Make sure you've built the extension first: cd batch-converter ^&^& cargo build --release
    pause
    exit /b 1
)

REM Copy manifest
echo Copying manifest...
copy /Y "batch-converter\manifest.json" "%LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter\" >nul
if errorlevel 1 (
    echo ERROR: Failed to copy manifest
    pause
    exit /b 1
)

REM Copy settings schema
echo Copying settings schema...
copy /Y "batch-converter\settings-schema.json" "%LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter\" >nul
if errorlevel 1 (
    echo ERROR: Failed to copy settings schema
    pause
    exit /b 1
)

echo.
echo ========================================
echo Installation Complete!
echo ========================================
echo.
echo Extension installed to:
echo %LOCALAPPDATA%\picasera\extensions\com.picasera.batch-converter\
echo.
echo Next steps:
echo 1. Restart Picasera (if running)
echo 2. Select photos in your library
echo 3. Click Extensions button (puzzle icon)
echo 4. Click "Batch Convert"
echo 5. Configure settings and convert!
echo.
pause
