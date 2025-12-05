import React, { useState } from 'react';
import { Check, X, RotateCcw } from 'lucide-react';
import { VIEWER_Z_INDEX } from './zIndexConstants';

interface FilterPanelProps {
  onApply: (brightness: number, contrast: number, saturation: number) => void;
  onCancel: () => void;
  onChange?: (brightness: number, contrast: number, saturation: number) => void;
  isVisible?: boolean;
}

// Preset filter definitions
const PRESETS = [
  { name: 'None', brightness: 0, contrast: 0, saturation: 0 },
  { name: 'B&W', brightness: 0, contrast: 10, saturation: -100 },
  { name: 'Sepia', brightness: 10, contrast: 5, saturation: -40 },
  { name: 'Vintage', brightness: -10, contrast: 20, saturation: -30 },
  { name: 'Vivid', brightness: 5, contrast: 15, saturation: 30 },
  { name: 'Warm', brightness: 10, contrast: 0, saturation: 20 },
  { name: 'Cool', brightness: -5, contrast: 5, saturation: -10 },
];

export const FilterPanel: React.FC<FilterPanelProps> = ({ onApply, onCancel, onChange, isVisible = true }) => {
  const [brightness, setBrightness] = useState(0);
  const [contrast, setContrast] = useState(0);
  const [saturation, setSaturation] = useState(0);

  // Notify parent of changes for real-time preview
  React.useEffect(() => {
    onChange?.(brightness, contrast, saturation);
  }, [brightness, contrast, saturation, onChange]);

  const handleReset = () => {
    setBrightness(0);
    setContrast(0);
    setSaturation(0);
  };

  const applyPreset = (preset: typeof PRESETS[0]) => {
    setBrightness(preset.brightness);
    setContrast(preset.contrast);
    setSaturation(preset.saturation);
  };

  const handleApply = () => {
    onApply(brightness, contrast, saturation);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleApply();
    } else if (e.key === 'Escape') {
      onCancel();
    }
  };

  // Generate CSS filter string for preview
  const getFilterStyle = () => {
    const filters = [];
    if (brightness !== 0) {
      filters.push(`brightness(${1 + brightness / 100})`);
    }
    if (contrast !== 0) {
      filters.push(`contrast(${1 + contrast / 100})`);
    }
    if (saturation !== 0) {
      filters.push(`saturate(${1 + saturation / 100})`);
    }
    return filters.length > 0 ? filters.join(' ') : 'none';
  };

  return (
    <div
      className={`absolute right-4 top-20 bg-black/40 backdrop-blur-xl border border-white/10 rounded-xl p-5 w-[340px] shadow-2xl transition-all duration-300 ease-out ${
        isVisible ? 'translate-x-0 opacity-100' : 'translate-x-8 opacity-0'
      }`}
      style={{ zIndex: VIEWER_Z_INDEX.EDIT_PANEL }}
      onKeyDown={handleKeyDown}
    >
      <h3 className="text-lg font-semibold text-white mb-4">Adjust Filters</h3>

      {/* Preset filters */}
      <div className="mb-6">
        <label className="text-sm text-gray-300 mb-2 block">Presets</label>
        <div className="grid grid-cols-4 gap-2">
          {PRESETS.map((preset) => (
            <button
              key={preset.name}
              onClick={() => applyPreset(preset)}
              className={`px-3 py-2 rounded-lg text-xs transition-colors ${
                brightness === preset.brightness &&
                contrast === preset.contrast &&
                saturation === preset.saturation
                  ? 'bg-white/90 text-black font-medium'
                  : 'bg-white/10 text-gray-300 hover:bg-white/20'
              }`}
            >
              {preset.name}
            </button>
          ))}
        </div>
      </div>

      {/* Brightness slider */}
      <div className="mb-4">
        <div className="flex justify-between items-center mb-2">
          <label className="text-sm text-gray-300">Brightness</label>
          <span className="text-sm text-gray-400">{brightness > 0 ? '+' : ''}{brightness}</span>
        </div>
        <input
          type="range"
          min="-100"
          max="100"
          value={brightness}
          onChange={(e) => setBrightness(Number(e.target.value))}
          className="w-full h-2 bg-white/20 rounded-lg appearance-none cursor-pointer accent-white"
        />
      </div>

      {/* Contrast slider */}
      <div className="mb-4">
        <div className="flex justify-between items-center mb-2">
          <label className="text-sm text-gray-300">Contrast</label>
          <span className="text-sm text-gray-400">{contrast > 0 ? '+' : ''}{contrast}</span>
        </div>
        <input
          type="range"
          min="-100"
          max="100"
          value={contrast}
          onChange={(e) => setContrast(Number(e.target.value))}
          className="w-full h-2 bg-white/20 rounded-lg appearance-none cursor-pointer accent-white"
        />
      </div>

      {/* Saturation slider */}
      <div className="mb-6">
        <div className="flex justify-between items-center mb-2">
          <label className="text-sm text-gray-300">Saturation</label>
          <span className="text-sm text-gray-400">{saturation > 0 ? '+' : ''}{saturation}</span>
        </div>
        <input
          type="range"
          min="-100"
          max="100"
          value={saturation}
          onChange={(e) => setSaturation(Number(e.target.value))}
          className="w-full h-2 bg-white/20 rounded-lg appearance-none cursor-pointer accent-white"
        />
      </div>

      {/* Preview note */}
      <div className="mb-4 p-3 bg-white/5 border border-white/10 rounded-lg text-sm text-gray-300">
        <p>Preview is shown in real-time. Click Apply to save changes.</p>
      </div>

      {/* Action buttons */}
      <div className="flex gap-2">
        <button
          onClick={handleReset}
          className="flex items-center justify-center gap-1.5 bg-white/10 hover:bg-white/20 text-white px-3 py-2 rounded-lg transition-colors text-sm"
        >
          <RotateCcw className="w-4 h-4" />
          Reset
        </button>
        <button
          onClick={onCancel}
          className="flex items-center justify-center gap-1.5 bg-white/10 hover:bg-white/20 text-white px-3 py-2 rounded-lg transition-colors text-sm"
        >
          <X className="w-4 h-4" />
          Cancel
        </button>
        <button
          onClick={handleApply}
          disabled={brightness === 0 && contrast === 0 && saturation === 0}
          className="flex items-center justify-center gap-1.5 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-3 py-2 rounded-lg transition-colors text-sm font-medium"
        >
          <Check className="w-4 h-4" />
          Apply
        </button>
      </div>

      {/* Keyboard hints - improved visibility */}
      <div className="mt-4 text-xs text-white/70 text-center font-medium">
        Enter to apply • ESC to cancel
      </div>

      {/* Hidden style element for preview */}
      <style>{`
        .filter-preview {
          filter: ${getFilterStyle()};
        }
      `}</style>
    </div>
  );
};
