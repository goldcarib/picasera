import { useEffect, useState } from 'react';
import './App.css';
import { SetupScreen, GalleryView } from './components';
import { BackupWindow } from './components/BackupWindow';
import { ErrorBoundary } from './components/ErrorBoundary';
import { useAppStore } from './stores';
import { useTauri } from './hooks';

function App() {
  const { photos, setPhotos, setSettings } = useAppStore();
  const { loadIndex, loadSettings } = useTauri();
  const [isInitialized, setIsInitialized] = useState(false);
  const [currentRoute, setCurrentRoute] = useState(window.location.hash);

  // Handle hash-based routing for backup window
  useEffect(() => {
    const handleHashChange = () => {
      setCurrentRoute(window.location.hash);
    };
    
    window.addEventListener('hashchange', handleHashChange);
    return () => window.removeEventListener('hashchange', handleHashChange);
  }, []);

  // Load cached index and settings on startup
  useEffect(() => {
    const initialize = async () => {
      try {
        // Load settings first
        console.log('Loading settings...');
        const savedSettings = await loadSettings();
        console.log('Settings loaded:', savedSettings);
        setSettings(savedSettings);

        // Apply theme immediately after loading settings
        const { applyTheme } = await import('./themes');
        applyTheme(savedSettings.theme || 'dark');

        // Then load cached index
        console.log('Loading cached index...');
        const cachedPhotos = await loadIndex();
        console.log(`Loaded ${cachedPhotos.length} photos from cache`);
        if (cachedPhotos.length > 0) {
          setPhotos(cachedPhotos);
          
          // DON'T generate all thumbnails on startup - let them load on-demand
          // Thumbnails will be generated as photos come into view
          console.log('Photos loaded. Thumbnails will generate on-demand as you scroll.');
        }
      } catch (error) {
        console.error('Failed to initialize:', error);
        // It's okay if there's no cached data on first run
        // Apply default theme on error
        const { applyTheme } = await import('./themes');
        applyTheme('dark');
      } finally {
        setIsInitialized(true);
      }
    };

    initialize();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []); // Only run once on mount

  // Show loading state while initializing
  if (!isInitialized) {
    return (
      <div className="flex items-center justify-center min-h-screen bg-gray-900 text-white">
        <div className="text-center">
          <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-white mx-auto mb-4"></div>
          <p>Loading Picasera...</p>
        </div>
      </div>
    );
  }

  // Handle backup window route
  if (currentRoute === '#/backup') {
    return (
      <ErrorBoundary>
        <BackupWindow />
      </ErrorBoundary>
    );
  }

  // Show setup screen if no photos, otherwise show gallery
  return (
    <ErrorBoundary>
      {photos.length === 0 ? <SetupScreen /> : <GalleryView />}
    </ErrorBoundary>
  );
}

export default App;
