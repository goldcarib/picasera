import React, { useState } from 'react';

interface LUTBrowserProps {
  lutPath: string | null;
  lutIntensity: number;
  onLutPathChange: (path: string | null) => void;
  onIntensityChange: (intensity: number) => void;
}

// Predefined LUT presets (placeholder - will be loaded from files in future)
const LUT_PRESETS = [
  { id: 'none', name: 'None', path: null, description: 'No LUT applied' },
  { id: 'warm', name: 'Warm Sunset', path: '/luts/warm.cube', description: 'Warm golden tones' },
  { id: 'cool', name: 'Cool Blue', path: '/luts/cool.cube', description: 'Cool blue tones' },
  { id: 'vintage', name: 'Vintage Film', path: '/luts/vintage.cube', description: 'Classic film look' },
  { id: 'cinematic', name: 'Cinematic', path: '/luts/cinematic.cube', description: 'Movie-like colors' },
  { id: 'bw', name: 'Black & White', path: '/luts/bw.cube', description: 'Monochrome conversion' },
  { id: 'sepia', name: 'Sepia', path: '/luts/sepia.cube', description: 'Vintage sepia tone' },
  { id: 'vibrant', name: 'Vibrant', path: '/luts/vibrant.cube', description: 'Enhanced colors' },
];

export const LUTBrowser: React.FC<LUTBrowserProps> = ({
  lutPath,
  lutIntensity,
  onLutPathChange,
  onIntensityChange,
}) => {
  const [searchQuery, setSearchQuery] = useState('');

  const filteredPresets = LUT_PRESETS.filter((preset) =>
    preset.name.toLowerCase().includes(searchQuery.toLowerCase())
  );

  const handlePresetClick = (path: string | null) => {
    onLutPathChange(path);
  };

  const handleImportLUT = () => {
    // TODO: Implement file picker for importing custom LUT files
    alert('LUT import will be implemented in a future update');
  };

  return (
    <div className="flex flex-col h-full space-y-4">
      {/* Search */}
      <div>
        <input
          type="text"
          placeholder="Search LUTs..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          className="w-full px-3 py-2 bg-white/5 border border-white/10 rounded-lg text-white placeholder-white/40 focus:outline-none focus:ring-2 focus:ring-white/20"
        />
      </div>

      {/* Intensity Slider */}
      {lutPath && (
        <div className="space-y-2">
          <div className="flex items-center justify-between">
            <label className="text-sm font-medium text-white/90">Intensity</label>
            <span className="text-xs text-white/60">{(lutIntensity * 100).toFixed(0)}%</span>
          </div>
          <input
            type="range"
            min="0"
            max="1"
            step="0.01"
            value={lutIntensity}
            onChange={(e) => onIntensityChange(parseFloat(e.target.value))}
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>
      )}

      {/* LUT Grid */}
      <div className="flex-1 overflow-y-auto">
        <div className="grid grid-cols-2 gap-3">
          {filteredPresets.map((preset) => (
            <button
              key={preset.id}
              onClick={() => handlePresetClick(preset.path)}
              className={`group relative aspect-square rounded-lg overflow-hidden transition-all ${
                lutPath === preset.path
                  ? 'ring-2 ring-white/50 bg-white/10'
                  : 'bg-white/5 hover:bg-white/10'
              }`}
            >
              {/* Thumbnail placeholder */}
              <div className="absolute inset-0 flex items-center justify-center bg-gradient-to-br from-gray-700 to-gray-900">
                <div className="text-4xl opacity-30">🎨</div>
              </div>

              {/* Overlay */}
              <div className="absolute inset-0 bg-gradient-to-t from-black/80 via-black/20 to-transparent opacity-0 group-hover:opacity-100 transition-opacity" />

              {/* Info */}
              <div className="absolute bottom-0 left-0 right-0 p-2 text-left">
                <div className="text-sm font-medium text-white truncate">{preset.name}</div>
                <div className="text-xs text-white/60 truncate">{preset.description}</div>
              </div>

              {/* Selected indicator */}
              {lutPath === preset.path && (
                <div className="absolute top-2 right-2 w-6 h-6 bg-white rounded-full flex items-center justify-center">
                  <svg
                    className="w-4 h-4 text-black"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth={3}
                      d="M5 13l4 4L19 7"
                    />
                  </svg>
                </div>
              )}
            </button>
          ))}
        </div>
      </div>

      {/* Import Button */}
      <div className="pt-4 border-t border-white/10">
        <button
          onClick={handleImportLUT}
          className="w-full px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors flex items-center justify-center gap-2"
        >
          <svg
            className="w-4 h-4"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
            />
          </svg>
          Import Custom LUT
        </button>
      </div>
    </div>
  );
};
