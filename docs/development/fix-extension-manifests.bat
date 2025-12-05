@echo off
echo Fixing extension manifests...
echo.

REM Delete old extension directories
echo Removing old extension directories...
rmdir /S /Q "%APPDATA%\picasera\extensions\com.picasera.batch-converter" 2>nul
rmdir /S /Q "%APPDATA%\picasera\extensions\com.picasera.photo-collage" 2>nul
rmdir /S /Q "%APPDATA%\picasera\extensions\com.picasera.duplicate-finder" 2>nul

REM Copy new extensions with correct manifests
echo.
echo Copying extensions with correct manifests...
xcopy /E /I extensions\batch-converter "%APPDATA%\picasera\extensions\com.picasera.batch-converter"
xcopy /E /I extensions\photo-collage "%APPDATA%\picasera\extensions\com.picasera.photo-collage"
xcopy /E /I extensions\duplicate-finder "%APPDATA%\picasera\extensions\com.picasera.duplicate-finder"

echo.
echo Done! Restart Picasera to see the changes.
pause
