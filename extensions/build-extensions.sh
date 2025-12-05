#!/bin/bash

echo "========================================"
echo "Building Picasera Extensions"
echo "========================================"
echo ""

# Build Batch Converter
echo "Building Batch Converter..."
cd batch-converter
cargo build --release
if [ $? -ne 0 ]; then
    echo "Failed to build Batch Converter"
    exit 1
fi
cp target/release/batch-converter .
chmod +x batch-converter
echo "✓ Batch Converter built successfully"
cd ..
echo ""

# Build Photo Collage
echo "Building Photo Collage..."
cd photo-collage
cargo build --release
if [ $? -ne 0 ]; then
    echo "Failed to build Photo Collage"
    exit 1
fi
cp target/release/photo-collage .
chmod +x photo-collage
echo "✓ Photo Collage built successfully"
cd ..
echo ""

# Build Duplicate Finder (if not already built)
echo "Building Duplicate Finder..."
cd duplicate-finder
cargo build --release
if [ $? -ne 0 ]; then
    echo "Failed to build Duplicate Finder"
    exit 1
fi
cp target/release/duplicate-finder .
chmod +x duplicate-finder
echo "✓ Duplicate Finder built successfully"
cd ..
echo ""

echo "========================================"
echo "All extensions built successfully!"
echo "========================================"
echo ""
echo "Next steps:"
echo "1. Copy extensions to app directory:"
echo "   macOS:"
echo "     cp -r batch-converter ~/Library/Application\ Support/picasera/extensions/com.picasera.batch-converter"
echo "     cp -r photo-collage ~/Library/Application\ Support/picasera/extensions/com.picasera.photo-collage"
echo "     cp -r duplicate-finder ~/Library/Application\ Support/picasera/extensions/com.picasera.duplicate-finder"
echo ""
echo "   Linux:"
echo "     cp -r batch-converter ~/.local/share/picasera/extensions/com.picasera.batch-converter"
echo "     cp -r photo-collage ~/.local/share/picasera/extensions/com.picasera.photo-collage"
echo "     cp -r duplicate-finder ~/.local/share/picasera/extensions/com.picasera.duplicate-finder"
echo ""
echo "2. Restart Picasera or click 'Scan for New' in Settings"
echo ""
