@echo off
echo Installing Picasera Extensions...
echo.

REM Get the Local AppData extensions directory
set "EXTENSIONS_DIR=%LOCALAPPDATA%\picasera\extensions"

REM Create extensions directory if it doesn't exist
if not exist "%EXTENSIONS_DIR%" (
    echo Creating extensions directory: %EXTENSIONS_DIR%
    mkdir "%EXTENSIONS_DIR%"
)

REM Install Batch Converter
echo Installing Batch Converter...
set "BATCH_DIR=%EXTENSIONS_DIR%\com.picasera.batch-converter"
if not exist "%BATCH_DIR%" mkdir "%BATCH_DIR%"
copy /Y "batch-converter\manifest.json" "%BATCH_DIR%\"
copy /Y "batch-converter\batch-converter.exe" "%BATCH_DIR%\"
if exist "batch-converter\settings-schema.json" copy /Y "batch-converter\settings-schema.json" "%BATCH_DIR%\"

REM Install Photo Collage
echo Installing Photo Collage...
set "COLLAGE_DIR=%EXTENSIONS_DIR%\com.picasera.photo-collage"
if not exist "%COLLAGE_DIR%" mkdir "%COLLAGE_DIR%"
copy /Y "photo-collage\manifest.json" "%COLLAGE_DIR%\"
copy /Y "photo-collage\photo-collage.exe" "%COLLAGE_DIR%\"
if exist "photo-collage\settings-schema.json" copy /Y "photo-collage\settings-schema.json" "%COLLAGE_DIR%\"

REM Install Duplicate Finder
echo Installing Duplicate Finder...
set "DUPLICATE_DIR=%EXTENSIONS_DIR%\com.picasera.duplicate-finder"
if not exist "%DUPLICATE_DIR%" mkdir "%DUPLICATE_DIR%"
copy /Y "duplicate-finder\manifest.json" "%DUPLICATE_DIR%\"
copy /Y "duplicate-finder\duplicate-finder.exe" "%DUPLICATE_DIR%\"
if exist "duplicate-finder\settings-schema.json" copy /Y "duplicate-finder\settings-schema.json" "%DUPLICATE_DIR%\"

echo.
echo ========================================
echo Extensions installed successfully!
echo Location: %EXTENSIONS_DIR%
echo ========================================
echo.
echo Installed extensions:
echo   - Batch Converter
echo   - Photo Collage
echo   - Duplicate Finder
echo.
echo Please restart Picasera to load the extensions.
echo.
pause
