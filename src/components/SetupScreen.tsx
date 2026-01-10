import React, { useState, useRef, useEffect } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';
import { Loader2 } from 'lucide-react';
import { useTauri } from '../hooks';
import { useAppStore } from '../stores';
import { ThumbnailProgress, ScanProgress, ScanError, ScanComplete, Photo, SystemFolders } from '../types';
import { ThumbnailProgressBar } from './ThumbnailProgressBar';
import { ImportOptionsSelector, ImportMode } from './setup/ImportOptionsSelector';
import { FolderToggles } from './setup/FolderToggles';
import { ImportPreview } from './setup/ImportPreview';

interface First30Progress {
  completed: number;
  total: number;
  current_path: string;
}

export const SetupScreen: React.FC = () => {
  // Import mode state
  const [importMode, setImportMode] = useState<ImportMode>(null);
  const [systemFolders, setSystemFolders] = useState<SystemFolders | null>(null);
  const [systemFoldersLoading, setSystemFoldersLoading] = useState(true);
  const [selectedFolders, setSelectedFolders] = useState({
    documents: false,
    pictures: false,
    desktop: false,
    downloads: false,
  });
  const [customFolderPath, setCustomFolderPath] = useState<string | null>(null);
  const [hasExistingPhotos, setHasExistingPhotos] = useState(false);
  const [lastScanPath, setLastScanPath] = useState<string | null>(null);
  
  // Scanning state
  const [scanning, setScanning] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const [scanProgress, setScanProgress] = useState<ScanProgress | null>(null);
  const [scanErrors, setScanErrors] = useState<ScanError[]>([]);
  const [first30Progress, setFirst30Progress] = useState<First30Progress | null>(null);
  const [thumbnailProgress, setThumbnailProgress] = useState<ThumbnailProgress | null>(null);
  const [scanComplete, setScanComplete] = useState<ScanComplete | null>(null);
  
  const { getSystemFolders, scanMultipleDirectories, scanAllDrives, saveIndex, startScan, startIncrementalScan, cancelScan } = useTauri();
  const { setPhotos, setLoading, setError } = useAppStore();
  const accumulatedPhotos = useRef<Photo[]>([]);
  const batchUpdateTimeoutRef = useRef<number | null>(null);

  // Load system folders on mount
  useEffect(() => {
    const loadSystemFolders = async () => {
      try {
        setSystemFoldersLoading(true);
        const folders = await getSystemFolders();
        setSystemFolders(folders);
      } catch (error) {
        console.error('Failed to load system folders:', error);
        // Non-critical error - user can still use custom folder option
      } finally {
        setSystemFoldersLoading(false);
      }
    };
    
    const checkExistingPhotos = async () => {
      try {
        const { invoke } = await import('@tauri-apps/api/core');
        const photos = await invoke<Photo[]>('load_index_command');
        setHasExistingPhotos(photos.length > 0);
        
        // Try to get the last scan path from settings
        const settings = await invoke<any>('load_settings_command');
        if (settings?.lastScanPath) {
          setLastScanPath(settings.lastScanPath);
        }
      } catch (error) {
        console.error('Failed to check existing photos:', error);
      }
    };
    
    loadSystemFolders();
    checkExistingPhotos();
    
    // Cleanup function to clear any pending batch updates
    return () => {
      if (batchUpdateTimeoutRef.current) {
        clearTimeout(batchUpdateTimeoutRef.current);
        batchUpdateTimeoutRef.current = null;
      }
    };
  }, []); // Empty dependency array - only run on mount

  // Handle import mode change
  const handleModeChange = async (mode: 'common' | 'whole' | 'custom') => {
    setImportMode(mode);
    setLocalError(null);
    
    // If custom mode, immediately open folder dialog
    if (mode === 'custom') {
      try {
        const selected = await open({
          directory: true,
          multiple: false,
          title: 'Select Photo Directory',
        });

        if (!selected || typeof selected !== 'string') {
          // User cancelled - deselect the option
          setImportMode(null);
          setCustomFolderPath(null);
          return;
        }

        setCustomFolderPath(selected);
      } catch (error) {
        console.error('Failed to open folder dialog:', error);
        setImportMode(null);
        setCustomFolderPath(null);
      }
    }
  };

  // Handle folder toggle
  const handleFolderToggle = (folder: keyof typeof selectedFolders) => {
    setSelectedFolders(prev => ({
      ...prev,
      [folder]: !prev[folder],
    }));
  };

  // Check if import button should be enabled
  const isImportEnabled = (): boolean => {
    if (scanning) return false;
    
    switch (importMode) {
      case 'common':
        return Object.values(selectedFolders).some(selected => selected);
      case 'whole':
        return true;
      case 'custom':
        return customFolderPath !== null;
      default:
        return false;
    }
  };

  // Get helper text for disabled import button
  const getHelperText = (): string | null => {
    if (scanning) return null;
    if (!importMode) return 'Select an import option to continue';
    
    switch (importMode) {
      case 'common':
        return Object.values(selectedFolders).some(selected => selected)
          ? null
          : 'Select at least one folder to scan';
      case 'whole':
        return null;
      case 'custom':
        return customFolderPath ? null : 'Select a folder to scan';
      default:
        return null;
    }
  };

  // Handle cancel button click
  const handleCancel = async () => {
    try {
      console.log('🛑 [STREAMING] Cancelling scan...');
      await cancelScan();
      setScanning(false);
      setLoading(false);
      setScanProgress(null);
      setFirst30Progress(null);
      console.log('✅ [STREAMING] Scan cancelled successfully');
    } catch (error) {
      console.error('❌ Failed to cancel scan:', error);
      setError('Failed to cancel scan');
    }
  };

  // Handle rescan button click (incremental scan)
  const handleRescan = async () => {
    if (!lastScanPath) return;
    
    try {
      setScanning(true);
      setLoading(true);
      setError(null);
      setLocalError(null);
      setScanProgress(null);
      setScanComplete(null);
      setScanErrors([]);
      accumulatedPhotos.current = [];

      // Set up event listeners for incremental scan
      const unlistenPhoto = await listen<{ photo: Photo; index: number; change_type: string }>('photo-discovered', (event) => {
        console.log('📸 [INCREMENTAL] Photo discovered:', event.payload.change_type, event.payload.index + 1);
        accumulatedPhotos.current.push(event.payload.photo);
        
        // Update UI immediately for incremental scans (fewer photos expected)
        setPhotos([...accumulatedPhotos.current]);
      });

      const unlistenProgress = await listen<ScanProgress & { new_files?: number; updated_files?: number; incremental?: boolean }>('scan-progress', (event) => {
        console.log('📊 [INCREMENTAL] Scan progress:', event.payload);
        setScanProgress(event.payload);
      });

      const unlistenComplete = await listen<ScanComplete & { photos?: Photo[]; new_photos?: number; updated_photos?: number; deleted_photos?: number; unchanged_photos?: number; incremental?: boolean }>('scan-complete', (event) => {
        console.log('✅ [INCREMENTAL] Scan complete:', event.payload);
        setScanComplete(event.payload);
        
        // Announce incremental scan completion
        const announcement = `Rescan complete. ${event.payload.new_photos || 0} new photos, ${event.payload.updated_photos || 0} updated, ${event.payload.deleted_photos || 0} removed`;
        const announcer = document.createElement('div');
        announcer.setAttribute('aria-live', 'assertive');
        announcer.className = 'sr-only';
        announcer.textContent = announcement;
        document.body.appendChild(announcer);
        setTimeout(() => document.body.removeChild(announcer), 2000);
        
        if (event.payload.photos) {
          setPhotos(event.payload.photos);
          accumulatedPhotos.current = event.payload.photos;
        }
        
        setScanning(false);
        setLoading(false);
        
        // Clean up listeners
        unlistenPhoto();
        unlistenProgress();
        unlistenComplete();
      });

      const unlistenError = await listen<ScanError>('scan-error', (event) => {
        console.error('❌ [INCREMENTAL] Scan error:', event.payload.error);
        setScanErrors(prev => [...prev, event.payload]);
        
        if (event.payload.error_type === 'invalid_path') {
          setError(event.payload.error);
          setScanning(false);
          setLoading(false);
          
          unlistenPhoto();
          unlistenProgress();
          unlistenComplete();
          unlistenError();
        }
      });

      console.log('🔄 [INCREMENTAL] Starting incremental scan for:', lastScanPath);
      await startIncrementalScan(lastScanPath);
      
    } catch (error) {
      console.error('Failed to start rescan:', error);
      setError('Failed to start rescan');
      setScanning(false);
      setLoading(false);
    }
  };

  // Handle import button click
  const handleImport = async () => {
    let lastUpdate = Date.now();
    if (!isImportEnabled()) return;
    
    try {
      setScanning(true);
      setLoading(true);
      setError(null);
      setLocalError(null);
      setScanProgress(null);
      setFirst30Progress(null);
      accumulatedPhotos.current = [];

      // Listen for streaming photo discoveries
      const unlistenPhoto = await listen<{ photo: Photo; index: number }>('photo-discovered', (event) => {
        console.log('📸 [STREAMING] Photo discovered:', event.payload.index + 1);
        accumulatedPhotos.current.push(event.payload.photo);
        const now = Date.now();
        
        // Batch updates for better performance - immediate updates for first 30 photos, then time-based
        const shouldUpdateImmediately = accumulatedPhotos.current.length <= 30;
        const shouldUpdateByTime = (now - lastUpdate > 500);
        
        if (shouldUpdateImmediately || shouldUpdateByTime) {
          // Clear any pending batch update since we're updating now
          if (batchUpdateTimeoutRef.current) {
            clearTimeout(batchUpdateTimeoutRef.current);
            batchUpdateTimeoutRef.current = null;
          }
          
          lastUpdate = now;
          console.log(`🔄 [STREAMING] Updating UI with ${accumulatedPhotos.current.length} photos`);
          setPhotos([...accumulatedPhotos.current]);
        } else if (!batchUpdateTimeoutRef.current) {
          // Schedule a batched update if one isn't already scheduled
          const remainingTime = 500 - (now - lastUpdate);
          batchUpdateTimeoutRef.current = window.setTimeout(() => {
            console.log(`🔄 [STREAMING] Batched UI update with ${accumulatedPhotos.current.length} photos`);
            setPhotos([...accumulatedPhotos.current]);
            lastUpdate = Date.now();
            batchUpdateTimeoutRef.current = null;
          }, Math.max(remainingTime, 100)); // Minimum 100ms delay
        }
        
        // After first batch of photos (100), stop showing loading screen
        if (accumulatedPhotos.current.length === 100) {
          console.log('✅ [STREAMING] First 100 photos loaded, transitioning to gallery...');
          setScanning(false);
          setLoading(false);
        }
      });

      // Listen for streaming scan progress events
      const unlistenProgress = await listen<ScanProgress>('scan-progress', (event) => {
        console.log('📊 [STREAMING] Scan progress:', event.payload);
        setScanProgress(event.payload);
        
        // Announce progress to screen readers every 100 photos
        if (event.payload.discovered > 0 && event.payload.discovered % 100 === 0) {
          const announcement = `Found ${event.payload.discovered} photos so far`;
          // Create a temporary element for screen reader announcement
          const announcer = document.createElement('div');
          announcer.setAttribute('aria-live', 'polite');
          announcer.setAttribute('aria-atomic', 'true');
          announcer.className = 'sr-only';
          announcer.textContent = announcement;
          document.body.appendChild(announcer);
          setTimeout(() => document.body.removeChild(announcer), 1000);
        }
      });

      // Listen for scan completion
      const unlistenComplete = await listen<ScanComplete & { photos?: Photo[] }>('scan-complete', (event) => {
        console.log('✅ [STREAMING] Scan complete:', event.payload.total_photos, 'photos');
        setScanComplete(event.payload);
        
        // Announce completion to screen readers
        const announcement = `Scan complete. Found ${event.payload.total_photos} photos in ${Math.round(event.payload.duration_ms / 1000)} seconds`;
        const announcer = document.createElement('div');
        announcer.setAttribute('aria-live', 'assertive');
        announcer.setAttribute('aria-atomic', 'true');
        announcer.className = 'sr-only';
        announcer.textContent = announcement;
        document.body.appendChild(announcer);
        setTimeout(() => document.body.removeChild(announcer), 2000);
        
        // If we have photos in the event, use them
        if (event.payload.photos) {
          setPhotos(event.payload.photos);
          accumulatedPhotos.current = event.payload.photos;
        }
        
        setScanning(false);
        setLoading(false);
        
        // Clean up listeners
        unlistenPhoto();
        unlistenProgress();
        unlistenComplete();
        
        // Clean up any pending batch update
        if (batchUpdateTimeoutRef.current) {
          clearTimeout(batchUpdateTimeoutRef.current);
          batchUpdateTimeoutRef.current = null;
        }
      });

      // Listen for scan errors
      const unlistenError = await listen<ScanError>('scan-error', (event) => {
        console.error('❌ [STREAMING] Scan error:', event.payload.error);
        setScanErrors(prev => [...prev, event.payload]);
        
        // For critical errors, stop scanning
        if (event.payload.error_type === 'invalid_path') {
          setError(event.payload.error);
          setScanning(false);
          setLoading(false);
          
          // Clean up listeners
          unlistenPhoto();
          unlistenProgress();
          unlistenComplete();
          unlistenError();
          
          // Clean up any pending batch update
          if (batchUpdateTimeoutRef.current) {
            clearTimeout(batchUpdateTimeoutRef.current);
            batchUpdateTimeoutRef.current = null;
          }
        }
        
        // Announce error to screen readers
        const announcement = `Error accessing ${event.payload.path}: ${event.payload.error}`;
        const announcer = document.createElement('div');
        announcer.setAttribute('aria-live', 'assertive');
        announcer.setAttribute('aria-atomic', 'true');
        announcer.className = 'sr-only';
        announcer.textContent = announcement;
        document.body.appendChild(announcer);
        setTimeout(() => document.body.removeChild(announcer), 3000);
      });

      console.log('🎧 [PROGRESSIVE] Event listeners set up, starting scan...');
      let photos: Photo[] = [];

      // Execute appropriate scan based on import mode
      switch (importMode) {
        case 'common': {
          // Get selected folder paths
          const paths: string[] = [];
          if (selectedFolders.documents && systemFolders?.documents) {
            paths.push(systemFolders.documents);
          }
          if (selectedFolders.pictures && systemFolders?.pictures) {
            paths.push(systemFolders.pictures);
          }
          if (selectedFolders.desktop && systemFolders?.desktop) {
            paths.push(systemFolders.desktop);
          }
          if (selectedFolders.downloads && systemFolders?.downloads) {
            paths.push(systemFolders.downloads);
          }

          console.log('🔍 [PROGRESSIVE] Scanning common folders:', paths);
          photos = await scanMultipleDirectories(paths);
          console.log('✅ [PROGRESSIVE] Scan complete, got', photos.length, 'photos from command');
          break;
        }

        case 'whole': {
          console.log('🔍 [PROGRESSIVE] Scanning all drives...');
          photos = await scanAllDrives();
          console.log('✅ [PROGRESSIVE] Scan complete, got', photos.length, 'photos from command');
          break;
        }

        case 'custom': {
          if (!customFolderPath) {
            throw new Error('No folder selected');
          }
          console.log('🔍 [STREAMING] Starting streaming scan for custom folder:', customFolderPath);
          await startScan(customFolderPath);
          
          // Save the scan path for future incremental scans
          try {
            const { invoke } = await import('@tauri-apps/api/core');
            const currentSettings = await invoke<any>('load_settings_command').catch(() => ({}));
            await invoke('save_settings_command', { 
              settings: { 
                ...currentSettings, 
                lastScanPath: customFolderPath 
              } 
            });
            setLastScanPath(customFolderPath);
          } catch (error) {
            console.warn('Failed to save last scan path:', error);
          }
          
          console.log('✅ [STREAMING] Scan started, will receive events');
          // Don't wait for completion - events will handle the rest
          photos = []; // Empty array since we're using events
          break;
        }

        default:
          throw new Error('Invalid import mode');
      }

      console.log(`Found ${photos.length} photos`);
      
      // Clean up listeners
      unlistenPhoto();
      unlistenProgress();
      
      // IMPORTANT: Load ALL photos from database, not from scan result
      // This ensures we get any existing photos plus the new ones
      console.log(`Scanned ${photos.length} new photos, loading all photos from database...`);
      const { invoke } = await import('@tauri-apps/api/core');
      const allPhotos = await invoke<Photo[]>('load_index_command');
      
      // For large libraries (>1000 photos), don't load all at once to avoid UI freeze
      if (allPhotos.length <= 1000) {
        setPhotos(allPhotos);
        console.log(`✓ Loaded ${allPhotos.length} total photos from database`);
      } else {
        // Keep the progressive loading results, don't overwrite with full array
        console.log(`✓ Large library (${allPhotos.length} photos) - keeping progressive loading to avoid UI freeze`);
      }
      
      // Stop loading (if not already stopped after first 30)
      setScanning(false);
      setLoading(false);
      
      // Save index to disk in background (don't block UI)
      console.log(`Saving ${photos.length} photos to database...`);
      saveIndex(photos).then(() => {
        console.log('✓ Photos saved to database successfully');
      }).catch((error) => {
        console.error('✗ Failed to save index to database:', error);
        setError(`Failed to save photos to database: ${error}`);
      });

    } catch (error) {
      console.error('Failed to scan:', error);
      const errorMsg = error instanceof Error ? error.message : 'Failed to scan for photos';
      setError(errorMsg);
      setLocalError(errorMsg);
      setScanning(false);
      setLoading(false);
    }
  };

  const helperText = getHelperText();

  return (
    <div className="flex flex-col items-center justify-center min-h-screen bg-gray-900 text-white p-8">
      <div className="max-w-2xl w-full space-y-8">
        {/* Header */}
        <div className="text-center">
          <h1 className="text-4xl font-bold mb-2">Welcome to Picasera</h1>
          <p className="text-gray-400 text-lg">
            Picasera is ready to search for pictures on your computer
          </p>
        </div>

        {/* Main content card */}
        <div className="bg-gray-800 rounded-lg p-8 space-y-6">
          {/* Import options selector */}
          <div>
            <h2 className="text-xl font-semibold mb-4">Choose how to import photos</h2>
            <ImportOptionsSelector
              selectedMode={importMode}
              onModeChange={handleModeChange}
              disabled={scanning}
            />
          </div>

          {/* Folder toggles (only for common mode) */}
          {importMode === 'common' && (
            <div>
              <h3 className="text-lg font-medium mb-3">Select folders to scan</h3>
              {systemFoldersLoading ? (
                <div className="flex items-center justify-center p-8 text-gray-400">
                  <Loader2 className="w-5 h-5 animate-spin mr-2" />
                  <span>Loading system folders...</span>
                </div>
              ) : systemFolders ? (
                <FolderToggles
                  folders={selectedFolders}
                  onToggle={handleFolderToggle}
                  folderPaths={systemFolders}
                  disabled={scanning}
                />
              ) : (
                <div className="text-center p-4 text-gray-400">
                  <p className="text-sm">Unable to load system folders.</p>
                  <p className="text-xs mt-1">You can still use the custom folder option.</p>
                </div>
              )}
            </div>
          )}

          {/* Import preview */}
          <ImportPreview
            mode={importMode}
            selectedFolders={importMode === 'common' ? selectedFolders : undefined}
            systemFolders={systemFolders}
            customPath={customFolderPath}
          />

          {/* Import/Rescan buttons */}
          <div className="space-y-2">
            {!scanning ? (
              <div className="space-y-2">
                {/* Main import button */}
                <button
                  onClick={handleImport}
                  disabled={!isImportEnabled()}
                  className="w-full bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black font-semibold py-3 px-6 rounded-lg transition-colors flex items-center justify-center gap-2"
                >
                  Start Import
                </button>
                
                {/* Rescan button for existing libraries */}
                {hasExistingPhotos && lastScanPath && (
                  <button
                    onClick={handleRescan}
                    className="w-full bg-blue-500/80 hover:bg-blue-500 text-white font-semibold py-2 px-4 rounded-lg transition-colors flex items-center justify-center gap-2 text-sm"
                  >
                    <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
                    </svg>
                    Rescan for Changes
                  </button>
                )}
              </div>
            ) : (
              <div className="flex gap-2">
                <button
                  disabled
                  className="flex-1 bg-white/20 cursor-not-allowed text-white font-semibold py-3 px-6 rounded-lg transition-colors flex items-center justify-center gap-2"
                >
                  <Loader2 className="w-5 h-5 animate-spin" />
                  {scanProgress?.incremental ? 'Rescanning...' : 'Scanning...'}
                </button>
                <button
                  onClick={handleCancel}
                  className="bg-red-500/80 hover:bg-red-500 text-white font-semibold py-3 px-6 rounded-lg transition-colors flex items-center justify-center gap-2"
                >
                  Cancel
                </button>
              </div>
            )}
            
            {helperText && !scanning && (
              <p className="text-sm text-gray-400 text-center">{helperText}</p>
            )}
          </div>

          {/* Enhanced Progress indicators */}
          {scanning && first30Progress && (
            <div className="text-sm text-gray-400 space-y-2" role="status" aria-live="polite">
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
            <div className="text-sm text-gray-400 space-y-2" role="status" aria-live="polite">
              <div className="grid grid-cols-2 gap-4 text-xs">
                <div>
                  <p className="text-white font-medium">Photos Found</p>
                  <p className="text-lg font-semibold text-white">{scanProgress.discovered}</p>
                </div>
                <div>
                  <p className="text-white font-medium">Directories</p>
                  <p className="text-lg font-semibold text-white">{scanProgress.directories_processed}</p>
                </div>
                <div>
                  <p className="text-white font-medium">Supported Files</p>
                  <p>{scanProgress.supported_files}</p>
                </div>
                <div>
                  <p className="text-white font-medium">Unsupported</p>
                  <p>{scanProgress.unsupported_files}</p>
                </div>
              </div>
              
              {/* Current directory being scanned */}
              <div className="mt-3">
                <p className="text-xs text-gray-500 mb-1">Currently scanning:</p>
                <p className="text-xs truncate bg-gray-800/50 px-2 py-1 rounded" title={scanProgress.current_path}>
                  {scanProgress.current_path.split(/[\\/]/).slice(-2).join('/')}
                </p>
              </div>

              {/* Scan speed and estimated time */}
              {scanProgress.scan_speed_files_per_second > 0 && (
                <div className="flex justify-between text-xs">
                  <span>Speed: {Math.round(scanProgress.scan_speed_files_per_second)} files/sec</span>
                  {scanProgress.estimated_time_remaining_ms && (
                    <span>Est. time: {Math.round(scanProgress.estimated_time_remaining_ms / 1000)}s</span>
                  )}
                </div>
              )}

              {/* Progress bar */}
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
            <div className="text-sm text-gray-400" role="status" aria-live="polite">
              <p>Initializing scan...</p>
            </div>
          )}

          {/* Scan completion summary */}
          {scanComplete && !scanning && (
            <div className="text-sm text-gray-400 space-y-2 bg-green-900/20 p-3 rounded" role="status" aria-live="polite">
              <p className="text-green-400 font-medium">
                {scanComplete.incremental ? 'Rescan Complete!' : 'Scan Complete!'}
              </p>
              <div className="grid grid-cols-2 gap-2 text-xs">
                <div>Photos found: {scanComplete.total_photos}</div>
                <div>Duration: {Math.round(scanComplete.duration_ms / 1000)}s</div>
                {scanComplete.incremental ? (
                  <>
                    <div>New photos: {scanComplete.new_photos || 0}</div>
                    <div>Updated: {scanComplete.updated_photos || 0}</div>
                    <div>Removed: {scanComplete.deleted_photos || 0}</div>
                    <div>Unchanged: {scanComplete.unchanged_photos || 0}</div>
                  </>
                ) : (
                  <>
                    <div>Directories: {scanComplete.directories_processed}</div>
                    <div>Speed: {Math.round(scanComplete.scan_speed_files_per_second)} files/sec</div>
                  </>
                )}
              </div>
              {scanComplete.errors_encountered > 0 && (
                <p className="text-yellow-400 text-xs">
                  {scanComplete.errors_encountered} errors encountered (check details below)
                </p>
              )}
            </div>
          )}

          {/* Error display with specific folder paths */}
          {scanErrors.length > 0 && (
            <div className="text-sm space-y-2">
              <p className="text-yellow-400 font-medium">Scan Issues ({scanErrors.length})</p>
              <div className="max-h-32 overflow-y-auto space-y-1">
                {scanErrors.slice(0, 5).map((error, index) => (
                  <div key={index} className="text-xs bg-yellow-900/20 p-2 rounded">
                    <p className="text-yellow-400 font-medium">
                      {error.error_type === 'permission_denied' ? 'Access Denied' : 
                       error.error_type === 'invalid_path' ? 'Invalid Path' : 
                       error.error_type === 'io_error' ? 'I/O Error' : 'Error'}
                    </p>
                    <p className="text-gray-400 truncate" title={error.path}>
                      {error.path.split(/[\\/]/).slice(-2).join('/')}
                    </p>
                    <p className="text-gray-500">{error.error}</p>
                  </div>
                ))}
                {scanErrors.length > 5 && (
                  <p className="text-xs text-gray-500 text-center">
                    ... and {scanErrors.length - 5} more issues
                  </p>
                )}
              </div>
            </div>
          )}

          {/* Help section */}
          {!scanning && (
            <div className="text-xs text-gray-500 space-y-2 border-t border-gray-800 pt-4">
              <div className="flex items-center gap-2">
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <span className="font-medium">Scanning Tips</span>
              </div>
              <ul className="space-y-1 ml-6 text-gray-400">
                <li>• Scanning is non-blocking - you can cancel anytime</li>
                <li>• Photos appear as they're discovered</li>
                <li>• Use "Rescan for Changes" to find new/modified photos</li>
                <li>• Large libraries may take several minutes to complete</li>
                {scanErrors.length > 0 && (
                  <li className="text-yellow-400">• Some folders couldn't be accessed due to permissions</li>
                )}
              </ul>
            </div>
          )}

          {/* General error display */}
          {localError && (
            <div className="text-sm text-red-400 bg-red-900/20 p-3 rounded" role="alert">
              <p>{localError}</p>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="text-sm text-gray-500 text-center">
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
