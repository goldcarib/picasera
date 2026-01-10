import React, { useState, useEffect } from 'react';
import { HardDrive, RefreshCw, Trash2, Database as DatabaseIcon, Zap } from 'lucide-react';
import { useAppStore } from '../../stores/appStore';
import { useTauri } from '../../hooks';
import { AppSettings } from '../../types';
import { ToastType } from '../Toast';
import { ask, message } from '@tauri-apps/plugin-dialog';
import { ImageLoadingPerformanceSection } from './ImageLoadingPerformanceSection';

interface PerformanceTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const PerformanceTab: React.FC<PerformanceTabProps> = ({ onToast }) => {
  const { settings, setSettings, setPhotos } = useAppStore();
  const tauri = useTauri();
  const [localSettings, setLocalSettings] = useState<AppSettings>(settings);
  const [cacheSize, setCacheSize] = useState<string>('Calculating...');
  const [cacheEntries, setCacheEntries] = useState<number>(0);
  const [clearing, setClearing] = useState(false);
  const [repairing, setRepairing] = useState(false);
  const [clearingIndex, setClearingIndex] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    loadCacheStats();
    setLocalSettings(settings);
  }, [settings]);

  const loadCacheStats = async () => {
    try {
      const stats = await tauri.getCacheStats();
      setCacheSize(`${stats.total_size_mb.toFixed(2)} MB`);
      setCacheEntries(stats.thumbnail_count);
    } catch (error) {
      console.error('Failed to load cache stats:', error);
      setCacheSize('Unknown');
    }
  };

  const handleClearCache = async () => {
    if (clearing) return;
    
    const confirmed = await ask('Are you sure you want to clear the thumbnail cache? Thumbnails will be regenerated as needed.', {
      title: 'Clear Thumbnail Cache',
      kind: 'warning',
    });
    
    if (!confirmed) {
      return;
    }

    try {
      setClearing(true);
      await tauri.clearCache();
      await loadCacheStats();
      onToast('Thumbnail cache cleared successfully!', 'success');
    } catch (error) {
      console.error('Failed to clear cache:', error);
      onToast(`Failed to clear cache: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setClearing(false);
    }
  };

  const handleRepairCache = async () => {
    if (repairing) return;

    try {
      setRepairing(true);
      const removedCount = await tauri.repairCache();
      await loadCacheStats();
      
      if (removedCount > 0) {
        onToast(`Cache repaired successfully! Removed ${removedCount} orphaned ${removedCount === 1 ? 'entry' : 'entries'}.`, 'success');
      } else {
        onToast('Cache is healthy - no repairs needed.', 'success');
      }
    } catch (error) {
      console.error('Failed to repair cache:', error);
      onToast(`Failed to repair cache: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setRepairing(false);
    }
  };

  const handleClearIndex = async () => {
    if (clearingIndex) return;
    
    try {
      console.log('Opening first confirmation dialog...');
      
      // First confirmation - using Tauri's native dialog
      const firstConfirm = await ask(
        'This will permanently delete ALL data from the database including:\n\n' +
        '• All indexed photos\n' +
        '• All albums\n' +
        '• All face detections and tags\n' +
        '• All object detections\n' +
        '• All activity tags\n\n' +
        'This cannot be undone. Are you absolutely sure?',
        {
          title: 'Picasera - Clear Database',
          kind: 'warning',
          okLabel: 'Yes, Continue',
          cancelLabel: 'Cancel',
        }
      );
      
      console.log('First confirmation result:', firstConfirm);
      
      if (!firstConfirm) {
        return;
      }

      console.log('Opening second confirmation dialog...');
      
      // Second confirmation - using Tauri's native dialog
      const secondConfirm = await ask(
        'This is your final warning. All your indexed data will be permanently deleted.\n\n' +
        'Are you sure you want to proceed?',
        {
          title: 'Picasera - Final Confirmation',
          kind: 'warning',
          okLabel: 'Delete All Data',
          cancelLabel: 'Cancel',
        }
      );
      
      console.log('Second confirmation result:', secondConfirm);
      
      if (!secondConfirm) {
        onToast('Database clearing cancelled', 'info');
        return;
      }

      setClearingIndex(true);
      await tauri.clearIndex();
      
      // Clear the photos from the store
      setPhotos([]);
      
      await message('Database cleared successfully! You can now scan a new directory.', {
        title: 'Picasera - Success',
        kind: 'info',
      });
      
      onToast('✓ Database cleared successfully!', 'success');
    } catch (error) {
      console.error('Failed to clear index:', error);
      onToast(`Failed to clear index: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setClearingIndex(false);
    }
  };

  const updateLocalSetting = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setLocalSettings(prev => ({ ...prev, [key]: value }));
  };

  const handleSaveSettings = async () => {
    if (saving) return;

    try {
      setSaving(true);
      await tauri.saveSettings(localSettings);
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
      {/* Cache Management */}
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <HardDrive className="w-5 h-5" />
          Cache Management
        </h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-4">
          <div className="flex items-center justify-between">
            <div>
              <p className="text-white font-medium">Thumbnail Cache Size</p>
              <p className="text-sm text-gray-400">{cacheEntries} thumbnails cached</p>
            </div>
            <span className="text-gray-300">{cacheSize}</span>
          </div>
          <div className="space-y-2">
            <button
              onClick={handleRepairCache}
              disabled={repairing}
              className="w-full flex items-center justify-center gap-2 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-4 py-2 rounded-lg transition-colors font-medium"
            >
              <RefreshCw className={`w-4 h-4 ${repairing ? 'animate-spin' : ''}`} />
              {repairing ? 'Repairing...' : 'Repair Cache'}
            </button>
            <button
              onClick={handleClearCache}
              disabled={clearing}
              className="w-full flex items-center justify-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-gray-700 disabled:cursor-not-allowed text-white px-4 py-2 rounded-lg transition-colors"
            >
              <Trash2 className="w-4 h-4" />
              {clearing ? 'Clearing...' : 'Clear Thumbnail Cache'}
            </button>
          </div>
        </div>
      </section>

      {/* Database Management */}
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <DatabaseIcon className="w-5 h-5" />
          Database Management
        </h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-4">
          <div>
            <p className="text-white font-medium mb-2">Clear All Data</p>
            <p className="text-sm text-gray-400 mb-4">
              Permanently delete all indexed photos, albums, face detections, and object detections from the database. 
              This does not delete your actual photo files, only the index data.
            </p>
            <button
              onClick={handleClearIndex}
              disabled={clearingIndex}
              className="w-full flex items-center justify-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-gray-700 disabled:cursor-not-allowed text-white px-4 py-2 rounded-lg transition-colors font-medium"
            >
              <Trash2 className="w-4 h-4" />
              {clearingIndex ? 'Clearing Database...' : 'Clear Database'}
            </button>
            <p className="text-xs text-yellow-500 mt-2">
              ⚠️ Warning: This action cannot be undone. You will need to re-scan your photo directory after clearing.
            </p>
          </div>
        </div>
      </section>

      {/* Image Loading Performance */}
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Zap className="w-5 h-5" />
          Image Loading Performance
        </h3>
        <div className="bg-gray-800 rounded-lg p-4">
          <ImageLoadingPerformanceSection onToast={onToast} />
        </div>
      </section>

      {/* Performance Settings */}
      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Performance Settings</h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-4">
          {/* Auto Generate Thumbnails */}
          <div className="flex items-center justify-between">
            <div>
              <p className="text-white font-medium">Auto-generate Thumbnails</p>
              <p className="text-sm text-gray-400">Generate thumbnails automatically when scanning</p>
            </div>
            <label className="relative inline-flex items-center cursor-pointer">
              <input
                type="checkbox"
                checked={localSettings.auto_generate_thumbnails}
                onChange={(e) => updateLocalSetting('auto_generate_thumbnails', e.target.checked)}
                className="sr-only peer"
              />
              <div className="w-11 h-6 bg-gray-600 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-blue-600"></div>
            </label>
          </div>

          {/* Cache Max Size */}
          <div>
            <label className="text-white font-medium block mb-2">
              Max Cache Size: {localSettings.cache_max_size_mb} MB
            </label>
            <input
              type="range"
              min="100"
              max="5000"
              step="100"
              value={localSettings.cache_max_size_mb}
              onChange={(e) => updateLocalSetting('cache_max_size_mb', parseInt(e.target.value))}
              className="w-full"
            />
            <div className="flex justify-between text-xs text-gray-400 mt-1">
              <span>100 MB</span>
              <span>5000 MB</span>
            </div>
          </div>

          <button
            onClick={handleSaveSettings}
            disabled={saving}
            className="w-full bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-4 py-2 rounded-lg transition-colors font-medium"
          >
            {saving ? 'Saving...' : 'Save Performance Settings'}
          </button>
        </div>
      </section>
    </div>
  );
};
