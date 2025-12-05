/**
 * Example: Thumbnail Service Stop and Resume Integration
 * 
 * This example demonstrates how to integrate the stop and resume functionality
 * into your React components.
 */

import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useTauri } from '../hooks/useTauri';
import { usePhotoStore } from '../stores/appStore';

export const ThumbnailServiceManager: React.FC = () => {
  const { 
    startThumbnailService, 
    stopThumbnailService, 
    isThumbnailServiceRunning,
    detectMissingThumbnails 
  } = useTauri();
  
  const photos = usePhotoStore((state) => state.photos);
  const [isRunning, setIsRunning] = useState(false);
  const [progress, setProgress] = useState({ completed: 0, total: 0 });
  const [missingCount, setMissingCount] = useState(0);

  // Check service status on mount
  useEffect(() => {
    const checkStatus = async () => {
      const running = await isThumbnailServiceRunning();
      setIsRunning(running);
    };
    checkStatus();
  }, []);

  // Resume thumbnail generation on app startup
  useEffect(() => {
    const resumeGeneration = async () => {
      if (photos.length === 0) return;

      // Detect photos missing thumbnails
      const photoPaths = photos.map(p => p.path);
      const missing = await detectMissingThumbnails(photoPaths);
      
      setMissingCount(missing.length);

      if (missing.length > 0) {
        console.log(`Resuming thumbnail generation for ${missing.length} photos`);
        
        // Start service with missing photos
        await startThumbnailService(missing);
        setIsRunning(true);
      }
    };

    resumeGeneration();
  }, [photos.length]);

  // Listen for progress events
  useEffect(() => {
    const setupListeners = async () => {
      // Progress updates
      const unlistenProgress = await listen('thumbnail-service-progress', (event: any) => {
        const { completed, total } = event.payload;
        setProgress({ completed, total });
      });

      // Completion event
      const unlistenComplete = await listen('thumbnail-service-complete', (event: any) => {
        const { completed, failed, total } = event.payload;
        console.log(`Thumbnail generation complete: ${completed} succeeded, ${failed} failed out of ${total}`);
        setIsRunning(false);
        setProgress({ completed: 0, total: 0 });
      });

      return () => {
        unlistenProgress();
        unlistenComplete();
      };
    };

    const cleanup = setupListeners();
    return () => {
      cleanup.then(fn => fn());
    };
  }, []);

  // Handle stop button click
  const handleStop = async () => {
    try {
      await stopThumbnailService();
      setIsRunning(false);
      console.log('Thumbnail service stopped');
    } catch (error) {
      console.error('Failed to stop service:', error);
    }
  };

  // Handle resume button click
  const handleResume = async () => {
    try {
      const photoPaths = photos.map(p => p.path);
      const missing = await detectMissingThumbnails(photoPaths);
      
      if (missing.length > 0) {
        await startThumbnailService(missing);
        setIsRunning(true);
        console.log(`Resumed thumbnail generation for ${missing.length} photos`);
      } else {
        console.log('All thumbnails are already generated');
      }
    } catch (error) {
      console.error('Failed to resume service:', error);
    }
  };

  // Don't render if no photos or no missing thumbnails
  if (photos.length === 0 || (missingCount === 0 && !isRunning)) {
    return null;
  }

  return (
    <div className="fixed bottom-4 right-4 bg-white dark:bg-gray-800 rounded-lg shadow-lg p-4 max-w-sm">
      <div className="flex items-center justify-between mb-2">
        <h3 className="text-sm font-semibold text-gray-900 dark:text-white">
          Thumbnail Generation
        </h3>
        <div className={`w-2 h-2 rounded-full ${isRunning ? 'bg-green-500' : 'bg-gray-400'}`} />
      </div>

      {isRunning && progress.total > 0 && (
        <div className="mb-3">
          <div className="flex justify-between text-xs text-gray-600 dark:text-gray-400 mb-1">
            <span>{progress.completed} / {progress.total}</span>
            <span>{Math.round((progress.completed / progress.total) * 100)}%</span>
          </div>
          <div className="w-full bg-gray-200 dark:bg-gray-700 rounded-full h-2">
            <div
              className="bg-blue-600 h-2 rounded-full transition-all duration-300"
              style={{ width: `${(progress.completed / progress.total) * 100}%` }}
            />
          </div>
        </div>
      )}

      {!isRunning && missingCount > 0 && (
        <p className="text-xs text-gray-600 dark:text-gray-400 mb-3">
          {missingCount} photos need thumbnails
        </p>
      )}

      <div className="flex gap-2">
        {isRunning ? (
          <button
            onClick={handleStop}
            className="flex-1 px-3 py-1.5 text-xs font-medium text-white bg-red-600 hover:bg-red-700 rounded transition-colors"
          >
            Stop
          </button>
        ) : (
          <button
            onClick={handleResume}
            className="flex-1 px-3 py-1.5 text-xs font-medium text-white bg-blue-600 hover:bg-blue-700 rounded transition-colors"
          >
            Resume
          </button>
        )}
      </div>
    </div>
  );
};

/**
 * Alternative: Simpler hook-based approach
 * 
 * Use this in your main App component or GalleryView
 */
export const useThumbnailServiceResume = () => {
  const { 
    startThumbnailService, 
    detectMissingThumbnails 
  } = useTauri();
  
  const photos = usePhotoStore((state) => state.photos);

  useEffect(() => {
    const resumeIfNeeded = async () => {
      if (photos.length === 0) return;

      const photoPaths = photos.map(p => p.path);
      const missing = await detectMissingThumbnails(photoPaths);

      if (missing.length > 0) {
        console.log(`Auto-resuming thumbnail generation for ${missing.length} photos`);
        await startThumbnailService(missing);
      }
    };

    resumeIfNeeded();
  }, [photos.length]);
};

/**
 * Usage in App.tsx:
 * 
 * import { useThumbnailServiceResume } from './components/ThumbnailServiceManager';
 * 
 * function App() {
 *   // Auto-resume thumbnail generation on app start
 *   useThumbnailServiceResume();
 *   
 *   return (
 *     <div>
 *       {/* Your app content *\/}
 *     </div>
 *   );
 * }
 */

/**
 * Advanced: Manual control with status display
 */
export const ThumbnailServiceControls: React.FC = () => {
  const { 
    stopThumbnailService, 
    isThumbnailServiceRunning 
  } = useTauri();
  
  const [isRunning, setIsRunning] = useState(false);

  // Poll service status every 2 seconds
  useEffect(() => {
    const checkStatus = async () => {
      const running = await isThumbnailServiceRunning();
      setIsRunning(running);
    };

    checkStatus();
    const interval = setInterval(checkStatus, 2000);

    return () => clearInterval(interval);
  }, []);

  const handleStop = async () => {
    await stopThumbnailService();
    setIsRunning(false);
  };

  if (!isRunning) return null;

  return (
    <div className="flex items-center gap-2 px-3 py-2 bg-blue-50 dark:bg-blue-900/20 rounded">
      <div className="flex items-center gap-2 flex-1">
        <div className="w-2 h-2 bg-blue-600 rounded-full animate-pulse" />
        <span className="text-sm text-blue-900 dark:text-blue-100">
          Generating thumbnails in background...
        </span>
      </div>
      <button
        onClick={handleStop}
        className="text-xs text-blue-600 hover:text-blue-700 dark:text-blue-400 dark:hover:text-blue-300 font-medium"
      >
        Stop
      </button>
    </div>
  );
};
