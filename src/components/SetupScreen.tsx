import React, { useState, useRef } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';
import { Folder, Loader2 } from 'lucide-react';
import { useTauri } from '../hooks';
import { useAppStore } from '../stores';
import { ThumbnailProgress, ScanProgress, PhotoDiscovered, Photo } from '../types';
import { ThumbnailProgressBar } from './ThumbnailProgressBar';

interface First30Progress {
  completed: number;
  total: number;
  current_path: string;
}

export const SetupScreen: React.FC = () => {
  const [scanning, setScanning] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const [scanProgress, setScanProgress] = useState<ScanProgress | null>(null);
  const [first30Progress, setFirst30Progress] = useState<First30Progress | null>(null);
  const [thumbnailProgress, setThumbnailProgress] = useState<ThumbnailProgress | null>(null);
  const { scanDirectoryWithAlbums, saveIndex } = useTauri();
  const { setPhotos, setAlbums, setLoading, setError } = useAppStore();
  const accumulatedPhotos = useRef<Photo[]>([]);

  const handleSelectFolder = async () => {
    console.log('Button clicked!');
    
    try {
      console.log('Opening folder selection dialog...');
      
      // Open folder selection dialog
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Select Photo Directory',
      });

      console.log('Selected folder:', selected);

      if (!selected || typeof selected !== 'string') {
        console.log('No folder selected or invalid selection');
        return;
      }

      console.log('Starting scan of:', selected);
      setScanning(true);
      setLoading(true);
      setError(null);
      setScanProgress(null);
      setFirst30Progress(null);
      accumulatedPhotos.current = [];

      // Listen for individual photo discoveries (progressive loading)
      const unlistenPhoto = await listen<PhotoDiscovered>('photo-discovered', (event) => {
        console.log('Photo discovered:', event.payload.index + 1, 'of', event.payload.total);
        accumulatedPhotos.current.push(event.payload.photo);
        
        // Update UI immediately for small batches, or every 5 photos for large batches
        const shouldUpdate = event.payload.total < 20 || 
                            accumulatedPhotos.current.length % 5 === 0 || 
                            event.payload.index === event.payload.total - 1;
        
        if (shouldUpdate) {
          setPhotos([...accumulatedPhotos.current]);
        }
        
        // After first batch of photos (30), stop showing loading screen
        if (accumulatedPhotos.current.length === 30) {
          console.log('✓ First 30 photos loaded, transitioning to gallery...');
          setScanning(false);
          setLoading(false);
        }
      });

      // Listen for scan progress events
      const unlistenProgress = await listen<ScanProgress>('scan-progress', (event) => {
        setScanProgress(event.payload);
      });

      // Scan the directory AND create folder-based albums
      const result = await scanDirectoryWithAlbums(selected);
      console.log(`Found ${result.photos.length} photos and created ${result.albums.length} albums`);
      
      // Clean up listeners
      unlistenPhoto();
      unlistenProgress();
      
      // Update store with final complete list
      setPhotos(result.photos);
      setAlbums(result.albums);
      
      // Stop loading (if not already stopped after first 30)
      setScanning(false);
      setLoading(false);
      
      // Save index to disk in background (don't block UI)
      // Note: Albums are already saved by the backend command
      console.log(`Saving ${result.photos.length} photos to database...`);
      saveIndex(result.photos).then(() => {
        console.log('✓ Photos saved to database successfully');
        console.log(`✓ ${result.albums.length} folder-based albums created`);
      }).catch((error) => {
        console.error('✗ Failed to save index to database:', error);
        setError(`Failed to save photos to database: ${error}`);
      });

      // Note: Thumbnail generation will be handled by the thumbnail service
      // in GalleryView once photos are loaded
    } catch (error) {
      console.error('Failed to scan directory:', error);
      const errorMsg = error instanceof Error ? error.message : 'Failed to scan directory';
      setError(errorMsg);
      setLocalError(errorMsg);
      setScanning(false);
      setLoading(false);
    }
  };

  return (
    <div className="flex flex-col items-center justify-center min-h-screen bg-gray-900 text-white p-8">
      <div className="max-w-md w-full space-y-8 text-center">
        <div>
          <h1 className="text-4xl font-bold mb-2">Welcome to Picasera</h1>
          <p className="text-gray-400 text-lg">
            A fast, local-first photo library for organizing your memories
          </p>
        </div>

        <div className="bg-gray-800 rounded-lg p-8 space-y-6">
          <div className="flex justify-center">
            <Folder className="w-24 h-24 text-blue-500" />
          </div>

          <div className="space-y-2">
            <h2 className="text-xl font-semibold">Get Started</h2>
            <p className="text-gray-400">
              Select a folder containing your photos to begin indexing
            </p>
          </div>

          <button
            onClick={handleSelectFolder}
            disabled={scanning}
            className="w-full bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black font-semibold py-3 px-6 rounded-lg transition-colors flex items-center justify-center gap-2"
          >
            {scanning ? (
              <>
                <Loader2 className="w-5 h-5 animate-spin" />
                Scanning...
              </>
            ) : (
              <>
                <Folder className="w-5 h-5" />
                Select Photo Folder
              </>
            )}
          </button>

          {scanning && first30Progress && (
            <div className="text-sm text-gray-400 space-y-2">
              <p className="font-medium text-white">Generating first 30 thumbnails...</p>
              <p>{first30Progress.completed} of {first30Progress.total} complete</p>
              <div className="w-full bg-gray-700 rounded-full h-2">
                <div
                  className="bg-white/80 h-full rounded-full transition-all duration-300"
                  style={{ 
                    width: `${(first30Progress.completed / first30Progress.total) * 100}%` 
                  }}
                />
              </div>
              {first30Progress.current_path && (
                <p className="text-xs truncate" title={first30Progress.current_path}>
                  {first30Progress.current_path.split(/[\\/]/).pop()}
                </p>
              )}
            </div>
          )}

          {scanning && scanProgress && !first30Progress && (
            <div className="text-sm text-gray-400 space-y-1">
              <p>Discovered: {scanProgress.discovered} photos</p>
              <p>Processed: {scanProgress.processed} photos</p>
              <div className="w-full bg-gray-700 rounded-full h-2 mt-2">
                <div
                  className="bg-white/80 h-full rounded-full transition-all duration-300"
                  style={{ 
                    width: `${scanProgress.discovered > 0 ? (scanProgress.processed / scanProgress.discovered) * 100 : 0}%` 
                  }}
                />
              </div>
            </div>
          )}
          
          {scanning && !scanProgress && !first30Progress && (
            <div className="text-sm text-gray-400">
              <p>Scanning directory...</p>
            </div>
          )}

          {localError && (
            <div className="text-sm text-red-400 bg-red-900/20 p-3 rounded">
              <p>{localError}</p>
            </div>
          )}
        </div>

        <div className="text-sm text-gray-500">
          <p>Your photos stay on your computer. No cloud, no tracking.</p>
        </div>
      </div>

      {/* Thumbnail generation progress */}
      <ThumbnailProgressBar 
        progress={thumbnailProgress}
        onClose={() => setThumbnailProgress(null)}
      />
    </div>
  );
};
