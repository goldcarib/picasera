import React, { useState } from 'react';
import { Palette, X } from 'lucide-react';
import { RgbColor } from '../../types';

interface ColorFilterProps {
  selectedColor: RgbColor | null;
  threshold: number;
  onColorSelect: (color: RgbColor | null, threshold: number) => void;
  hasColorData?: boolean; // Whether photos have color data extracted
  onExtractColors?: () => void; // Callback to start color extraction
}

const PRESET_COLORS: Array<{ name: string; rgb: RgbColor }> = [
  // Row 1: Reds, Oranges, Yellows
  { name: 'Red', rgb: { r: 224, g: 32, b: 32 } },
  { name: 'Dark Red', rgb: { r: 160, g: 32, b: 32 } },
  { name: 'Orange', rgb: { r: 224, g: 128, b: 32 } },
  { name: 'Coral', rgb: { r: 224, g: 128, b: 96 } },
  { name: 'Yellow', rgb: { r: 224, g: 224, b: 32 } },
  { name: 'Gold', rgb: { r: 192, g: 160, b: 32 } },
  { name: 'Beige', rgb: { r: 224, g: 224, b: 192 } },
  { name: 'Cream', rgb: { r: 224, g: 224, b: 208 } },
  { name: 'White', rgb: { r: 240, g: 240, b: 240 } },
  { name: 'Light Gray', rgb: { r: 192, g: 192, b: 192 } },
  
  // Row 2: Greens, Cyans, Blues
  { name: 'Green', rgb: { r: 32, g: 224, b: 32 } },
  { name: 'Dark Green', rgb: { r: 32, g: 128, b: 32 } },
  { name: 'Olive', rgb: { r: 128, g: 128, b: 64 } },
  { name: 'Cyan', rgb: { r: 32, g: 224, b: 224 } },
  { name: 'Teal', rgb: { r: 32, g: 160, b: 160 } },
  { name: 'Blue', rgb: { r: 32, g: 128, b: 224 } },
  { name: 'Dark Blue', rgb: { r: 32, g: 64, b: 160 } },
  { name: 'Sky Blue', rgb: { r: 96, g: 192, b: 224 } },
  { name: 'Gray', rgb: { r: 128, g: 128, b: 128 } },
  { name: 'Dark Gray', rgb: { r: 80, g: 80, b: 80 } },
  
  // Row 3: Purples, Pinks, Browns, Black
  { name: 'Purple', rgb: { r: 160, g: 32, b: 224 } },
  { name: 'Violet', rgb: { r: 128, g: 64, b: 192 } },
  { name: 'Lavender', rgb: { r: 160, g: 128, b: 224 } },
  { name: 'Pink', rgb: { r: 224, g: 96, b: 160 } },
  { name: 'Hot Pink', rgb: { r: 224, g: 64, b: 128 } },
  { name: 'Rose', rgb: { r: 224, g: 128, b: 160 } },
  { name: 'Brown', rgb: { r: 160, g: 96, b: 64 } },
  { name: 'Tan', rgb: { r: 192, g: 160, b: 128 } },
  { name: 'Sienna', rgb: { r: 160, g: 112, b: 80 } },
  { name: 'Black', rgb: { r: 32, g: 32, b: 32 } },
];

export const ColorFilter: React.FC<ColorFilterProps> = ({
  selectedColor,
  threshold,
  onColorSelect,
  hasColorData = true,
  onExtractColors,
}) => {
  const [showPalette, setShowPalette] = useState(false);
  const [localThreshold, setLocalThreshold] = useState(threshold);
  const [customColorHex, setCustomColorHex] = useState('#e02020');

  const rgbToHex = (color: RgbColor): string => {
    const toHex = (n: number) => n.toString(16).padStart(2, '0');
    return `#${toHex(color.r)}${toHex(color.g)}${toHex(color.b)}`;
  };

  const handleColorClick = (color: RgbColor) => {
    onColorSelect(color, localThreshold);
    setCustomColorHex(rgbToHex(color)); // Update custom color to match selected preset
    setShowPalette(false);
  };

  const handleClearColor = () => {
    onColorSelect(null, localThreshold);
    setShowPalette(false);
  };

  const handleThresholdChange = (value: number) => {
    setLocalThreshold(value);
    if (selectedColor) {
      onColorSelect(selectedColor, value);
    }
  };

  const hexToRgb = (hex: string): RgbColor => {
    const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex);
    return result ? {
      r: parseInt(result[1], 16),
      g: parseInt(result[2], 16),
      b: parseInt(result[3], 16)
    } : { r: 224, g: 32, b: 32 };
  };

  const handleCustomColorChange = (hex: string) => {
    setCustomColorHex(hex);
    const rgb = hexToRgb(hex);
    onColorSelect(rgb, localThreshold);
  };

  const colorToRgbString = (color: RgbColor) => {
    return `rgb(${color.r}, ${color.g}, ${color.b})`;
  };

  const isColorSelected = (color: RgbColor) => {
    return selectedColor && 
           selectedColor.r === color.r && 
           selectedColor.g === color.g && 
           selectedColor.b === color.b;
  };

  return (
    <div className="relative">
      <button
        onClick={() => setShowPalette(!showPalette)}
        className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white relative"
        title="Filter by color"
        aria-label="Filter by color"
      >
        <Palette className="w-5 h-5" />
        {selectedColor && (
          <div
            className="absolute -top-0.5 -right-0.5 w-3 h-3 rounded-full border-2 border-gray-800"
            style={{ backgroundColor: colorToRgbString(selectedColor) }}
          />
        )}
      </button>

      {showPalette && (
        <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 z-50 w-[560px]">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Filter by Color</h3>
            <button
              onClick={() => setShowPalette(false)}
              className="text-gray-400 hover:text-white transition-colors"
            >
              <X className="w-4 h-4" />
            </button>
          </div>

          {/* Show message if colors aren't extracted yet */}
          {!hasColorData && (
            <div className="mb-3 p-3 bg-yellow-900/20 border border-yellow-700/30 rounded-lg">
              <p className="text-xs text-yellow-200 mb-2">
                Color data hasn't been extracted yet. Extract colors to enable filtering.
              </p>
              {onExtractColors && (
                <button
                  onClick={() => {
                    onExtractColors();
                    setShowPalette(false);
                  }}
                  className="w-full px-3 py-1.5 bg-yellow-600 hover:bg-yellow-500 text-white rounded text-xs transition-colors"
                >
                  Extract Colors Now
                </button>
              )}
            </div>
          )}

          {/* Preset color swatches */}
          <div className="mb-3">
            <label className="text-xs text-gray-400 mb-2 block font-medium">
              Quick Presets
            </label>
            <div className="grid grid-cols-10 gap-2">
              {PRESET_COLORS.map((preset) => (
                <button
                  key={preset.name}
                  onClick={() => handleColorClick(preset.rgb)}
                  className={`w-12 h-12 rounded-lg transition-all ${
                    isColorSelected(preset.rgb)
                      ? 'ring-2 ring-white ring-offset-2 ring-offset-gray-800 scale-110'
                      : 'hover:scale-105'
                  }`}
                  style={{ backgroundColor: colorToRgbString(preset.rgb) }}
                  title={preset.name}
                />
              ))}
            </div>
          </div>

          {/* Custom color picker */}
          <div className="mb-3 p-2 bg-gray-700/50 rounded-lg border border-gray-600">
            <label className="text-xs text-gray-400 mb-1.5 block font-medium">
              Custom Color
            </label>
            <div className="flex items-center gap-2">
              <input
                type="color"
                value={customColorHex}
                onChange={(e) => handleCustomColorChange(e.target.value)}
                className="w-10 h-10 rounded-lg cursor-pointer border-2 border-gray-600 bg-transparent"
                title="Pick any color"
              />
              <input
                type="text"
                value={customColorHex.toUpperCase()}
                onChange={(e) => {
                  const hex = e.target.value;
                  if (/^#[0-9A-Fa-f]{0,6}$/.test(hex)) {
                    setCustomColorHex(hex);
                    if (hex.length === 7) {
                      handleCustomColorChange(hex);
                    }
                  }
                }}
                className="flex-1 px-2 py-1.5 bg-gray-800 border border-gray-600 rounded-lg text-white text-xs font-mono focus:outline-none focus:border-white/30"
                placeholder="#E02020"
                maxLength={7}
              />
            </div>
          </div>

          {/* Threshold slider */}
          {selectedColor && (
            <div className="mb-3">
              <label className="text-xs text-gray-400 mb-2 block">
                Similarity: {localThreshold}%
              </label>
              <input
                type="range"
                min="10"
                max="100"
                value={localThreshold}
                onChange={(e) => handleThresholdChange(parseInt(e.target.value))}
                className="w-full h-2 bg-gray-700 rounded-lg appearance-none cursor-pointer accent-white"
              />
              <div className="flex justify-between text-xs text-gray-500 mt-1">
                <span>Strict</span>
                <span>Loose</span>
              </div>
            </div>
          )}

          {/* Clear button */}
          {selectedColor && (
            <button
              onClick={handleClearColor}
              className="w-full flex items-center justify-center gap-2 px-3 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg text-sm transition-colors"
            >
              <X className="w-4 h-4" />
              Clear color filter
            </button>
          )}
        </div>
      )}
    </div>
  );
};
