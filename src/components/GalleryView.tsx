import React, { useState, useRef, useEffect, useMemo, useCallback, Suspense } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';
import { convertFileSrc } from '@tauri-apps/api/core';
import { useAppStore } from '../stores';
import { Image as ImageIcon, FolderOpen, ChevronLeft, ChevronRight, Settings as SettingsIcon, X, Grid3x3, LayoutGrid, Folder, Plus, CheckSquare } from 'lucide-react';
import { GalleryGrid } from './gallery/GalleryGrid';
import { JustifiedGalleryGrid } from './gallery/JustifiedGalleryGrid';
import { FullscreenViewer } from './viewer/FullscreenViewer';
import { AlbumList, AlbumManager, AlbumPickerDialog } from './albums';
import { PhotoContextMenu } from './gallery/PhotoContextMenu';
import { BatchOperationsToolbar } from './gallery/BatchOperationsToolbar';
import { TagEditorDialog } from './tags/TagEditorDialog';
import { SearchBar } from './SearchBar';
import { ColorFilter } from './filters/ColorFilter';
import { LocationFilter } from './filters/LocationFilter';
// import { PersonFilter } from './filters/PersonFilter'; // Disabled - feature not ready
// import { ActivityFilter } from './filters/ActivityFilter'; // Disabled - replaced with manual tagging
import { AspectRatioFilter } from './filters/AspectRatioFilter';
import { RatingFilter } from './rating/RatingFilter';
import { FilterChips } from './filters/FilterChips';
import { FilterPresets, useFilterPresets } from './filters/FilterPresets';
import { useFilteredPhotos, useTauri } from '../hooks';
// import { useImageCache, useImagePreloader } from '../hooks'; // Unused - advanced image loading disabled
import { useDevPerformance, useDevAsyncPerformance } from '../hooks/useDevPerformance';
import { getDevModeConfig } from '../config/devMode';
import { ThumbnailProgress, ScanProgress, PhotoDiscovered, Photo, Album } from '../types';
import { ThumbnailProgressBar } from './ThumbnailProgressBar';
import { Settings } from './Settings';
import { AIToggleButtons } from './AIToggleButtons';
import { ExtensionToolbarButton } from './extensions/ExtensionToolbarButton';
// import { MemoryMonitor } from './MemoryMonitor';
// import { ScrollPerformanceMonitor } from './ScrollPerformanceMonitor';
// import { RenderPerformanceMonitor } from './RenderPerformanceMonitor';
// import { ViewerPerformanceMonitor } from './ViewerPerformanceMonitor';
// import { useLightweightPerformance, useMemoryTracking } from '../hooks/useLightweightPerformance';
// import { SimplePerfMonitor } from './SimplePerfMonitor';
// import { AdvancedImageLoadingMonitor } from './AdvancedImageLoadingMonitor'; // Unused - advanced image loading disabled

export const GalleryView: React.FC = () => {
  const { photos, loading, yearFilter, monthFilter, colorFilter, colorThreshold, countryFilter, personFilter, activityFilter, aspectRatioFilter, ratingFilter, settings, setFilters, setColorFilter, setCountryFilter, setPersonFilter, setActivityFilter, setAspectRatioFilter, setRatingFilter, addTag, setPhotos, addPhoto, setLoading, setError, setSearchQuery, selectedPhotoPaths, multiSelectMode, togglePhotoSelection, clearSelection, selectAllPhotos, setMultiSelectMode, updateSettings, colorExtractionStatus, setColorExtractionStatus } = useAppStore();
  const [currentPhotoIndex, setCurrentPhotoIndex] = useState<number | null>(null);
  const [thumbnailProgress, setThumbnailProgress] = useState<ThumbnailProgress | null>(null);
  const [albums, setAlbums] = useState<Album[]>([]);
  const [selectedAlbumId, setSelectedAlbumId] = useState<string | null>(null);
  const [contextMenu, setContextMenu] = useState<{ photo: Photo; position: { x: number; y: number } } | null>(null);
  const [albumPickerPhoto, setAlbumPickerPhoto] = useState<Photo | null>(null);
  const [showBatchAlbumPicker, setShowBatchAlbumPicker] = useState(false);
  const [showTagEditor, setShowTagEditor] = useState(false);
  const [tagEditorPhotos, setTagEditorPhotos] = useState<Photo[]>([]);
  const [showSettings, setShowSettings] = useState(false);
  const [showPresets, setShowPresets] = useState(false);
  const [showDateFilter, setShowDateFilter] = useState(false);
  const [showThumbnailToast, setShowThumbnailToast] = useState(false);
  const [showColorExtractionToast, setShowColorExtractionToast] = useState(false);
  const [albumToast, setAlbumToast] = useState<{ message: string; type: 'success' | 'error' | 'info' } | null>(null);
  const [facesByPhoto, setFacesByPhoto] = useState<Map<string, string[]>>(new Map());
  const [activitiesByPhoto, setActivitiesByPhoto] = useState<Map<string, string[]>>(new Map());
  const thumbnailToastShown = useRef(false); // Track if toast was shown this session
  const colorExtractionToastShown = useRef(false); // Track if color extraction toast was shown
  const { scanDirectoryLegacy, startScan, cancelScan, saveIndex, getAlbums, createAlbum, addPhotoToAlbum, removePhotoFromAlbum, renameAlbum, deleteAlbum, deletePhoto, showInFolder, printPhoto, sharePhoto, startThumbnailService, savePhotoTags, getPhotoTags, batchSaveTags, startFileWatcher, indexSinglePhoto } = useTauri();
  const accumulatedPhotos = useRef<Photo[]>([]);
  const thumbnailServiceStarted = useRef(false);
  
  // DEVELOPMENT MODE STABILITY: Advanced image loading disabled to prevent memory issues
  // The advanced system was consuming 1.6GB+ memory and causing freezes
  
  // DEVELOPMENT MODE STABILITY: Use new performance monitoring system
  const devConfig = getDevModeConfig();
  const { startRender, endRender, logSummary, isPerformant } = useDevPerformance('GalleryView', {
    enableLogging: devConfig.enablePerformanceMonitoring,
    logThreshold: 16, // Log renders slower than 16ms (60fps)
    sampleRate: devConfig.enableVerboseLogging ? 1 : 5, // Sample every render in verbose mode
  });
  
  const { startOperation, endOperation } = useDevAsyncPerformance('GalleryView-Operations');
  
  // Define helper functions BEFORE useEffects to avoid initialization errors
  // REMOVED: loadFacesData function (face detection feature removed)

  const loadAlbums = async () => {
    try {
      const loadedAlbums = await getAlbums();
      setAlbums(loadedAlbums as Album[]);
    } catch (error) {
      console.error('Failed to load albums:', error);
    }
  };
  
  // Start background thumbnail service when photos are loaded (only once per session)
  // TEMPORARILY DISABLED: Background service competes with viewer for disk I/O
  // TODO: Re-enable with proper throttling and priority management
  useEffect(() => {
    const startServiceIfNeeded = async () => {
      if (photos.length > 30 && !thumbnailServiceStarted.current) {
        thumbnailServiceStarted.current = true;
        
        // DISABLED: Background thumbnail generation causes 3+ second delays in viewer
        // Thumbnails will be generated on-demand instead
        console.log(`Background thumbnail service disabled - thumbnails generated on-demand`);
        
        /* ORIGINAL CODE - RE-ENABLE AFTER FIXING DISK I/O CONTENTION
        const photoPaths = photos.map(p => p.path);
        
        if (photoPaths.length > 0) {
          console.log(`Starting background thumbnail service for ${photoPaths.length} photos (will skip existing thumbnails)...`);
          
          try {
            await startThumbnailService(photoPaths);
          } catch (error) {
            console.error('Failed to start thumbnail service:', error);
            thumbnailServiceStarted.current = false;
          }
        }
        */
      }
    };
    
    startServiceIfNeeded();
  }, [photos.length, startThumbnailService]);
  
  // Listen for thumbnail service progress events
  useEffect(() => {
    let unlistenProgress: (() => void) | undefined;
    let unlistenComplete: (() => void) | undefined;
    
    const setupListener = async () => {
      const { listen } = await import('@tauri-apps/api/event');
      
      // Show simple toast when thumbnail generation starts
      unlistenProgress = await listen<{ completed: number; failed: number; total: number; current_path: string }>(
        'thumbnail-service-progress',
        (event) => {
          const { completed, total } = event.payload;
          
          // Show toast only once when generation starts
          if (!thumbnailToastShown.current && total > 0) {
            setShowThumbnailToast(true);
            thumbnailToastShown.current = true;
            
            // Auto-dismiss after 3 seconds
            setTimeout(() => {
              setShowThumbnailToast(false);
            }, 3000);
          }
          
          // Log progress for debugging
          console.log(`Background thumbnails: ${completed}/${total}`);
        }
      );
      
      // Listen for completion
      unlistenComplete = await listen('thumbnail-service-complete', async () => {
        console.log('✓ Background thumbnail generation completed');
      });
    };
    
    setupListener();
    
    return () => {
      if (unlistenProgress) unlistenProgress();
      if (unlistenComplete) unlistenComplete();
    };
  }, []);
  
  // Listen for color extraction events
  useEffect(() => {
    let unlistenStarted: (() => void) | undefined;
    let unlistenComplete: (() => void) | undefined;
    
    const setupListener = async () => {
      const { listen } = await import('@tauri-apps/api/event');
      
      // Listen for color extraction start
      unlistenStarted = await listen('color-extraction-started', (event: any) => {
        const { total } = event.payload;
        
        // Show toast only once when extraction starts
        if (!colorExtractionToastShown.current && total > 0) {
          setShowColorExtractionToast(true);
          colorExtractionToastShown.current = true;
          
          // Auto-dismiss after 5 seconds
          setTimeout(() => {
            setShowColorExtractionToast(false);
          }, 5000);
        }
        
        console.log(`Color extraction started for ${total} photos`);
      });
      
      // Listen for completion
      unlistenComplete = await listen('color-extraction-complete', async (event: any) => {
        const { total } = event.payload;
        console.log(`✓ Color extraction completed for ${total} photos`);
        
        // Reload photos from database to get the updated color data
        console.log('Reloading photos to get color data...');
        try {
          const { invoke } = await import('@tauri-apps/api/core');
          const updatedPhotos = await invoke<Photo[]>('load_index_command');
          setPhotos(updatedPhotos);
          console.log(`✓ Photos reloaded with color data for ${updatedPhotos.filter(p => p.dominant_colors).length} photos`);
        } catch (error) {
          console.error('Failed to reload photos after color extraction:', error);
        }
      });
    };
    
    setupListener();
    
    return () => {
      if (unlistenStarted) unlistenStarted();
      if (unlistenComplete) unlistenComplete();
    };
  }, [setColorExtractionStatus]);
  
  // Load albums, faces, and extensions in parallel on mount
  useEffect(() => {
    const initializeGallery = async () => {
      console.log('🚀 [INIT] Starting gallery initialization...');
      
      // Load all data in parallel for faster startup
      await Promise.all([
        loadAlbums(),
        // REMOVED: loadFacesData() call (face detection feature removed)
        (async () => {
          const { useExtensionStore } = await import('../stores/extensionStore');
          await useExtensionStore.getState().loadExtensions();
        })(),
        // DEVELOPMENT MODE STABILITY: Initialize memory manager for better resource tracking
        (async () => {
          if (import.meta.env.DEV) {
            const { memoryManager } = await import('../utils/memoryManager');
            memoryManager.startMonitoring();
            console.log('🧠 [DEV] Memory monitoring started for development stability');
          }
        })()
      ]);
      
      console.log('✅ [INIT] Gallery initialization completed');

      // Add this to see if the browser can even reach "Idle"
      window.requestIdleCallback(() => {
        console.log('🧘 [PERF] Browser is finally idle and responsive');
      }, { timeout: 2000 });
    };
    
    initializeGallery();
  }, []);
  
  // Listen for files opened via "Open With" functionality
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    
    const setupFileOpenListener = async () => {
      const { listen } = await import('@tauri-apps/api/event');
      
      unlisten = await listen<string>('open-file', async (event) => {
        const filePath = event.payload;
        console.log('Opening file via "Open With":', filePath);
        
        try {
          // Get parent directory of the file
          const pathSeparator = filePath.includes('\\') ? '\\' : '/';
          const lastSeparatorIndex = filePath.lastIndexOf(pathSeparator);
          
          if (lastSeparatorIndex === -1) {
            throw new Error('Invalid file path');
          }
          
          const parentDir = filePath.substring(0, lastSeparatorIndex);
          
          setLoading(true);
          setError(null);
          
          // Scan the parent directory (NO album creation)
          // NOTE: Using legacy scan here because we need to wait for completion
          // before proceeding to find the specific photo. This is a special case.
          console.log('Scanning parent directory:', parentDir);
          await scanDirectoryLegacy(parentDir);
          
          // Load ALL photos from database (to include any existing photos)
          const { invoke } = await import('@tauri-apps/api/core');
          const allPhotos = await invoke<Photo[]>('load_index_command');
          setPhotos(allPhotos);
          
          setLoading(false);
          
          // Find and open the specific photo that was clicked
          const photoIndex = allPhotos.findIndex(p => p.path === filePath);
          if (photoIndex !== -1) {
            console.log(`Opening photo at index ${photoIndex}`);
            setCurrentPhotoIndex(photoIndex);
          } else {
            console.warn('Photo not found in loaded photos:', filePath);
            // Still show the gallery even if we can't find the exact photo
          }
        } catch (error) {
          console.error('Failed to open file:', error);
          setError(error instanceof Error ? error.message : 'Failed to open file');
          setLoading(false);
        }
      });
    };
    
    setupFileOpenListener();
    
    return () => {
      if (unlisten) unlisten();
    };
  }, [scanDirectoryLegacy, setPhotos, setLoading, setError]);

  // Load activities when activity filter is active
  useEffect(() => {
    if (activityFilter.length > 0 && photos.length > 0) {
      const loadActivities = async () => {
        const activitiesMap = new Map<string, string[]>();
        
        // REMOVED: Activity loading (unused AI feature)
        // Activity tags were part of the object detection system which has been removed
        setActivitiesByPhoto(new Map());
      };
      
      loadActivities();
    }
  }, [activityFilter, photos]);

  // File system watcher - detect changes to photo folder
  useEffect(() => {
    if (photos.length === 0) return;  // Don't start watcher if no photos loaded
    
    let unlisten: (() => void) | undefined;
    
    const setupFileWatcher = async () => {
      try {
        // Get the directory from the first photo
        const firstPhotoPath = photos[0].path;
        const pathSeparator = firstPhotoPath.includes('\\') ? '\\' : '/';
        const lastSeparatorIndex = firstPhotoPath.lastIndexOf(pathSeparator);
        const photoDirectory = firstPhotoPath.substring(0, lastSeparatorIndex);
        
        // Start watching the directory
        await startFileWatcher(photoDirectory);
        console.log('📁 File watcher started for:', photoDirectory);
        
        // Listen for file system changes
        unlisten = await listen('fs-change', async (event: any) => {
          const { type, paths } = event.payload;
          console.log(`📁 File system change detected: ${type}`, paths);
          
          if (type === 'create') {
            // New photo(s) added
            for (const path of paths) {
              try {
                const newPhoto = await indexSinglePhoto(path);
                addPhoto(newPhoto);
                console.log('✅ Added new photo:', path);
              } catch (error) {
                console.error('Failed to index new photo:', error);
              }
            }
            
            if (paths.length > 0) {
              setAlbumToast({ message: `${paths.length} new ${paths.length === 1 ? 'photo' : 'photos'} added`, type: 'success' });
              setTimeout(() => setAlbumToast(null), 2500);
            }
          } else if (type === 'remove') {
            // Photo(s) deleted
            const updatedPhotos = photos.filter(p => !paths.includes(p.path));
            setPhotos(updatedPhotos);
            await saveIndex(updatedPhotos);
            console.log('✅ Removed deleted photos:', paths);
            
            if (paths.length > 0) {
              setAlbumToast({ message: `${paths.length} ${paths.length === 1 ? 'photo' : 'photos'} removed`, type: 'info' });
              setTimeout(() => setAlbumToast(null), 2500);
            }
          } else if (type === 'modify') {
            // Photo(s) modified - re-index
            for (const path of paths) {
              try {
                const updatedPhoto = await indexSinglePhoto(path);
                const updatedPhotos = photos.map(p => p.path === path ? updatedPhoto : p);
                setPhotos(updatedPhotos);
                console.log('✅ Updated modified photo:', path);
              } catch (error) {
                console.error('Failed to re-index modified photo:', error);
              }
            }
          }
        });
      } catch (error) {
        console.error('Failed to setup file watcher:', error);
      }
    };
    
    setupFileWatcher();
    
    return () => {
      if (unlisten) unlisten();
    };
  }, [photos.length > 0]);  // Only run when photos are first loaded

  // Get filtered photos (by date, color, location, person, activity, and rating filters) - memoized to prevent unnecessary recalculations
  const dateFilteredPhotos = useFilteredPhotos(
    photos, 
    yearFilter, 
    monthFilter, 
    colorFilter, 
    colorThreshold, 
    countryFilter, 
    personFilter, 
    facesByPhoto,
    [], // objectFilter - not implemented yet
    new Map(), // objectsByPhoto - not implemented yet
    activityFilter,
    activitiesByPhoto,
    aspectRatioFilter,
    ratingFilter
  );
  
  // Apply search filter and track matched tags
  const { searchQuery } = useAppStore();
  const { searchFilteredPhotos, matchedTagsByPhoto } = useMemo(() => {
    const searchStart = performance.now();
    
    if (!searchQuery || searchQuery.trim() === '') {
      return { searchFilteredPhotos: dateFilteredPhotos, matchedTagsByPhoto: new Map<string, string[]>() };
    }
    
    const searchTerm = searchQuery.toLowerCase().trim();
    const searchTerms = searchTerm.split(/\s+/);
    const matchedTags = new Map<string, string[]>();
    
    const filtered = dateFilteredPhotos.filter((photo) => {
      const filename = photo.path.split(/[\\/]/).pop()?.toLowerCase() || '';
      const dateStr = photo.date_created ? new Date(photo.date_created * 1000).toLocaleDateString() : '';
      const yearStr = photo.year?.toString() || '';
      const monthStr = photo.month?.toString() || '';
      
      const cameraMake = photo.exif?.camera_make?.toLowerCase() || '';
      const cameraModel = photo.exif?.camera_model?.toLowerCase() || '';
      const iso = photo.exif?.iso?.toString() || '';
      const aperture = photo.exif?.aperture?.toString() || '';
      const shutterSpeed = photo.exif?.shutter_speed || '';
      const focalLength = photo.exif?.focal_length?.toString() || '';
      
      // Tag fields - search both tag names and categories
      const tagNames = photo.tags?.map(tag => tag.name.toLowerCase()).join(' ') || '';
      const tagCategories = photo.tags?.map(tag => tag.category?.toLowerCase() || '').join(' ') || '';
      
      const searchableText = [
        filename,
        dateStr,
        yearStr,
        monthStr,
        cameraMake,
        cameraModel,
        iso,
        aperture,
        shutterSpeed,
        focalLength,
        tagNames,
        tagCategories,
      ].join(' ').toLowerCase();
      
      const matches = searchTerms.every(term => searchableText.includes(term));
      
      // Track which tags matched for this photo
      if (matches && photo.tags && photo.tags.length > 0) {
        const matchedTagIds: string[] = [];
        photo.tags.forEach(tag => {
          const tagNameLower = tag.name.toLowerCase();
          const categoryLower = tag.category?.toLowerCase() || '';
          
          searchTerms.forEach(term => {
            if (tagNameLower.includes(term) || categoryLower.includes(term)) {
              if (!matchedTagIds.includes(tag.id)) {
                matchedTagIds.push(tag.id);
              }
            }
          });
        });
        
        if (matchedTagIds.length > 0) {
          matchedTags.set(photo.path, matchedTagIds);
        }
      }
      
      return matches;
    });
    
    const searchEnd = performance.now();
    const searchTime = searchEnd - searchStart;
    
    if (import.meta.env.DEV && searchTime > 100) {
      console.log(`⚠️ [PERF] Search filtering took ${searchTime.toFixed(2)}ms for ${dateFilteredPhotos.length} photos → ${filtered.length} results`);
    }
    
    return { searchFilteredPhotos: filtered, matchedTagsByPhoto: matchedTags };
  }, [dateFilteredPhotos, searchQuery]);
  
  // Further filter by selected album
  const filteredPhotos = useMemo(() => {
  const albumStart = performance.now();
  
  let result;
  
  if (!selectedAlbumId) {
    result = searchFilteredPhotos;
  } else {
    const album = albums.find((a) => a.id === selectedAlbumId);
    
    if (!album) {
      result = searchFilteredPhotos;
    } else {
      // --- THE OPTIMIZATION ---
      // 1. Create a Set from the paths. Set lookups (.has) are O(1).
      // Doing this once outside the filter loop is extremely efficient.
      const albumPaths = new Set(album.photo_paths);
      
      // 2. Filter the photos. 
      // Before, .includes() was looping through the album for every photo.
      // Now, .has() is a direct memory address check.
      result = searchFilteredPhotos.filter((photo) => 
        albumPaths.has(photo.path)
      );
    }
  }
  
  const albumEnd = performance.now();
  const albumTime = albumEnd - albumStart;
  
  // --- LOGGING PRESERVED ---
  if (import.meta.env.DEV) {
    if (albumTime > 50) {
      console.log(`⚠️ [PERF] Album filtering took ${albumTime.toFixed(2)}ms for ${searchFilteredPhotos.length} photos → ${result.length} results`);
    }

    if (result.length > 5000) {
      console.log(`📊 [PERF] Large library detected (${result.length} photos). Virtual scrolling will handle performance optimization.`);
    }
  }

  return result;
}, [searchFilteredPhotos, selectedAlbumId, albums]);

  const selectedAlbum = albums.find((a) => a.id === selectedAlbumId);

  // VIEWER PERFORMANCE MONITORING TEMPORARILY DISABLED - CAUSING SEVERE SLOWDOWN
  // const viewerPerformance = useViewerPerformance(filteredPhotos, currentPhotoIndex || 0, {
  //   targetOpeningTime: 2000,
  //   targetNavigationTime: 1000,
  //   enablePreloading: true,
  // });

  // Filter presets
  const filterPresets = useFilterPresets(photos, setFilters, setColorFilter, setCountryFilter, setAspectRatioFilter);

  // Active filter chips
  const activeFilterChips = useMemo(() => {
    const chips = [];
    
    if (yearFilter) {
      chips.push({
        id: 'year',
        label: 'Year',
        value: yearFilter.toString(),
        onRemove: () => setFilters(null, null),
      });
    }
    
    if (monthFilter) {
      const monthNames = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
      chips.push({
        id: 'month',
        label: 'Month',
        value: monthNames[monthFilter - 1],
        onRemove: () => setFilters(yearFilter, null),
      });
    }
    
    if (colorFilter) {
      chips.push({
        id: 'color',
        label: 'Color',
        value: `RGB(${colorFilter.r},${colorFilter.g},${colorFilter.b})`,
        onRemove: () => setColorFilter(null, 70),
      });
    }
    
    if (countryFilter) {
      const photo = photos.find(p => p.country === countryFilter);
      chips.push({
        id: 'country',
        label: 'Location',
        value: photo?.country_name || countryFilter,
        onRemove: () => setCountryFilter(null),
      });
    }
    
    if (personFilter.length > 0) {
      chips.push({
        id: 'person',
        label: 'People',
        value: `${personFilter.length} ${personFilter.length === 1 ? 'person' : 'people'}`,
        onRemove: () => setPersonFilter([]),
      });
    }
    
    if (activityFilter.length > 0) {
      chips.push({
        id: 'activity',
        label: 'Activities',
        value: `${activityFilter.length} ${activityFilter.length === 1 ? 'activity' : 'activities'}`,
        onRemove: () => setActivityFilter([]),
      });
    }
    
    if (aspectRatioFilter) {
      const labels = {
        portrait: 'Portrait',
        landscape: 'Landscape',
        square: 'Square'
      };
      chips.push({
        id: 'aspect-ratio',
        label: 'Aspect Ratio',
        value: labels[aspectRatioFilter],
        onRemove: () => setAspectRatioFilter(null),
      });
    }
    
    if (selectedAlbumId) {
      chips.push({
        id: 'album',
        label: 'Album',
        value: selectedAlbum?.name || 'Unknown',
        onRemove: () => handleSelectAlbum(null),
      });
    }
    
    return chips;
  }, [yearFilter, monthFilter, colorFilter, countryFilter, personFilter, activityFilter, aspectRatioFilter, selectedAlbumId, selectedAlbum, photos, setFilters, setColorFilter, setCountryFilter, setPersonFilter, setActivityFilter, setAspectRatioFilter]);

  const handlePhotoClick = (_photo: typeof filteredPhotos[0], index: number) => {
    startRender();
    startOperation('photo-click');
    
    // Store click time globally for FullscreenViewer to access
    const clickTime = performance.now();
    (window as any).__photoClickTime = clickTime;
    
    if (import.meta.env.DEV) {
      console.log('�️ [PBERF] Photo clicked:', _photo.path);
      console.log('🔧 [DEBUG] Advanced image loading disabled for stability');
    }
    
    setCurrentPhotoIndex(index);
    
    // DEVELOPMENT MODE STABILITY: Use configuration-based preloading
    const maxPreloaded = devConfig.maxPreloadedImages;
    const preloadCount = Math.min(maxPreloaded, 2); // Limit to 2 for basic preloading
    
    if (devConfig.enableVerboseLogging) {
      console.log(`ℹ️ [PERF] Using memory-safe preloading (max: ${preloadCount})`);
    }
    
    // Basic preloading - respect configuration limits
    if (index < filteredPhotos.length - 1 && preloadCount > 0) {
      const nextImg = new Image();
      nextImg.src = convertFileSrc(filteredPhotos[index + 1].path);
    }
    if (index > 0 && preloadCount > 1) {
      const prevImg = new Image();
      prevImg.src = convertFileSrc(filteredPhotos[index - 1].path);
    }
    
    endRender();
    endOperation('photo-click');
  };

  const handleCloseViewer = () => {
    setCurrentPhotoIndex(null);
  };

  const handleFilterChange = (year: number | null, month: number | null) => {
    setFilters(year, month);
    setCurrentPhotoIndex(null); // Close viewer when filters change
  };

  const handleSelectAlbum = (albumId: string | null) => {
    setSelectedAlbumId(albumId);
    setCurrentPhotoIndex(null); // Close viewer when changing albums
  };

  const handleCreateAlbum = async (name: string) => {
    await createAlbum(name);
    await loadAlbums();
  };

  const handleRenameAlbum = async (albumId: string, newName: string) => {
    await renameAlbum(albumId, newName);
    await loadAlbums();
  };

  const handleDeleteAlbum = async (albumId: string) => {
    await deleteAlbum(albumId);
    await loadAlbums();
    if (selectedAlbumId === albumId) {
      setSelectedAlbumId(null);
    }
  };

  const handleDrop = async (albumId: string, photoPath: string) => {
    try {
      await addPhotoToAlbum(albumId, photoPath);
      await loadAlbums();
    } catch (error) {
      console.error('Failed to add photo to album:', error);
    }
  };

  const handlePhotoAdded = async (newPhoto: Photo) => {
    // Add to store
    addPhoto(newPhoto);
    
    // Save updated index
    try {
      await saveIndex([...photos, newPhoto]);
    } catch (error) {
      console.error('Failed to save index after adding photo:', error);
    }
  };

  const handlePhotoContextMenu = (photo: Photo, event: React.MouseEvent) => {
    event.preventDefault();
    setContextMenu({
      photo,
      position: { x: event.clientX, y: event.clientY },
    });
  };

  const handleContextMenuClose = () => {
    setContextMenu(null);
  };

  const handleDeletePhoto = async (photo: Photo) => {
    if (!confirm(`Delete "${photo.path.split(/[\\/]/).pop()}"?\n\nThis will permanently delete the file from your computer.`)) {
      return;
    }

    try {
      // Delete the file from disk
      await deletePhoto(photo.path);
      
      // Remove from photos array
      const updatedPhotos = photos.filter(p => p.path !== photo.path);
      setPhotos(updatedPhotos);
      
      // Save updated index
      await saveIndex(updatedPhotos);
      
      // Close viewer if this photo was open
      if (currentPhotoIndex !== null && filteredPhotos[currentPhotoIndex]?.path === photo.path) {
        setCurrentPhotoIndex(null);
      }
    } catch (error) {
      console.error('Failed to delete photo:', error);
      alert(`Failed to delete photo: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleAddToAlbum = (photo: Photo) => {
    setAlbumPickerPhoto(photo);
  };

  const handleRemoveFromAlbum = async (photo: Photo) => {
    console.log('🗑️ handleRemoveFromAlbum called:', { selectedAlbumId, photoPath: photo.path });
    if (!selectedAlbumId) {
      console.log('❌ No album selected, cannot remove');
      return;
    }

    // Show immediate feedback
    setAlbumToast({ message: 'Removing from album...', type: 'info' });

    try {
      console.log('📤 Calling removePhotoFromAlbum...');
      await removePhotoFromAlbum(selectedAlbumId, photo.path);
      console.log('✅ Photo removed, reloading albums...');
      await loadAlbums();
      console.log('✅ Albums reloaded');
      
      // Show success toast
      setAlbumToast({ message: 'Photo removed from album', type: 'success' });
      setTimeout(() => setAlbumToast(null), 2500);
    } catch (error) {
      console.error('Failed to remove photo from album:', error);
      setAlbumToast({ message: 'Failed to remove photo', type: 'error' });
      setTimeout(() => setAlbumToast(null), 3000);
    }
  };

  const handleAlbumPickerSelect = async (albumId: string) => {
    if (!albumPickerPhoto) return;

    // Show immediate feedback
    setAlbumToast({ message: 'Adding to album...', type: 'info' });

    try {
      console.log('📸 Adding photo to album:', { albumId, photoPath: albumPickerPhoto.path });
      await addPhotoToAlbum(albumId, albumPickerPhoto.path);
      console.log('✅ Photo added successfully, reloading albums...');
      await loadAlbums();
      console.log('✅ Albums reloaded, current count:', albums.length);
      setAlbumPickerPhoto(null); // Close the dialog
      
      // Show success toast
      setAlbumToast({ message: 'Photo added to album', type: 'success' });
      setTimeout(() => setAlbumToast(null), 2500);
    } catch (error) {
      console.error('❌ Failed to add photo to album:', error);
      setAlbumToast({ message: 'Failed to add photo', type: 'error' });
      setTimeout(() => setAlbumToast(null), 3000);
    }
  };

  const handleAlbumPickerCreateNew = async (name: string) => {
    if (!albumPickerPhoto) return;

    // Show immediate feedback
    setAlbumToast({ message: 'Creating album...', type: 'info' });

    try {
      const newAlbum = await createAlbum(name);
      await addPhotoToAlbum((newAlbum as Album).id, albumPickerPhoto.path);
      await loadAlbums();
      setAlbumPickerPhoto(null); // Close the dialog
      
      // Show success toast
      setAlbumToast({ message: `Album "${name}" created`, type: 'success' });
      setTimeout(() => setAlbumToast(null), 2500);
    } catch (error) {
      console.error('Failed to create album and add photo:', error);
      setAlbumToast({ message: 'Failed to create album', type: 'error' });
      setTimeout(() => setAlbumToast(null), 3000);
    }
  };

  const handleShowInfo = (photo: Photo) => {
    // Open the photo in fullscreen viewer with EXIF panel
    const index = filteredPhotos.findIndex(p => p.path === photo.path);
    if (index !== -1) {
      setCurrentPhotoIndex(index);
    }
  };

  const handleShowInFolder = async (photo: Photo) => {
    try {
      await showInFolder(photo.path);
    } catch (error) {
      console.error('Failed to show in folder:', error);
      alert(`Failed to show in folder: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handlePrintPhoto = async (photo: Photo) => {
    try {
      await printPhoto(photo.path);
    } catch (error) {
      console.error('Failed to print photo:', error);
      alert(`Failed to print photo: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleSharePhoto = async (photo: Photo) => {
    try {
      await sharePhoto(photo.path);
    } catch (error) {
      console.error('Failed to share photo:', error);
      alert(`Failed to share photo: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleEditTags = (photo: Photo) => {
    // Check if we're in multi-select mode with multiple photos selected
    if (multiSelectMode && selectedPhotoPaths.size > 1) {
      // Batch edit mode - get all selected photos
      const selectedPhotos = photos.filter(p => selectedPhotoPaths.has(p.path));
      setTagEditorPhotos(selectedPhotos);
    } else {
      // Single photo edit mode
      setTagEditorPhotos([photo]);
    }
    setShowTagEditor(true);
  };

  const handleTagClick = (tagName: string) => {
    // Close the viewer
    setCurrentPhotoIndex(null);
    
    // Add the tag to the filter (this will trigger filtering)
    addTag(tagName);
  };

  // Preload next/previous images when viewer opens or changes photo
  useEffect(() => {
    if (currentPhotoIndex === null) return;
    
    // Preload next image
    if (currentPhotoIndex < filteredPhotos.length - 1) {
      const nextImg = new Image();
      nextImg.src = convertFileSrc(filteredPhotos[currentPhotoIndex + 1].path);
    }
    
    // Preload previous image
    if (currentPhotoIndex > 0) {
      const prevImg = new Image();
      prevImg.src = convertFileSrc(filteredPhotos[currentPhotoIndex - 1].path);
    }
  }, [currentPhotoIndex, filteredPhotos]);

  // Navigation handlers for fullscreen viewer (memoized to prevent slideshow issues)
  const handleNext = useCallback(() => {
    if (currentPhotoIndex !== null && currentPhotoIndex < filteredPhotos.length - 1) {
      setCurrentPhotoIndex(currentPhotoIndex + 1);
    }
  }, [currentPhotoIndex, filteredPhotos.length]);

  const handlePrevious = useCallback(() => {
    if (currentPhotoIndex !== null && currentPhotoIndex > 0) {
      setCurrentPhotoIndex(currentPhotoIndex - 1);
    }
  }, [currentPhotoIndex]);

  const handleSaveTags = async (tags: { name: string; category?: string }[]) => {
    console.log('🏷️ handleSaveTags called with:', { tags, photoCount: tagEditorPhotos.length });
    
    try {
      if (tagEditorPhotos.length === 1) {
        // Single photo mode
        const photo = tagEditorPhotos[0];
        const tagNames = tags.map(t => t.name);
        const categories: Record<string, string> = {};
        tags.forEach(t => {
          if (t.category) {
            categories[t.name] = t.category;
          }
        });

        console.log('💾 Saving tags for single photo:', { 
          photoPath: photo.path, 
          tagNames, 
          categories 
        });

        await savePhotoTags(photo.path, tagNames, categories);
        console.log('✅ savePhotoTags completed');
        
        // Reload the photo's tags to update the UI
        console.log('📥 Fetching updated tags from database...');
        const updatedTags = await getPhotoTags(photo.path);
        console.log('📥 Retrieved tags:', updatedTags);
        
        // Update the photo in the store
        const updatedPhotos = photos.map(p => 
          p.path === photo.path ? { ...p, tags: updatedTags } : p
        );
        console.log('🔄 Updating store with new tags');
        setPhotos(updatedPhotos);
        
        console.log('💾 Saving index to disk...');
        await saveIndex(updatedPhotos);
        console.log('✅ Index saved successfully');
      } else {
        // Batch mode - add tags to all selected photos
        const photoPaths = tagEditorPhotos.map(p => p.path);
        const tagNames = tags.map(t => t.name);
        const categories: Record<string, string> = {};
        tags.forEach(t => {
          if (t.category) {
            categories[t.name] = t.category;
          }
        });

        // For batch mode, we add the new tags (not replace)
        await batchSaveTags(photoPaths, tagNames, [], categories);
        
        // Reload tags for all affected photos
        const updatedPhotos = [...photos];
        for (const photoPath of photoPaths) {
          const updatedTags = await getPhotoTags(photoPath);
          const photoIndex = updatedPhotos.findIndex(p => p.path === photoPath);
          if (photoIndex !== -1) {
            updatedPhotos[photoIndex] = { ...updatedPhotos[photoIndex], tags: updatedTags };
          }
        }
        setPhotos(updatedPhotos);
        await saveIndex(updatedPhotos);
        
        // Clear selection after batch edit
        clearSelection();
      }
      
      setShowTagEditor(false);
      setTagEditorPhotos([]);
    } catch (error) {
      console.error('Failed to save tags:', error);
      throw error; // Re-throw to let TagEditorDialog handle the error
    }
  };

  // Batch operation handlers
  const handleBatchDelete = async () => {
    const count = selectedPhotoPaths.size;
    if (!confirm(`Delete ${count} ${count === 1 ? 'photo' : 'photos'}?\n\nThis will permanently delete the files from your computer.`)) {
      return;
    }

    setLoading(true);
    const paths = Array.from(selectedPhotoPaths);
    let successCount = 0;
    let failCount = 0;

    for (const path of paths) {
      try {
        await deletePhoto(path);
        successCount++;
      } catch (error) {
        console.error(`Failed to delete ${path}:`, error);
        failCount++;
      }
    }

    // Update photos list
    const updatedPhotos = photos.filter(p => !selectedPhotoPaths.has(p.path));
    setPhotos(updatedPhotos);
    await saveIndex(updatedPhotos);

    clearSelection();
    setLoading(false);

    if (failCount > 0) {
      alert(`Deleted ${successCount} photos, ${failCount} failed`);
    } else {
      alert(`Successfully deleted ${successCount} ${successCount === 1 ? 'photo' : 'photos'}`);
    }
  };

  const handleBatchAddToAlbum = () => {
    setShowBatchAlbumPicker(true);
  };

  const handleBatchAlbumSelect = async (albumId: string) => {
    const paths = Array.from(selectedPhotoPaths);
    const count = paths.length;
    
    // Show immediate feedback
    setAlbumToast({ message: `Adding ${count} ${count === 1 ? 'photo' : 'photos'}...`, type: 'info' });
    
    let successCount = 0;
    let failCount = 0;

    for (const path of paths) {
      try {
        await addPhotoToAlbum(albumId, path);
        successCount++;
      } catch (error) {
        console.error(`Failed to add ${path} to album:`, error);
        failCount++;
      }
    }

    await loadAlbums();
    clearSelection();
    setShowBatchAlbumPicker(false);

    if (failCount > 0) {
      setAlbumToast({ message: `Added ${successCount}, ${failCount} failed`, type: 'error' });
    } else {
      setAlbumToast({ message: `Added ${successCount} ${successCount === 1 ? 'photo' : 'photos'} to album`, type: 'success' });
    }
    setTimeout(() => setAlbumToast(null), 3000);
  };

  const handleBatchAlbumCreateNew = async (name: string) => {
    setAlbumToast({ message: 'Creating album...', type: 'info' });
    
    try {
      const newAlbum = await createAlbum(name);
      await handleBatchAlbumSelect((newAlbum as Album).id);
    } catch (error) {
      console.error('Failed to create album:', error);
      setAlbumToast({ message: 'Failed to create album', type: 'error' });
      setTimeout(() => setAlbumToast(null), 3000);
    }
  };

  // Keyboard shortcuts for batch operations
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Ctrl/Cmd + A to select all (only in multi-select mode)
      if ((e.ctrlKey || e.metaKey) && e.key === 'a' && multiSelectMode) {
        e.preventDefault();
        selectAllPhotos(filteredPhotos.map(p => p.path));
      }
      
      // Escape to exit multi-select mode
      if (e.key === 'Escape' && multiSelectMode) {
        setMultiSelectMode(false);
        clearSelection();
      }
      
      // Delete key to delete selected photos
      if (e.key === 'Delete' && selectedPhotoPaths.size > 0) {
        e.preventDefault();
        handleBatchDelete();
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [multiSelectMode, selectedPhotoPaths, filteredPhotos]);

  const handleChangeFolder = async () => {
    try {
      // Open folder selection dialog
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Select New Photo Directory',
      });

      if (!selected || typeof selected !== 'string') {
        return;
      }

      setLoading(true);
      setError(null);
      setCurrentPhotoIndex(null); // Close viewer
      clearSelection(); // Clear any selections
      setMultiSelectMode(false); // Exit multi-select mode
      accumulatedPhotos.current = [];

      // Listen for individual photo discoveries (progressive loading)
      const unlistenPhoto = await listen<PhotoDiscovered>('photo-discovered', (event) => {
        accumulatedPhotos.current.push(event.payload.photo);
        
        // Progressive UI updates based on library size
        const total = event.payload.total;
        const current = accumulatedPhotos.current.length;
        
        let shouldUpdate = false;
        
        if (total < 100) {
          // Small libraries: update every photo
          shouldUpdate = true;
        } else if (total < 1000) {
          // Medium libraries: update every 10 photos
          shouldUpdate = current % 10 === 0;
        } else if (total < 5000) {
          // Large libraries: update every 25 photos
          shouldUpdate = current % 25 === 0;
        } else {
          // Very large libraries: update every 50 photos
          shouldUpdate = current % 50 === 0;
        }
        
        // Always update on first photo and last photo
        if (current === 1 || event.payload.index === total - 1) {
          shouldUpdate = true;
        }
        
        if (shouldUpdate) {
          console.log(`📸 Discovered ${current}/${total} photos`);
          setPhotos([...accumulatedPhotos.current]);
        }
        
        // Show gallery after first 50 photos for large libraries, 20 for smaller ones
        const showGalleryThreshold = total > 1000 ? 50 : 20;
        if (current === showGalleryThreshold) {
          console.log(`✓ First ${showGalleryThreshold} photos loaded, showing gallery...`);
          setLoading(false);
          setFilters(null, null);
        }
      });

      // Listen for scan progress events
      const unlistenProgress = await listen<ScanProgress>('scan-progress', (event) => {
        console.log('Scan progress:', event.payload);
      });

      // Listen for scan completion
      const unlistenComplete = await listen('scan-complete', async () => {
        console.log('✓ Scan complete, loading all photos from database...');
        
        // Clean up listeners
        unlistenPhoto();
        unlistenProgress();
        unlistenComplete();
        
        // Load ALL photos from database after scan completes
        try {
          const { invoke } = await import('@tauri-apps/api/core');
          const allPhotos = await invoke<Photo[]>('load_index_command');
          setPhotos(allPhotos);
          console.log(`✓ Final load complete: ${allPhotos.length} total photos from database`);
        } catch (error) {
          console.error('Failed to load final photo list:', error);
          // Keep the accumulated photos if final load fails
        }
        
        setLoading(false);
      });

      // Start streaming scan (non-blocking)
      await startScan(selected);
      
      // Reset filters (if not already done)
      setFilters(null, null);
      
      // Stop loading (if not already stopped after first 30)
      setLoading(false);
      
      //console.log(`✓ Import complete: ${allPhotos.length} total photos`);
    } catch (error) {
      console.error('Failed to change folder:', error);
      setError(error instanceof Error ? error.message : 'Failed to change folder');
      setLoading(false);
    }
  };

  if (photos.length === 0 && !loading) {
    return (
      <div className="flex flex-col items-center justify-center min-h-screen bg-gray-900 text-white">
        <ImageIcon className="w-24 h-24 text-gray-600 mb-4" />
        <h2 className="text-2xl font-semibold mb-2">No Photos Found</h2>
        <p className="text-gray-400 mb-4">
          The selected directory doesn't contain any supported images
        </p>
        <button
          onClick={handleChangeFolder}
          className="flex items-center gap-2 bg-white/90 hover:bg-white text-black px-4 py-2 rounded-lg transition-colors font-medium"
        >
          <FolderOpen className="w-5 h-5" />
          Select Another Folder
        </button>
      </div>
    );
  }

  const displayCount = filteredPhotos.length;
  const totalCount = photos.length;

  const sidebarCollapsed = settings.sidebar_collapsed;

  const toggleSidebar = () => {
    updateSettings({ sidebar_collapsed: !sidebarCollapsed });
  };

  return (
    <div className="h-screen bg-gray-900 text-white flex overflow-hidden">
      {/* Sidebar with Albums */}
      <aside 
        className={`bg-gray-800 border-r border-gray-700 flex flex-col flex-shrink-0 transition-all duration-300 ${
          sidebarCollapsed ? 'w-16' : 'w-64'
        }`}
        onContextMenu={(e) => e.preventDefault()}
      >
        {sidebarCollapsed ? (
          /* Collapsed sidebar - icons only */
          <div className="flex flex-col h-full">
            <div className="p-4 border-b border-gray-700 flex flex-col items-center gap-3">
              <button
                onClick={toggleSidebar}
                className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white focus:outline-none focus:ring-2 focus:ring-white/50"
                title="Expand sidebar"
                aria-label="Expand sidebar"
              >
                <ChevronRight className="w-5 h-5" />
              </button>
              <button
                onClick={() => {
                  toggleSidebar();
                  // Small delay to let sidebar expand before showing dialog
                  setTimeout(() => {
                    const albumName = prompt('Enter album name:');
                    if (albumName) {
                      handleCreateAlbum(albumName);
                    }
                  }, 100);
                }}
                className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white focus:outline-none focus:ring-2 focus:ring-white/50"
                title="New album"
                aria-label="New album"
              >
                <Plus className="w-5 h-5" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-2 flex flex-col gap-2">
              {albums.map((album) => (
                <button
                  key={album.id}
                  onClick={() => handleSelectAlbum(album.id)}
                  className={`p-2 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 min-w-[44px] min-h-[44px] flex items-center justify-center ${
                    selectedAlbumId === album.id
                      ? 'bg-white/30 text-white border-2 border-white/30'
                      : 'text-gray-400 hover:bg-gray-700 hover:text-white border-2 border-transparent'
                  }`}
                  title={album.name}
                  aria-label={album.name}
                >
                  <Folder className="w-5 h-5" />
                </button>
              ))}
            </div>
          </div>
        ) : (
          /* Expanded sidebar - full view */
          <>
            <div className="p-4 border-b border-gray-700">
              <div className="flex items-center justify-between mb-4">
                <h2 className="text-lg font-semibold">Albums</h2>
                <button
                  onClick={toggleSidebar}
                  className="p-1 hover:bg-gray-700 rounded transition-colors text-gray-400 hover:text-white focus:outline-none focus:ring-2 focus:ring-white/50"
                  title="Collapse sidebar"
                  aria-label="Collapse sidebar"
                >
                  <ChevronLeft className="w-4 h-4" />
                </button>
              </div>
              <AlbumManager onCreateAlbum={handleCreateAlbum} />
            </div>
            <div className="flex-1 overflow-y-auto p-4">
              <AlbumList
                albums={albums}
                selectedAlbumId={selectedAlbumId}
                expandedAlbumIds={useAppStore.getState().expandedAlbumIds}
                onSelectAlbum={handleSelectAlbum}
                onRenameAlbum={handleRenameAlbum}
                onDeleteAlbum={handleDeleteAlbum}
                onDrop={handleDrop}
                onToggleExpand={(albumId) => useAppStore.getState().toggleAlbumExpansion(albumId)}
              />
            </div>
          </>
        )}
      </aside>

      {/* Main Content */}
      <div className="flex-1 flex flex-col">
        <header 
          className="bg-gray-800 border-b border-gray-700 px-6 py-3 sticky top-0 z-10"
          onContextMenu={(e) => e.preventDefault()}
        >
          <div className="flex items-center justify-between gap-4">
            {/* Left side: Back button (if in album), Date Filters, Search, and Icon Filters */}
            <div className="flex items-center gap-3 flex-1 min-w-0">
              {selectedAlbum && (
                <button
                  onClick={() => handleSelectAlbum(null)}
                  className="p-1.5 hover:bg-gray-700 rounded transition-colors flex-shrink-0"
                  aria-label="Back to all photos"
                  title="Back to all photos"
                >
                  <ChevronLeft className="w-5 h-5" />
                </button>
              )}
              
              {/* Date Filter - Calendar Icon with Dropdown */}
              <div className="relative flex-shrink-0">
                <button
                  onClick={() => setShowDateFilter(!showDateFilter)}
                  className={`p-2 hover:bg-gray-700 rounded-lg transition-colors relative ${
                    yearFilter || monthFilter ? 'text-white' : 'text-gray-400 hover:text-white'
                  }`}
                  title="Filter by date"
                  aria-label="Filter by date"
                >
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
                  </svg>
                  {(yearFilter || monthFilter) && (
                    <span className="absolute top-1 right-1 w-2 h-2 bg-white rounded-full" />
                  )}
                </button>
                {showDateFilter && (
                  <>
                    <div 
                      className="fixed inset-0 z-40" 
                      onClick={() => setShowDateFilter(false)}
                    />
                    <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 min-w-[280px] z-50">
                      <h3 className="text-sm font-semibold text-white mb-3">Filter by Date</h3>
                      
                      <div className="space-y-3">
                        <div>
                          <label className="text-xs text-gray-400 mb-1.5 block">Year</label>
                          <select
                            value={yearFilter || ''}
                            onChange={(e) => {
                              const newYear = e.target.value ? parseInt(e.target.value) : null;
                              handleFilterChange(newYear, null);
                            }}
                            className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg text-sm border border-gray-600 focus:outline-none focus:ring-2 focus:ring-white/20"
                          >
                            <option value="">All years</option>
                            {Array.from(new Set(photos.map(p => p.year).filter(Boolean)))
                              .sort((a, b) => (b as number) - (a as number))
                              .map(year => (
                                <option key={year} value={year}>
                                  {year}
                                </option>
                              ))}
                          </select>
                        </div>

                        {yearFilter && (
                          <div>
                            <label className="text-xs text-gray-400 mb-1.5 block">Month</label>
                            <select
                              value={monthFilter || ''}
                              onChange={(e) => {
                                const newMonth = e.target.value ? parseInt(e.target.value) : null;
                                handleFilterChange(yearFilter, newMonth);
                              }}
                              className="w-full bg-gray-700 text-white px-3 py-2 rounded-lg text-sm border border-gray-600 focus:outline-none focus:ring-2 focus:ring-white/20"
                            >
                              <option value="">All months</option>
                              {Array.from(new Set(
                                photos
                                  .filter(p => p.year === yearFilter && p.month)
                                  .map(p => p.month)
                              ))
                                .sort((a, b) => (a as number) - (b as number))
                                .map(month => (
                                  <option key={month} value={month}>
                                    {['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'][(month as number) - 1]}
                                  </option>
                                ))}
                            </select>
                          </div>
                        )}
                        
                        {(yearFilter || monthFilter) && (
                          <button
                            onClick={() => {
                              handleFilterChange(null, null);
                              setShowDateFilter(false);
                            }}
                            className="w-full px-3 py-2 bg-gray-700 hover:bg-gray-600 text-white text-sm rounded-lg transition-colors"
                          >
                            Clear Date Filter
                          </button>
                        )}
                      </div>
                    </div>
                  </>
                )}
              </div>
              
              {/* Search Bar with photo count */}
              <div className="w-64 flex-shrink-0">
                <SearchBar 
                  onSearch={setSearchQuery} 
                  photoCount={displayCount}
                  totalCount={totalCount}
                />
              </div>
              
              {/* Icon Filters Group */}
              <div className="flex items-center gap-1 flex-shrink-0">
                {/* Color Filter */}
                <ColorFilter
                  selectedColor={colorFilter}
                  threshold={colorThreshold}
                  onColorSelect={setColorFilter}
                  hasColorData={!colorExtractionStatus?.isRunning}
                />
                
                {/* Location Filter */}
                <LocationFilter
                  selectedCountry={countryFilter}
                  onCountrySelect={setCountryFilter}
                  photos={photos}
                />
                
                {/* Person Filter - disabled, feature not ready
                <PersonFilter
                  selectedPeople={personFilter}
                  onPeopleSelect={setPersonFilter}
                />
                */}
                
                {/* Activity Filter - disabled, replaced with manual tagging in viewer
                <ActivityFilter
                  selectedActivities={activityFilter}
                  onSelectionChange={setActivityFilter}
                  onApplyFilter={setActivityFilter}
                />
                */}
                
                {/* Aspect Ratio Filter */}
                <AspectRatioFilter
                  selectedRatio={aspectRatioFilter}
                  onRatioSelect={setAspectRatioFilter}
                />
                
                {/* Rating Filter */}
                <RatingFilter
                  selectedFilter={ratingFilter}
                  onFilterChange={setRatingFilter}
                />
                
                {/* Filter Presets Button */}
                <div className="relative">
                  <button
                    onClick={() => setShowPresets(!showPresets)}
                    className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
                    title="Filter presets"
                    aria-label="Filter presets"
                  >
                    <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293-.707L3.293 7.293A1 1 0 013 6.586V4z" />
                    </svg>
                  </button>
                  {showPresets && (
                    <>
                      <div 
                        className="fixed inset-0 z-40" 
                        onClick={() => setShowPresets(false)}
                      />
                      <FilterPresets 
                        presets={filterPresets} 
                        onClose={() => setShowPresets(false)}
                      />
                    </>
                  )}
                </div>
                
                {/* Clear filters button */}
                {(yearFilter || monthFilter || colorFilter || countryFilter || personFilter.length > 0 || aspectRatioFilter) && (
                  <button
                    onClick={() => {
                      handleFilterChange(null, null);
                      setColorFilter(null, 70);
                      setCountryFilter(null);
                      setPersonFilter([]);
                      setAspectRatioFilter(null);
                    }}
                    className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
                    aria-label="Clear filters"
                    title="Clear filters"
                  >
                    <X className="w-5 h-5" />
                  </button>
                )}
              </div>
              
              {/* Color extraction progress indicator */}
              {colorExtractionStatus?.isRunning && (
                <div className="flex items-center gap-2 text-xs text-gray-400 flex-shrink-0">
                  <div className="w-2 h-2 bg-blue-500 rounded-full animate-pulse" />
                  <span>
                    Extracting colors: {colorExtractionStatus.completed}/{colorExtractionStatus.total}
                  </span>
                  {colorExtractionStatus.isPaused && (
                    <span className="text-yellow-500">(Paused)</span>
                  )}
                </div>
              )}
            </div>

            {/* Right side: Multi-select, Layout Toggle, Settings and Change Folder */}
            <div className="flex items-center gap-2 flex-shrink-0">
              <button
                onClick={() => {
                  setMultiSelectMode(!multiSelectMode);
                  if (multiSelectMode) {
                    clearSelection();
                  }
                }}
                className={`rounded-lg transition-colors text-sm font-medium ${
                  multiSelectMode
                    ? 'bg-white/90 hover:bg-white text-black'
                    : 'bg-gray-700 hover:bg-gray-600 text-white'
                }`}
                title={multiSelectMode ? 'Exit selection mode' : 'Select multiple photos'}
              >
                {/* Show icon only on small screens, text on larger screens */}
                <span className="hidden lg:block px-4 py-2">
                  {multiSelectMode ? 'Cancel' : 'Select'}
                </span>
                <span className="lg:hidden p-2 flex items-center justify-center">
                  {multiSelectMode ? <X className="w-5 h-5" /> : <CheckSquare className="w-5 h-5" />}
                </span>
              </button>
              <button
                onClick={() => {
                  const newLayout = settings.gallery_layout === 'grid' ? 'masonry' : 'grid';
                  updateSettings({ gallery_layout: newLayout });
                }}
                className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
                aria-label={`Switch to ${settings.gallery_layout === 'grid' ? 'masonry' : 'grid'} layout`}
                title={`Switch to ${settings.gallery_layout === 'grid' ? 'masonry' : 'grid'} layout`}
              >
                {settings.gallery_layout === 'grid' ? (
                  <LayoutGrid className="w-5 h-5" />
                ) : (
                  <Grid3x3 className="w-5 h-5" />
                )}
              </button>
              {/* AI Feature Toggles */}
              <AIToggleButtons />
              
              {/* Extension Toolbar Button */}
              <ExtensionToolbarButton
                context="gallery"
                selectedPhotos={Array.from(selectedPhotoPaths)}
              />
              
              {/* Cloud Backup button - temporarily disabled
              <button
                onClick={async () => {
                  try {
                    const { invoke } = await import('@tauri-apps/api/core');
                    await invoke('open_backup_window');
                  } catch (error) {
                    console.error('Failed to open backup window:', error);
                  }
                }}
                className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
                aria-label="Cloud Backup"
                title="Cloud Backup"
              >
                <Cloud className="w-5 h-5" />
              </button>
              */}
              
              {/* PERFORMANCE MONITORS TEMPORARILY DISABLED */}
              {/* <div className="hidden lg:flex items-center gap-3">
                <SimplePerfMonitor label="Gallery" />
                <div className="w-px h-4 bg-gray-600" />
                <SimplePerfMonitor label="Scroll" />
                <div className="w-px h-4 bg-gray-600" />
                <SimplePerfMonitor label="Viewer" />
              </div> */}
              
              {/* Development Mode Status (Development Only) */}
              {import.meta.env.DEV && (
                <>
                  <div className="w-px h-4 bg-gray-600" />
                  <div className="relative">
                    <Suspense fallback={<div className="w-12 h-6 bg-gray-700 rounded animate-pulse" />}>
                      {React.createElement(
                        React.lazy(() => import('./DevModeStatus').then(m => ({ default: m.DevModeStatus }))),
                        { className: 'relative' }
                      )}
                    </Suspense>
                  </div>
                </>
              )}
              
              <button
                onClick={() => setShowSettings(true)}
                className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
                aria-label="Settings"
                title="Settings"
              >
                <SettingsIcon className="w-5 h-5" />
              </button>
              <button
                onClick={handleChangeFolder}
                disabled={loading}
                className="flex items-center gap-2 bg-gray-700 hover:bg-gray-600 disabled:bg-gray-800 disabled:cursor-not-allowed text-white px-4 py-2 rounded-lg transition-colors text-sm"
              >
                <FolderOpen className="w-4 h-4" />
                Import
              </button>
            </div>
          </div>

          {/* Filter Chips Row */}
          {activeFilterChips.length > 0 && (
            <div className="mt-3 pt-3 border-t border-gray-700">
              <FilterChips 
                filters={activeFilterChips}
                onClearAll={() => {
                  setFilters(null, null);
                  setColorFilter(null, 70);
                  setCountryFilter(null);
                  setPersonFilter([]);
                  setAspectRatioFilter(null);
                  handleSelectAlbum(null);
                }}
              />
            </div>
          )}
        </header>

        <main className="flex-1 relative min-h-0">
          {settings.gallery_layout === 'masonry' ? (
            <JustifiedGalleryGrid
              photos={filteredPhotos}
              loading={loading}
              onPhotoClick={handlePhotoClick}
              onPhotoContextMenu={handlePhotoContextMenu}
              selectedPhotoPaths={selectedPhotoPaths}
              multiSelectMode={multiSelectMode}
              onToggleSelect={togglePhotoSelection}
              sidebarCollapsed={sidebarCollapsed}
              matchedTagsByPhoto={matchedTagsByPhoto}
            />
          ) : (
            <GalleryGrid
              photos={filteredPhotos}
              loading={loading}
              onPhotoClick={handlePhotoClick}
              onPhotoContextMenu={handlePhotoContextMenu}
              selectedPhotoPaths={selectedPhotoPaths}
              multiSelectMode={multiSelectMode}
              onToggleSelect={togglePhotoSelection}
              matchedTagsByPhoto={matchedTagsByPhoto}
            />
          )}
        </main>
      </div>

      {/* Context menu */}
      {contextMenu && (
        <PhotoContextMenu
          photo={contextMenu.photo}
          position={contextMenu.position}
          onClose={handleContextMenuClose}
          onDelete={handleDeletePhoto}
          onAddToAlbum={handleAddToAlbum}
          onShowInfo={handleShowInfo}
          onShowInFolder={handleShowInFolder}
          onPrint={handlePrintPhoto}
          onShare={handleSharePhoto}
          onRemoveFromAlbum={handleRemoveFromAlbum}
          onEditTags={handleEditTags}
          isInAlbumView={selectedAlbumId !== null}
          selectedPhotoCount={multiSelectMode ? selectedPhotoPaths.size : 0}
        />
      )}

      {/* Album picker dialog */}
      {albumPickerPhoto && (
        <AlbumPickerDialog
          albums={albums}
          onSelect={handleAlbumPickerSelect}
          onCreateNew={handleAlbumPickerCreateNew}
          onClose={() => setAlbumPickerPhoto(null)}
        />
      )}

      {/* Batch album picker dialog */}
      {showBatchAlbumPicker && (
        <AlbumPickerDialog
          albums={albums}
          onSelect={handleBatchAlbumSelect}
          onCreateNew={handleBatchAlbumCreateNew}
          onClose={() => setShowBatchAlbumPicker(false)}
        />
      )}

      {/* Tag editor dialog */}
      {showTagEditor && tagEditorPhotos.length > 0 && (
        <TagEditorDialog
          isOpen={showTagEditor}
          onClose={() => {
            setShowTagEditor(false);
            setTagEditorPhotos([]);
          }}
          onSave={handleSaveTags}
          currentTags={tagEditorPhotos[0]?.tags || []}
          photoName={tagEditorPhotos.length === 1 ? tagEditorPhotos[0].path.split(/[\\/]/).pop() : undefined}
          photoCount={tagEditorPhotos.length}
        />
      )}

      {/* Batch operations toolbar */}
      <BatchOperationsToolbar
        selectedCount={selectedPhotoPaths.size}
        onDelete={handleBatchDelete}
        onAddToAlbum={handleBatchAddToAlbum}
        onClearSelection={clearSelection}
        onSelectAll={() => selectAllPhotos(filteredPhotos.map(p => p.path))}
      />

      {/* Fullscreen viewer */}
      {currentPhotoIndex !== null && filteredPhotos[currentPhotoIndex] && (
        <FullscreenViewer
          photo={filteredPhotos[currentPhotoIndex]}
          photos={filteredPhotos}
          currentIndex={currentPhotoIndex}
          totalPhotos={filteredPhotos.length}
          onClose={handleCloseViewer}
          onNext={handleNext}
          onPrevious={handlePrevious}
          onSelectPhoto={setCurrentPhotoIndex}
          onPhotoAdded={handlePhotoAdded}
          albums={albums}
          onAlbumsChanged={loadAlbums}
          onDeletePhoto={handleDeletePhoto}
          onTagClick={handleTagClick}
          slideshowSpeed={settings.slideshow_speed}
        />
      )}

      {/* Thumbnail generation progress */}
      <ThumbnailProgressBar 
        progress={thumbnailProgress}
        onClose={() => setThumbnailProgress(null)}
      />

      {/* Album operation toast notification */}
      {albumToast && (
        <div className={`fixed bottom-4 right-4 bg-gray-800/95 backdrop-blur-sm border rounded-lg px-4 py-3 shadow-xl z-50 transition-all duration-200 ${
          albumToast.type === 'success' ? 'border-green-500/50' : 
          albumToast.type === 'error' ? 'border-red-500/50' : 
          'border-blue-500/50'
        }`}>
          <div className="flex items-center gap-3">
            <div className={`w-2 h-2 rounded-full ${
              albumToast.type === 'success' ? 'bg-green-500' : 
              albumToast.type === 'error' ? 'bg-red-500' : 
              'bg-blue-500 animate-pulse'
            }`} />
            <span className="text-sm text-white">{albumToast.message}</span>
          </div>
        </div>
      )}

      {/* Simple toast notification for thumbnail generation */}
      {showThumbnailToast && (
        <div className="fixed bottom-20 right-4 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg px-4 py-3 shadow-xl z-50">
          <div className="flex items-center gap-3">
            <div className="w-2 h-2 bg-blue-500 rounded-full animate-pulse" />
            <span className="text-sm text-white">Generating thumbnails in background...</span>
          </div>
        </div>
      )}

      {/* Simple toast notification for color extraction */}
      {showColorExtractionToast && (
        <div className="fixed bottom-36 right-4 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg px-4 py-3 shadow-xl z-50">
          <div className="flex items-center gap-3">
            <div className="w-2 h-2 bg-purple-500 rounded-full animate-pulse" />
            <div>
              <div className="text-sm text-white font-medium">Extracting colors...</div>
              <div className="text-xs text-gray-400">Check back in a few minutes</div>
            </div>
          </div>
        </div>
      )}

      {/* Settings dialog */}
      {showSettings && <Settings onClose={() => setShowSettings(false)} />}
    </div>
  );
};
