import { useEffect, useState, useRef } from 'react';
import './App.css';
import { SetupScreen, GalleryView } from './components';
import { BackupWindow } from './components/BackupWindow';
import { ErrorBoundary } from './components/ErrorBoundary';
import { LoadingScreen } from './components/LoadingScreen';
import { DevModeStabilityMonitor } from './components/DevModeStabilityMonitor';
import { useAppStore } from './stores';
import { useTauri } from './hooks';

// Development mode stability imports
if (import.meta.env.DEV) {
  import('./utils/devModeStability');
  import('./config/devMode');
}

function App() {
  const { photos, loading, setPhotos, setSettings, setLoading } = useAppStore();
  const { loadIndex, loadSettings } = useTauri();
  const [isInitialized, setIsInitialized] = useState(false);
  const [currentRoute, setCurrentRoute] = useState(window.location.hash);
  
  // Debug refs (always declared to maintain hook order)
  const prevPhotosLength = useRef(0);
  const prevLoading = useRef(loading);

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
        setLoading(true);
        
        // Load settings and index in parallel for faster startup
        console.log('Loading settings and index...');
        const [savedSettings, cachedPhotos] = await Promise.all([
          loadSettings(),
          loadIndex()
        ]);
        
        console.log('Settings loaded:', savedSettings);
        console.log(`Loaded ${cachedPhotos.length} photos from cache`);
        
        // Apply settings
        setSettings(savedSettings);

        // Apply theme immediately
        const { applyTheme } = await import('./themes');
        applyTheme(savedSettings.theme || 'dark');

        // Set photos
        if (cachedPhotos.length > 0) {
          setPhotos(cachedPhotos);
          console.log('Photos loaded. Thumbnails will generate on-demand as you scroll.');
        }
      } catch (error) {
        console.error('Failed to initialize:', error);
        // It's okay if there's no cached data on first run
        // Apply default theme on error
        const { applyTheme } = await import('./themes');
        applyTheme('dark');
      } finally {
        setLoading(false);
        setIsInitialized(true);
      }
    };

    initialize();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []); // Only run once on mount

  // Show loading state while initializing (but not during progressive loading)
  if (!isInitialized || (loading && photos.length === 0)) {
    return (
      <LoadingScreen
        message={!isInitialized ? 'Initializing Picasera...' : 'Loading photos...'}
        subMessage={photos.length > 0 ? `${photos.length} photos indexed` : undefined}
      />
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

  // Debug logging (only on significant state changes)
  if (import.meta.env.DEV) {
    if (prevPhotosLength.current !== photos.length || prevLoading.current !== loading) {
      console.log('📱 [APP] State change:', { 
        photosLength: photos.length, 
        loading, 
        isInitialized,
        showingComponent: photos.length === 0 ? 'SetupScreen' : 'GalleryView'
      });
      prevPhotosLength.current = photos.length;
      prevLoading.current = loading;
    }
  }

  // Show setup screen if no photos, otherwise show gallery
  // During progressive loading, photos.length > 0 will trigger the transition to gallery
  return (
    <ErrorBoundary>
      {photos.length === 0 ? <SetupScreen /> : <GalleryView />}
      <DevModeStabilityMonitor />
    </ErrorBoundary>
  );
}

export default App;
