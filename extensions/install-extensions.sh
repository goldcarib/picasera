#!/bin/bash

echo "Installing Picasera Extensions..."
echo ""

# Determine the extensions directory based on OS
# Note: Using local data directory (not roaming) for all platforms
if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS - Application Support is the local data directory
    EXTENSIONS_DIR="$HOME/Library/Application Support/picasera/extensions"
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux - .local/share is the local data directory
    EXTENSIONS_DIR="$HOME/.local/share/picasera/extensions"
else
    echo "Unsupported operating system: $OSTYPE"
    exit 1
fi

# Create extensions directory if it doesn't exist
if [ ! -d "$EXTENSIONS_DIR" ]; then
    echo "Creating extensions directory: $EXTENSIONS_DIR"
    mkdir -p "$EXTENSIONS_DIR"
fi

# Install Batch Converter
echo "Installing Batch Converter..."
BATCH_DIR="$EXTENSIONS_DIR/com.picasera.batch-converter"
mkdir -p "$BATCH_DIR"
cp "batch-converter/manifest.json" "$BATCH_DIR/"
cp "batch-converter/batch-converter" "$BATCH_DIR/"
chmod +x "$BATCH_DIR/batch-converter"
[ -f "batch-converter/settings-schema.json" ] && cp "batch-converter/settings-schema.json" "$BATCH_DIR/"

# Install Photo Collage
echo "Installing Photo Collage..."
COLLAGE_DIR="$EXTENSIONS_DIR/com.picasera.photo-collage"
mkdir -p "$COLLAGE_DIR"
cp "photo-collage/manifest.json" "$COLLAGE_DIR/"
cp "photo-collage/photo-collage" "$COLLAGE_DIR/"
chmod +x "$COLLAGE_DIR/photo-collage"
[ -f "photo-collage/settings-schema.json" ] && cp "photo-collage/settings-schema.json" "$COLLAGE_DIR/"

# Install Duplicate Finder
echo "Installing Duplicate Finder..."
DUPLICATE_DIR="$EXTENSIONS_DIR/com.picasera.duplicate-finder"
mkdir -p "$DUPLICATE_DIR"
cp "duplicate-finder/manifest.json" "$DUPLICATE_DIR/"
cp "duplicate-finder/duplicate-finder" "$DUPLICATE_DIR/"
chmod +x "$DUPLICATE_DIR/duplicate-finder"
[ -f "duplicate-finder/settings-schema.json" ] && cp "duplicate-finder/settings-schema.json" "$DUPLICATE_DIR/"

echo ""
echo "========================================"
echo "Extensions installed successfully!"
echo "Location: $EXTENSIONS_DIR"
echo "========================================"
echo ""
echo "Installed extensions:"
echo "  - Batch Converter"
echo "  - Photo Collage"
echo "  - Duplicate Finder"
echo ""
echo "Please restart Picasera to load the extensions."
echo ""
