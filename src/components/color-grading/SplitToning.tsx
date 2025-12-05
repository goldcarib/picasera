import React from 'react';
import { SplitToningParams } from '../../types/colorGrading';

interface SplitToningProps {
  params: SplitToningParams;
  onChange: (params: SplitToningParams) => void;
}

export const SplitToning: React.FC<SplitToningProps> = ({ params, onChange }) => {
  const handleHighlightsHueChange = (hue: number) => {
    onChange({ ...params, highlights_hue: hue });
  };

  const handleHighlightsSaturationChange = (saturation: number) => {
    onChange({ ...params, highlights_saturation: saturation });
  };

  const handleShadowsHueChange = (hue: number) => {
    onChange({ ...params, shadows_hue: hue });
  };

  const handleShadowsSaturationChange = (saturation: number) => {
    onChange({ ...params, shadows_saturation: saturation });
  };

  const handleBalanceChange = (balance: number) => {
    onChange({ ...params, balance });
  };

  const handleReset = () => {
    onChange({
      highlights_hue: 0,
      highlights_saturation: 0,
      shadows_hue: 0,
      shadows_saturation: 0,
      balance: 0,
    });
  };

  // Convert hue to CSS color for preview
  const hueToColor = (hue: number, saturation: number): string => {
    return `hsl(${hue}, ${saturation}%, 50%)`;
  };

  return (
    <div className="flex flex-col h-full space-y-6">
      {/* Highlights */}
      <div className="space-y-4">
        <h3 className="text-sm font-semibold text-white/90 flex items-center gap-2">
          <div className="w-3 h-3 rounded-full bg-white/80" />
          Highlights
        </h3>

        {/* Highlights Hue */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/80">Hue</label>
            <div className="flex items-center gap-2">
              <div
                className="w-6 h-6 rounded border border-white/20"
                style={{
                  backgroundColor: hueToColor(params.highlights_hue, params.highlights_saturation),
                }}
              />
              <span className="text-xs text-white/60 w-12 text-right">
                {params.highlights_hue.toFixed(0)}°
              </span>
            </div>
          </div>
          <input
            type="range"
            min="0"
            max="360"
            step="1"
            value={params.highlights_hue}
            onChange={(e) => handleHighlightsHueChange(parseFloat(e.target.value))}
            className="w-full h-2 bg-gradient-to-r from-red-500 via-green-500 to-blue-500 rounded-lg appearance-none cursor-pointer"
            style={{
              background:
                'linear-gradient(to right, #ef4444, #f59e0b, #eab308, #22c55e, #06b6d4, #3b82f6, #8b5cf6, #ec4899, #ef4444)',
            }}
          />
        </div>

        {/* Highlights Saturation */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/80">Saturation</label>
            <span className="text-xs text-white/60">{params.highlights_saturation.toFixed(0)}</span>
          </div>
          <input
            type="range"
            min="0"
            max="100"
            step="1"
            value={params.highlights_saturation}
            onChange={(e) => handleHighlightsSaturationChange(parseFloat(e.target.value))}
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>
      </div>

      {/* Balance */}
      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <label className="text-sm font-medium text-white/90">Balance</label>
          <span className="text-xs text-white/60">{params.balance.toFixed(0)}</span>
        </div>
        <input
          type="range"
          min="-100"
          max="100"
          step="1"
          value={params.balance}
          onChange={(e) => handleBalanceChange(parseFloat(e.target.value))}
          className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
        />
        <div className="flex justify-between text-xs text-white/50">
          <span>← Shadows</span>
          <span>Highlights →</span>
        </div>
      </div>

      {/* Shadows */}
      <div className="space-y-4">
        <h3 className="text-sm font-semibold text-white/90 flex items-center gap-2">
          <div className="w-3 h-3 rounded-full bg-black/80 border border-white/20" />
          Shadows
        </h3>

        {/* Shadows Hue */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/80">Hue</label>
            <div className="flex items-center gap-2">
              <div
                className="w-6 h-6 rounded border border-white/20"
                style={{
                  backgroundColor: hueToColor(params.shadows_hue, params.shadows_saturation),
                }}
              />
              <span className="text-xs text-white/60 w-12 text-right">
                {params.shadows_hue.toFixed(0)}°
              </span>
            </div>
          </div>
          <input
            type="range"
            min="0"
            max="360"
            step="1"
            value={params.shadows_hue}
            onChange={(e) => handleShadowsHueChange(parseFloat(e.target.value))}
            className="w-full h-2 rounded-lg appearance-none cursor-pointer"
            style={{
              background:
                'linear-gradient(to right, #ef4444, #f59e0b, #eab308, #22c55e, #06b6d4, #3b82f6, #8b5cf6, #ec4899, #ef4444)',
            }}
          />
        </div>

        {/* Shadows Saturation */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/80">Saturation</label>
            <span className="text-xs text-white/60">{params.shadows_saturation.toFixed(0)}</span>
          </div>
          <input
            type="range"
            min="0"
            max="100"
            step="1"
            value={params.shadows_saturation}
            onChange={(e) => handleShadowsSaturationChange(parseFloat(e.target.value))}
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>
      </div>

      {/* Reset Button */}
      <div className="pt-4 border-t border-white/10">
        <button
          onClick={handleReset}
          className="w-full px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset Split Toning
        </button>
      </div>
    </div>
  );
};
