import React, { useState, useEffect } from 'react';
import { Palette, Pause, Play, Square } from 'lucide-react';
import { listen } from '@tauri-apps/api/event';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
import { ToastType } from '../Toast';

interface ColorIndexingSectionProps {
  onToast: (message: string, type: ToastType) => void;
}

interface ColorExtractionProgress {
  completed: number;
  total: number;
  current_path: string;
}

export const ColorIndexingSection: React.FC<ColorIndexingSectionProps> = ({ onToast }) => {
  const { 
    startColorExtraction,
    pauseColorExtraction,
    resumeColorExtraction,
    stopColorExtraction,
    getColorExtractionStatus,
    getPhotosWithoutColorsCount,
    clearAllColorsAndReextract,
    loadIndex
  } = useTauri();
  const { photos, setPhotos } = useAppStore();
  const [extracting, setExtracting] = useState(false);
  const [isPaused, setIsPaused] = useState(false);
  const [photosWithoutColors, setPhotosWithoutColors] = useState(0);
  const [progress, setProgress] = useState<ColorExtractionProgress | null>(null);

  const photosWithColors = photos.filter(p => p.dominant_colors && p.dominant_colors.length > 0).length;

  // Load initial status
  useEffect(() => {
    const loadStatus = async () => {
      try {
        // Load status first (fast)
        const status = await getColorExtractionStatus();
        setExtracting(status.is_running);
        setIsPaused(status.is_paused);
        
        // Load count in background (can be slow)
        getPhotosWithoutColorsCount().then(count => {
          setPhotosWithoutColors(count);
        }).catch(error => {
          console.error('Failed to load photos without colors count:', error);
          setPhotosWithoutColors(0);
        });
      } catch (error) {
        console.error('Failed to load color extraction status:', error);
      }
    };
    loadStatus();
  }, [getColorExtractionStatus, getPhotosWithoutColorsCount]);
  
  // Listen for color extraction events
  useEffect(() => {
    const unlistenProgress = listen('color-extraction-progress', (event: { payload: ColorExtractionProgress }) => {
      setProgress(event.payload);
    });
    
    const unlistenComplete = listen('color-extraction-complete', async () => {
      setExtracting(false);
      setIsPaused(false);
      setProgress(null);
      
      // Refresh photo data
      try {
        const updatedPhotos = await loadIndex();
        setPhotos(updatedPhotos);
        
        const count = await getPhotosWithoutColorsCount();
        setPhotosWithoutColors(count);
        
        onToast('Color extraction completed successfully!', 'success');
      } catch (error) {
        console.error('Failed to refresh photos:', error);
      }
    });
    
    const unlistenError = listen('color-extraction-error', (event: { payload: { message: string } }) => {
      onToast(`Color extraction error: ${event.payload.message}`, 'error');
    });
    
    return () => {
      unlistenProgress.then((fn: () => void) => fn());
      unlistenComplete.then((fn: () => void) => fn());
      unlistenError.then((fn: () => void) => fn());
    };
  }, [loadIndex, setPhotos, getPhotosWithoutColorsCount, onToast]);

  const handleStartExtraction = async () => {
    if (extracting) return;
    
    if (photosWithoutColors === 0) {
      onToast('All photos already have color data!', 'info');
      return;
    }

    if (!confirm(`Extract color data from ${photosWithoutColors} photos?\n\nThis will run in the background and may take several minutes.`)) {
      return;
    }

    try {
      setExtracting(true);
      await startColorExtraction();
      onToast('Color extraction started in background', 'success');
    } catch (error) {
      console.error('Failed to start color extraction:', error);
      onToast(`Failed to start extraction: ${error}`, 'error');
      setExtracting(false);
    }
  };
  
  const handlePauseExtraction = async () => {
    try {
      await pauseColorExtraction();
      setIsPaused(true);
      onToast('Color extraction paused', 'info');
    } catch (error) {
      console.error('Failed to pause extraction:', error);
      onToast(`Failed to pause: ${error}`, 'error');
    }
  };
  
  const handleResumeExtraction = async () => {
    try {
      await resumeColorExtraction();
      setIsPaused(false);
      onToast('Color extraction resumed', 'info');
    } catch (error) {
      console.error('Failed to resume extraction:', error);
      onToast(`Failed to resume: ${error}`, 'error');
    }
  };
  
  const handleStopExtraction = async () => {
    if (!confirm('Stop color extraction? Progress will be saved.')) {
      return;
    }
    
    try {
      await stopColorExtraction();
      setExtracting(false);
      setIsPaused(false);
      setProgress(null);
      onToast('Color extraction stopped', 'info');
    } catch (error) {
      console.error('Failed to stop extraction:', error);
      onToast(`Failed to stop: ${error}`, 'error');
    }
  };
  
  const handleReextractAll = async () => {
    if (extracting) {
      onToast('Please stop current extraction first', 'error');
      return;
    }
    
    if (!confirm(`Re-extract colors for ALL ${photos.length} photos?\n\nThis will clear existing color data and start fresh. This may take several minutes.`)) {
      return;
    }
    
    try {
      setExtracting(true);
      const cleared = await clearAllColorsAndReextract();
      onToast(`Cleared ${cleared} color entries. Re-extraction started in background.`, 'success');
    } catch (error) {
      console.error('Failed to re-extract colors:', error);
      onToast(`Failed to re-extract: ${error}`, 'error');
      setExtracting(false);
    }
  };

  return (
    <section>
      <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
        <Palette className="w-5 h-5" />
        Color Filtering
      </h3>
      <div className="bg-gray-800 rounded-lg p-4 space-y-4">
        <div>
          <p className="text-white font-medium mb-2">Color Data Status</p>
          <div className="text-sm text-gray-400 space-y-1">
            <p>✓ {photosWithColors} photos with color data</p>
            {photosWithoutColors > 0 && (
              <p className="text-yellow-400">⚠ {photosWithoutColors} photos missing color data</p>
            )}
            {extracting && progress && (
              <p className="text-blue-400">
                🔄 Extracting: {progress.completed}/{progress.total} ({Math.round((progress.completed / progress.total) * 100)}%)
              </p>
            )}
            {extracting && isPaused && (
              <p className="text-yellow-400">⏸ Extraction paused</p>
            )}
          </div>
        </div>

        <div>
          <p className="text-sm text-gray-400 mb-4">
            Extract dominant colors from photos to enable color-based filtering. Runs in background without blocking the UI.
          </p>
          
          {!extracting ? (
            <button
              onClick={handleStartExtraction}
              disabled={photosWithoutColors === 0}
              className={`w-full flex items-center justify-center gap-2 px-4 py-2 rounded-lg transition-colors font-medium ${
                photosWithoutColors === 0
                  ? 'bg-gray-700 text-gray-500 cursor-not-allowed'
                  : 'bg-white/90 hover:bg-white text-black'
              }`}
            >
              <Palette className="w-4 h-4" />
              {photosWithoutColors === 0 ? 'All Photos Processed' : `Extract Colors (${photosWithoutColors} photos)`}
            </button>
          ) : (
            <div className="space-y-3">
              {progress && (
                <div className="space-y-2">
                  <div className="flex justify-between text-sm text-gray-400">
                    <span>Processing: {progress.completed} / {progress.total}</span>
                    <span>{Math.round((progress.completed / progress.total) * 100)}%</span>
                  </div>
                  <div className="w-full bg-gray-700 rounded-full h-2 overflow-hidden">
                    <div
                      className="h-full bg-purple-500 transition-all duration-300"
                      style={{ width: `${(progress.completed / progress.total) * 100}%` }}
                    />
                  </div>
                  <p className="text-xs text-gray-500 truncate">
                    Current: {progress.current_path.split('/').pop() || progress.current_path}
                  </p>
                </div>
              )}
              
              <div className="flex gap-2">
                {!isPaused ? (
                  <button
                    onClick={handlePauseExtraction}
                    className="flex-1 flex items-center justify-center gap-2 px-4 py-2 bg-yellow-600 hover:bg-yellow-700 text-white rounded-lg transition-colors font-medium"
                  >
                    <Pause className="w-4 h-4" />
                    Pause
                  </button>
                ) : (
                  <button
                    onClick={handleResumeExtraction}
                    className="flex-1 flex items-center justify-center gap-2 px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded-lg transition-colors font-medium"
                  >
                    <Play className="w-4 h-4" />
                    Resume
                  </button>
                )}
                <button
                  onClick={handleStopExtraction}
                  className="flex-1 flex items-center justify-center gap-2 px-4 py-2 bg-red-600 hover:bg-red-700 text-white rounded-lg transition-colors font-medium"
                >
                  <Square className="w-4 h-4" />
                  Stop
                </button>
              </div>
              
              <p className="text-xs text-gray-500 italic text-center">
                Running in background - you can close this window and continue using the app
              </p>
            </div>
          )}
        </div>
        
        {/* Re-extract all colors button */}
        {photosWithColors > 0 && !extracting && (
          <div className="pt-3 border-t border-gray-700">
            <button
              onClick={handleReextractAll}
              className="w-full flex items-center justify-center gap-2 px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg transition-colors font-medium text-sm"
            >
              <Palette className="w-4 h-4" />
              Re-extract All Colors
            </button>
            <p className="text-xs text-gray-500 mt-2 text-center">
              Clear existing color data and re-extract for all photos
            </p>
          </div>
        )}
      </div>
    </section>
  );
};
