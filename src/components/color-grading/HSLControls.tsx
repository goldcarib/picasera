import React from 'react';
import { HSLAdjustments, HSLChannelAdjustment } from '../../types/colorGrading';

interface HSLControlsProps {
  adjustments: HSLAdjustments;
  onChange: (adjustments: HSLAdjustments) => void;
}

const COLOR_CHANNELS = [
  { key: 'red', label: 'Red', color: 'rgb(239, 68, 68)' },
  { key: 'orange', label: 'Orange', color: 'rgb(249, 115, 22)' },
  { key: 'yellow', label: 'Yellow', color: 'rgb(234, 179, 8)' },
  { key: 'green', label: 'Green', color: 'rgb(34, 197, 94)' },
  { key: 'cyan', label: 'Cyan', color: 'rgb(6, 182, 212)' },
  { key: 'blue', label: 'Blue', color: 'rgb(59, 130, 246)' },
  { key: 'purple', label: 'Purple', color: 'rgb(168, 85, 247)' },
  { key: 'magenta', label: 'Magenta', color: 'rgb(236, 72, 153)' },
] as const;

export const HSLControls: React.FC<HSLControlsProps> = ({ adjustments, onChange }) => {
  const [selectedChannel, setSelectedChannel] = React.useState<keyof HSLAdjustments>('red');

  const handleChannelChange = (
    channel: keyof HSLAdjustments,
    property: keyof HSLChannelAdjustment,
    value: number
  ) => {
    onChange({
      ...adjustments,
      [channel]: {
        ...adjustments[channel],
        [property]: value,
      },
    });
  };

  const handleReset = (channel: keyof HSLAdjustments) => {
    onChange({
      ...adjustments,
      [channel]: {
        hue: 0,
        saturation: 0,
        luminance: 0,
      },
    });
  };

  const handleResetAll = () => {
    const resetAdjustments: HSLAdjustments = {
      red: { hue: 0, saturation: 0, luminance: 0 },
      orange: { hue: 0, saturation: 0, luminance: 0 },
      yellow: { hue: 0, saturation: 0, luminance: 0 },
      green: { hue: 0, saturation: 0, luminance: 0 },
      cyan: { hue: 0, saturation: 0, luminance: 0 },
      blue: { hue: 0, saturation: 0, luminance: 0 },
      purple: { hue: 0, saturation: 0, luminance: 0 },
      magenta: { hue: 0, saturation: 0, luminance: 0 },
    };
    onChange(resetAdjustments);
  };

  const currentAdjustment = adjustments[selectedChannel];

  return (
    <div className="flex flex-col h-full">
      {/* Channel Selector */}
      <div className="flex items-center gap-2 mb-4 flex-wrap">
        {COLOR_CHANNELS.map(({ key, label, color }) => (
          <button
            key={key}
            onClick={() => setSelectedChannel(key as keyof HSLAdjustments)}
            className={`px-3 py-1.5 rounded-lg text-sm font-medium transition-all ${
              selectedChannel === key
                ? 'bg-white/20 text-white ring-2 ring-white/30'
                : 'bg-white/5 text-white/70 hover:bg-white/10'
            }`}
            style={{
              borderLeft: `3px solid ${color}`,
            }}
          >
            {label}
          </button>
        ))}
      </div>

      {/* Controls */}
      <div className="flex-1 space-y-6">
        {/* Hue */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/90">Hue</label>
            <span className="text-xs text-white/60">{currentAdjustment.hue.toFixed(0)}°</span>
          </div>
          <input
            type="range"
            min="-180"
            max="180"
            step="1"
            value={currentAdjustment.hue}
            onChange={(e) =>
              handleChannelChange(selectedChannel, 'hue', parseFloat(e.target.value))
            }
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>

        {/* Saturation */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/90">Saturation</label>
            <span className="text-xs text-white/60">{currentAdjustment.saturation.toFixed(0)}</span>
          </div>
          <input
            type="range"
            min="-100"
            max="100"
            step="1"
            value={currentAdjustment.saturation}
            onChange={(e) =>
              handleChannelChange(selectedChannel, 'saturation', parseFloat(e.target.value))
            }
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>

        {/* Luminance */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium text-white/90">Luminance</label>
            <span className="text-xs text-white/60">{currentAdjustment.luminance.toFixed(0)}</span>
          </div>
          <input
            type="range"
            min="-100"
            max="100"
            step="1"
            value={currentAdjustment.luminance}
            onChange={(e) =>
              handleChannelChange(selectedChannel, 'luminance', parseFloat(e.target.value))
            }
            className="w-full h-2 bg-white/10 rounded-lg appearance-none cursor-pointer slider"
          />
        </div>
      </div>

      {/* Reset Buttons */}
      <div className="flex gap-2 mt-4 pt-4 border-t border-white/10">
        <button
          onClick={() => handleReset(selectedChannel)}
          className="flex-1 px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset {COLOR_CHANNELS.find((c) => c.key === selectedChannel)?.label}
        </button>
        <button
          onClick={handleResetAll}
          className="flex-1 px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset All
        </button>
      </div>
    </div>
  );
};
