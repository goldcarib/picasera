import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ColorGradingPreset, ColorGradingParams } from '../../types/colorGrading';

interface PresetBrowserProps {
  onLoadPreset: (params: ColorGradingParams) => void;
  currentParams: ColorGradingParams;
}

export const PresetBrowser: React.FC<PresetBrowserProps> = ({ onLoadPreset, currentParams }) => {
  const [presets, setPresets] = useState<ColorGradingPreset[]>([]);
  const [loading, setLoading] = useState(true);
  const [showSaveDialog, setShowSaveDialog] = useState(false);
  const [presetName, setPresetName] = useState('');
  const [deleteConfirm, setDeleteConfirm] = useState<string | null>(null);

  useEffect(() => {
    loadPresets();
  }, []);

  const loadPresets = async () => {
    setLoading(true);
    try {
      const loadedPresets = await invoke<ColorGradingPreset[]>('get_color_grading_presets');
      setPresets(loadedPresets);
    } catch (error) {
      console.error('Failed to load presets:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleSavePreset = async () => {
    if (!presetName.trim()) {
      alert('Please enter a preset name');
      return;
    }

    try {
      await invoke('save_color_grading_preset', {
        name: presetName,
        params: currentParams,
      });
      setPresetName('');
      setShowSaveDialog(false);
      await loadPresets();
    } catch (error) {
      console.error('Failed to save preset:', error);
      alert(`Failed to save preset: ${error}`);
    }
  };

  const handleLoadPreset = async (name: string) => {
    try {
      const params = await invoke<ColorGradingParams>('load_color_grading_preset', { name });
      onLoadPreset(params);
    } catch (error) {
      console.error('Failed to load preset:', error);
      alert(`Failed to load preset: ${error}`);
    }
  };

  const handleDeletePreset = async (name: string) => {
    try {
      await invoke('delete_color_grading_preset', { name });
      setDeleteConfirm(null);
      await loadPresets();
    } catch (error) {
      console.error('Failed to delete preset:', error);
      alert(`Failed to delete preset: ${error}`);
    }
  };

  const formatDate = (timestamp: number) => {
    const date = new Date(timestamp * 1000);
    return date.toLocaleDateString();
  };

  return (
    <div className="flex flex-col h-full space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold text-white/90">Saved Presets</h3>
        <button
          onClick={() => setShowSaveDialog(true)}
          className="px-3 py-1.5 bg-white/10 hover:bg-white/20 text-white rounded-lg text-xs font-medium transition-colors flex items-center gap-1"
        >
          <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M12 4v16m8-8H4"
            />
          </svg>
          Save Current
        </button>
      </div>

      {/* Save Dialog */}
      {showSaveDialog && (
        <div className="p-4 bg-white/5 border border-white/10 rounded-lg space-y-3">
          <input
            type="text"
            placeholder="Preset name..."
            value={presetName}
            onChange={(e) => setPresetName(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleSavePreset()}
            className="w-full px-3 py-2 bg-white/5 border border-white/10 rounded text-white placeholder-white/40 focus:outline-none focus:ring-2 focus:ring-white/20"
            autoFocus
          />
          <div className="flex gap-2">
            <button
              onClick={handleSavePreset}
              className="flex-1 px-3 py-2 bg-white hover:bg-white/90 text-black rounded text-sm font-medium transition-colors"
            >
              Save
            </button>
            <button
              onClick={() => {
                setShowSaveDialog(false);
                setPresetName('');
              }}
              className="flex-1 px-3 py-2 bg-white/5 hover:bg-white/10 text-white rounded text-sm font-medium transition-colors"
            >
              Cancel
            </button>
          </div>
        </div>
      )}

      {/* Presets List */}
      <div className="flex-1 overflow-y-auto space-y-2">
        {loading ? (
          <div className="text-center text-white/60 py-8">Loading presets...</div>
        ) : presets.length === 0 ? (
          <div className="text-center text-white/60 py-8">
            <p>No presets saved yet</p>
            <p className="text-xs mt-2">Click "Save Current" to create your first preset</p>
          </div>
        ) : (
          presets.map((preset) => (
            <div
              key={preset.name}
              className="group p-3 bg-white/5 hover:bg-white/10 border border-white/10 rounded-lg transition-colors"
            >
              {deleteConfirm === preset.name ? (
                <div className="space-y-2">
                  <p className="text-sm text-white/90">Delete "{preset.name}"?</p>
                  <div className="flex gap-2">
                    <button
                      onClick={() => handleDeletePreset(preset.name)}
                      className="flex-1 px-3 py-1.5 bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded text-xs font-medium transition-colors"
                    >
                      Delete
                    </button>
                    <button
                      onClick={() => setDeleteConfirm(null)}
                      className="flex-1 px-3 py-1.5 bg-white/5 hover:bg-white/10 text-white rounded text-xs font-medium transition-colors"
                    >
                      Cancel
                    </button>
                  </div>
                </div>
              ) : (
                <>
                  <div className="flex items-start justify-between mb-2">
                    <div className="flex-1">
                      <h4 className="text-sm font-medium text-white truncate">{preset.name}</h4>
                      <p className="text-xs text-white/50 mt-0.5">{formatDate(preset.created_at)}</p>
                    </div>
                    <button
                      onClick={() => setDeleteConfirm(preset.name)}
                      className="opacity-0 group-hover:opacity-100 p-1 hover:bg-white/10 rounded transition-all"
                      title="Delete preset"
                    >
                      <svg
                        className="w-4 h-4 text-white/60 hover:text-red-400"
                        fill="none"
                        stroke="currentColor"
                        viewBox="0 0 24 24"
                      >
                        <path
                          strokeLinecap="round"
                          strokeLinejoin="round"
                          strokeWidth={2}
                          d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
                        />
                      </svg>
                    </button>
                  </div>
                  <button
                    onClick={() => handleLoadPreset(preset.name)}
                    className="w-full px-3 py-1.5 bg-white/5 hover:bg-white/10 text-white rounded text-xs font-medium transition-colors"
                  >
                    Load Preset
                  </button>
                </>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
};
