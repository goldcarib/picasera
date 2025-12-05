import React, { useState, useEffect } from 'react';
import { Image } from 'lucide-react';
import { useAppStore } from '../../stores/appStore';
import { useTauri } from '../../hooks';
import { AppSettings } from '../../types';
import { ToastType } from '../Toast';
import { applyTheme } from '../../themes';

interface DisplayTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const DisplayTab: React.FC<DisplayTabProps> = ({ onToast }) => {
  const { settings, setSettings } = useAppStore();
  const { saveSettings } = useTauri();
  const [localSettings, setLocalSettings] = useState<AppSettings>(settings);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setLocalSettings(settings);
  }, [settings]);

  const updateLocalSetting = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setLocalSettings(prev => ({ ...prev, [key]: value }));
  };

  const handleSaveSettings = async () => {
    if (saving) return;

    try {
      setSaving(true);
      await saveSettings(localSettings);
      setSettings(localSettings);
      onToast('Settings saved successfully!', 'success');
    } catch (error) {
      console.error('Failed to save settings:', error);
      onToast(`Failed to save settings: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Image className="w-5 h-5" />
          Display Settings
        </h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-4">
          {/* Thumbnail Size */}
          <div>
            <label className="text-white font-medium block mb-2">
              Thumbnail Size: {localSettings.thumbnail_size}px
            </label>
            <input
              type="range"
              min="200"
              max="600"
              step="50"
              value={localSettings.thumbnail_size}
              onChange={(e) => updateLocalSetting('thumbnail_size', parseInt(e.target.value))}
              className="w-full"
            />
            <div className="flex justify-between text-xs text-gray-400 mt-1">
              <span>Small (200px)</span>
              <span>Large (600px)</span>
            </div>
          </div>

          {/* Gallery Layout */}
          <div>
            <label className="text-white font-medium block mb-2">Gallery Layout</label>
            <select
              value={localSettings.gallery_layout}
              onChange={(e) => updateLocalSetting('gallery_layout', e.target.value as 'grid' | 'masonry')}
              className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg border border-gray-600 focus:outline-none focus:border-white/50"
            >
              <option value="grid">Grid (Uniform) - Default</option>
              <option value="masonry">Justified (Google Photos style) - Maintains aspect ratios</option>
            </select>
            <p className="text-xs text-gray-400 mt-1">
              Grid uses uniform sizing with virtual scrolling. Justified packs photos into rows of consistent height.
            </p>
          </div>

          {/* Grid Columns */}
          <div>
            <label className="text-white font-medium block mb-2">Grid Columns</label>
            <select
              value={localSettings.grid_columns ?? 'auto'}
              onChange={(e) => updateLocalSetting('grid_columns', e.target.value === 'auto' ? null : parseInt(e.target.value))}
              className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg border border-gray-600 focus:outline-none focus:border-white/50"
            >
              <option value="auto">Auto</option>
              <option value="2">2 columns</option>
              <option value="3">3 columns</option>
              <option value="4">4 columns</option>
              <option value="5">5 columns</option>
              <option value="6">6 columns</option>
            </select>
          </div>

          {/* Slideshow Speed */}
          <div>
            <label className="text-white font-medium block mb-2">Slideshow Speed</label>
            <select
              value={localSettings.slideshow_speed}
              onChange={(e) => updateLocalSetting('slideshow_speed', e.target.value as 'slow' | 'normal' | 'fast')}
              className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg border border-gray-600 focus:outline-none focus:border-white/50"
            >
              <option value="slow">Slow (5 seconds)</option>
              <option value="normal">Normal (3 seconds)</option>
              <option value="fast">Fast (2 seconds)</option>
            </select>
          </div>

          {/* Theme */}
          <div>
            <label className="text-white font-medium block mb-2">Theme</label>
            <select
              value={localSettings.theme}
              onChange={async (e) => {
                const newTheme = e.target.value as AppSettings['theme'];
                
                // Apply theme immediately (synchronous, no delay)
                applyTheme(newTheme);
                updateLocalSetting('theme', newTheme);
                
                // Save to persist in background
                try {
                  setSaving(true);
                  const updatedSettings = { ...localSettings, theme: newTheme };
                  await saveSettings(updatedSettings);
                  setSettings(updatedSettings);
                  onToast('Theme changed successfully!', 'success');
                } catch (error) {
                  console.error('Failed to save theme:', error);
                  onToast('Theme applied but failed to save', 'error');
                } finally {
                  setSaving(false);
                }
              }}
              className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg border border-gray-600 focus:outline-none focus:border-white/50"
            >
              <option value="dark">Dark (Default)</option>
              <option value="light">Light</option>
              <option value="cool-azure">Cool Azure</option>
              <option value="festive-cheer">Festive Cheer</option>
              <option value="spooky-season">Spooky Season</option>
              <option value="cherry-blossom">Cherry Blossom</option>
            </select>
            <p className="text-xs text-gray-400 mt-1">
              Theme changes apply immediately
            </p>
          </div>

          <button
            onClick={handleSaveSettings}
            disabled={saving}
            className="w-full bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-4 py-2 rounded-lg transition-colors font-medium"
          >
            {saving ? 'Saving...' : 'Save Display Settings'}
          </button>
        </div>
      </section>
    </div>
  );
};
