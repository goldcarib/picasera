import React, { useEffect, useCallback, useState, useRef } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { loadImageWithFsPlugin, loadThumbnailWithFsPlugin } from '../../utils/imageLoader';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { memoryManager } from '../../utils/memoryManager';
import { useDevPerformance, useDevAsyncPerformance } from '../../hooks/useDevPerformance';
import { X, ChevronLeft, ChevronRight, Info, RotateCw, ZoomIn, ZoomOut, Maximize2, Minimize2, Crop, Sliders, Play, Pause, HelpCircle, Maximize, FolderOpen, Trash2, FolderPlus, Printer, Share2 } from 'lucide-react';
import { Photo, /* Face, Person, */ Album } from '../../types';
import { ExifPanel } from './ExifPanel';
import { CropOverlay } from './CropOverlay';
import { FilterPanel } from './FilterPanel';
import { Filmstrip } from './Filmstrip';
// DISABLED FOR PERFORMANCE: Face detection and object detection temporarily disabled
// import { FaceTagging } from './FaceTagging';
// import { ObjectOverlay } from './ObjectOverlay';
// import { ActivitySuggestions } from './ActivitySuggestions';
// import { ManualObjectTagging } from './ManualObjectTagging';
import { ColorGradingPanel } from '../color-grading/ColorGradingPanel';
import { AlbumPickerDialog } from '../albums/AlbumPickerDialog';
import { Toast } from '../Toast';
import { ExtensionToolbarButton } from '../extensions/ExtensionToolbarButton';
import { useTauri } from '../../hooks';
// DISABLED: Advanced image preloading disabled due to memory issues
// import { useImagePreloader } from '../../hooks/useImagePreloader';
import { VIEWER_Z_INDEX } from './zIndexConstants';
import { StarRating } from '../rating/StarRating';

interface FullscreenViewerProps {
  photo: Photo;
  photos: Photo[];
  currentIndex: number;
  totalPhotos: number;
  onClose: () => void;
  onNext: () => void;
  onPrevious: () => void;
  onSelectPhoto?: (index: number) => void;
  onPhotoAdded?: (photo: Photo) => void;
  albums?: Album[];
  onAlbumsChanged?: () => void;
  onDeletePhoto?: (photo: Photo) => void;
  onTagClick?: (tagName: string) => void;
  slideshowSpeed?: 'slow' | 'normal' | 'fast';
}

interface ZoomState {
  level: number;           // Current zoom level (0.25 to 5.0)
  centerX: number;         // Zoom center X in image coordinates
  centerY: number;         // Zoom center Y in image coordinates
  fitToScreen: boolean;    // Whether in fit-to-screen mode
  animating: boolean;      // Whether zoom animation is in progress
}

interface PanState {
  offsetX: number;         // Pan offset X in pixels
  offsetY: number;         // Pan offset Y in pixels
  dragging: boolean;       // Whether user is currently dragging
  dragStartX: number;      // Drag start position X
  dragStartY: number;      // Drag start position Y
}

const ZOOM_CONFIG = {
  minZoom: 0.25,
  maxZoom: 5.0,
  zoomStep: 0.25,
  animationDuration: 250, // milliseconds
};

export const FullscreenViewer: React.FC<FullscreenViewerProps> = ({
  photo,
  photos,
  currentIndex,
  totalPhotos,
  onClose,
  onNext,
  onPrevious,
  onSelectPhoto,
  onPhotoAdded,
  albums = [],
  onAlbumsChanged,
  onDeletePhoto,
  onTagClick,
  slideshowSpeed: slideshowSpeedSetting = 'normal',
}) => {
  // DEVELOPMENT MODE PERFORMANCE MONITORING
  const { startRender, endRender, logSummary, isPerformant } = useDevPerformance('FullscreenViewer', {
    enableLogging: import.meta.env.DEV,
    logThreshold: 16, // Log renders slower than 16ms (60fps)
    sampleRate: 3, // Sample every 3rd render to reduce overhead
  });
  
  const { startOperation, endOperation } = useDevAsyncPerformance('FullscreenViewer-Operations');
  
  // Minimal performance tracking object to maintain compatibility
  const viewerPerformance = {
    startOpeningTracking: () => startOperation(),
    completeOpeningTracking: () => endOperation(),
    startNavigationTracking: () => startOperation(),
    completeNavigationTracking: () => endOperation(),
    getPreloadedImage: () => null,
    clearPreloadCache: () => {},
    getOptimizedConfig: {},
    isPerformanceOptimal: true,
    metrics: {
      openingTime: 0,
      navigationTime: 0,
      imageLoadTime: 0,
      totalPhotos: photos.length,
      isOptimal: true,
      lastOpenTime: 0,
      averageOpenTime: 0,
      openCount: 0,
    }
  };
  
  // Performance timing: Component mount
  const mountTime = useRef(performance.now());
  const clickTime = (window as any).__photoClickTime || mountTime.current;
  const hasLoggedMount = useRef(false);
  
  if (!hasLoggedMount.current) {
    const timeSinceClick = mountTime.current - clickTime;
    console.log('🎬 [PERF] FullscreenViewer mounted:', timeSinceClick.toFixed(2), 'ms after click');
    hasLoggedMount.current = true;
    
    // Start performance tracking - DISABLED
    // viewerPerformance.startOpeningTracking();
  }
  
  // Use thumbnail for instant display (thumbnails are small and fast)
  const [imageUrl, setImageUrl] = useState<string>('');
  const [isLoading, setIsLoading] = useState(true);
  
  const filename = photo.path.split(/[\\/]/).pop() || '';
  const [showExif, setShowExif] = useState(false);
  const [rotating, setRotating] = useState(false);
  const [rotationAngle, setRotationAngle] = useState(0); // 0, 90, 180, 270
  const [cropMode, setCropMode] = useState(false);
  const [filterMode, setFilterMode] = useState(false);
  const [colorGradingMode, setColorGradingMode] = useState(false);
  const [processing, setProcessing] = useState(false);
  const [filterPreview, setFilterPreview] = useState({ brightness: 0, contrast: 0, saturation: 0 });
  
  // Context menu state
  const [contextMenu, setContextMenu] = useState<{ x: number; y: number } | null>(null);
  
  // Album picker state
  const [showAlbumPicker, setShowAlbumPicker] = useState(false);
  
  // Toast state
  const [toast, setToast] = useState<{ message: string; type: 'success' | 'error' } | null>(null);
  
  // DISABLED FOR PERFORMANCE: Face detection and object detection temporarily disabled
  // These are set to constant false to disable the features without removing all the code
  const faceTaggingMode = false;
  const setFaceTaggingMode = (_value?: any) => {}; // No-op - accepts any args
  // @ts-ignore - Unused but needed for disabled features
  const faces: any[] = [];
  // @ts-ignore - Unused but needed for disabled features
  const setFaces = () => {}; // No-op
  // @ts-ignore - Unused but needed for disabled features
  const people: any[] = [];
  // @ts-ignore - Unused but needed for disabled features
  const setPeople = () => {}; // No-op
  // @ts-ignore - Unused but needed for disabled features
  const showObjectOverlay = false;
  // @ts-ignore - Unused but needed for disabled features
  const setShowObjectOverlay = (_value?: any) => {}; // No-op - accepts any args
  const manualTaggingMode = false;
  // @ts-ignore - Unused but needed for disabled features
  const setManualTaggingMode = () => {}; // No-op
  // @ts-ignore - Unused but needed for disabled features
  const showActivityPanel = false;
  // @ts-ignore - Unused but needed for disabled features
  const setShowActivityPanel = (_value?: any) => {}; // No-op - accepts any args
  
  // Slideshow state
  const [slideshowActive, setSlideshowActive] = useState(false);
  const slideshowTimerRef = useRef<number | null>(null);
  
  // Convert slideshow speed setting to milliseconds
  const slideshowSpeed = slideshowSpeedSetting === 'slow' ? 5000 : slideshowSpeedSetting === 'fast' ? 2000 : 3000;
  
  // True fullscreen state
  const [isFullscreen, setIsFullscreen] = useState(false);
  
  // Crossfade state for smooth transitions
  const [previousPhoto, setPreviousPhoto] = useState<Photo | null>(null);
  const [previousImageUrl, setPreviousImageUrl] = useState<string>('');
  const [isTransitioning, setIsTransitioning] = useState(false);
  const [showPreviousImage, setShowPreviousImage] = useState(true);
  
  // Auto-hide header/footer state
  const [showUI, setShowUI] = useState(true);
  const [showKeyboardHints, setShowKeyboardHints] = useState(false);
  const [showLeftNav, setShowLeftNav] = useState(false);
  const [showRightNav, setShowRightNav] = useState(false);
  const hideTimerRef = useRef<number | null>(null);
  
  // Entrance animation state
  const [isEntering, setIsEntering] = useState(true);
  
  // Enhanced zoom state
  const [zoomState, setZoomState] = useState<ZoomState>({
    level: 0.75,
    centerX: 0.5,
    centerY: 0.5,
    fitToScreen: true,
    animating: false,
  });
  
  // Enhanced pan state
  const [panState, setPanState] = useState<PanState>({
    offsetX: 0,
    offsetY: 0,
    dragging: false,
    dragStartX: 0,
    dragStartY: 0,
  });
  
  const containerRef = useRef<HTMLDivElement>(null);
  const imageRef = useRef<HTMLImageElement>(null);
  const animationFrameRef = useRef<number | null>(null);
  
  const { rotateImage, cropImage, applyFilters, indexSinglePhoto, showInFolder, addPhotoToAlbum, createAlbum, printPhoto, sharePhoto, setPhotoRating } = useTauri();
  // DISABLED: Advanced image preloading disabled due to memory issues
  // const { preloadAround } = useImagePreloader();

  // Optimized navigation handlers (performance tracking disabled)
  const handleOptimizedNext = useCallback(() => {
    if (processing) return;
    // viewerPerformance.startNavigationTracking(); // DISABLED
    onNext();
  }, [processing, onNext]);

  const handleOptimizedPrevious = useCallback(() => {
    if (processing) return;
    // viewerPerformance.startNavigationTracking(); // DISABLED
    onPrevious();
  }, [processing, onPrevious]);



  // Helper to add edited photo to index and notify parent
  const addEditedPhotoToIndex = async (newPhotoPath: string) => {
    try {
      // Index the new photo
      const newPhoto = await indexSinglePhoto(newPhotoPath);
      
      // Notify parent component to add to store
      if (onPhotoAdded) {
        onPhotoAdded(newPhoto);
      }
      
      return newPhoto;
    } catch (error) {
      console.error('Failed to index new photo:', error);
      throw error;
    }
  };

  // Smooth zoom animation with cubic easing
  const animateZoom = useCallback((
    fromLevel: number,
    toLevel: number,
    duration: number = ZOOM_CONFIG.animationDuration
  ) => {
    // Cancel any existing animation
    if (animationFrameRef.current) {
      cancelAnimationFrame(animationFrameRef.current);
    }

    const startTime = performance.now();
    
    const animate = (currentTime: number) => {
      const elapsed = currentTime - startTime;
      const progress = Math.min(elapsed / duration, 1);
      
      // Cubic ease-out easing function
      const eased = 1 - Math.pow(1 - progress, 3);
      
      const currentLevel = fromLevel + (toLevel - fromLevel) * eased;
      
      setZoomState(prev => ({
        ...prev,
        level: currentLevel,
        animating: progress < 1,
      }));
      
      if (progress < 1) {
        animationFrameRef.current = requestAnimationFrame(animate);
      } else {
        animationFrameRef.current = null;
      }
    };
    
    animationFrameRef.current = requestAnimationFrame(animate);
  }, []);

  // Cleanup animation and memory on unmount
  useEffect(() => {
    return () => {
      if (animationFrameRef.current) {
        cancelAnimationFrame(animationFrameRef.current);
      }
      
      // Clean up memory when viewer closes
      if (photo) {
        memoryManager.removeImage(photo.path);
        memoryManager.removeImage(`${photo.path}_thumbnail`);
      }
    };
  }, [photo]);

  // Reset zoom and pan when photo changes, with crossfade transition
  useEffect(() => {
    // If we have a previous photo, start crossfade
    if (previousPhoto && previousPhoto.path !== photo.path) {
      // Mark previous photo as no longer visible for memory cleanup
      memoryManager.markImageInvisible(previousPhoto.path);
      memoryManager.markImageInvisible(`${previousPhoto.path}_thumbnail`);
      
      setIsTransitioning(true);
      setShowPreviousImage(true);
      
      // Trigger fade out of previous image
      requestAnimationFrame(() => {
        setShowPreviousImage(false);
      });
      
      // End transition after animation completes (300ms for snappy feel)
      const transitionTimer = setTimeout(() => {
        setIsTransitioning(false);
        setPreviousPhoto(photo);
      }, 300);
      
      return () => clearTimeout(transitionTimer);
    } else {
      // First photo or same photo
      setPreviousPhoto(photo);
      setIsTransitioning(false);
    }
    
    // Cancel any ongoing animation
    if (animationFrameRef.current) {
      cancelAnimationFrame(animationFrameRef.current);
      animationFrameRef.current = null;
    }
    
    setZoomState({
      level: 0.75,
      centerX: 0.5,
      centerY: 0.5,
      fitToScreen: true,
      animating: false,
    });
    setPanState({
      offsetX: 0,
      offsetY: 0,
      dragging: false,
      dragStartX: 0,
      dragStartY: 0,
    });
    setRotationAngle(0); // Reset rotation when photo changes
  }, [photo.path]);

  const handleRotate = () => {
    if (processing) return;
    // Increment rotation by 90 degrees (0 -> 90 -> 180 -> 270 -> 0)
    setRotationAngle((prev) => (prev + 90) % 360);
  };

  const handleSaveRotation = async () => {
    if (rotating || processing || rotationAngle === 0) return;
    
    try {
      setRotating(true);
      setProcessing(true);
      const newPath = await rotateImage(photo.path, rotationAngle);
      console.log('Image rotated, saved to:', newPath);
      
      // Add to index
      await addEditedPhotoToIndex(newPath);
      
      const filename = newPath.split(/[\\/]/).pop();
      alert(`✓ Image rotated and saved as:\n${filename}\n\nThe new image has been added to your library.`);
      
      // Reset rotation angle
      setRotationAngle(0);
    } catch (error) {
      console.error('Failed to rotate image:', error);
      alert(`Failed to rotate image: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setRotating(false);
      setProcessing(false);
    }
  };

  const handleCancelRotation = () => {
    setRotationAngle(0);
  };

  const handleCropConfirm = async (x: number, y: number, width: number, height: number) => {
    if (processing) return;
    
    try {
      setProcessing(true);
      setCropMode(false);
      const newPath = await cropImage(photo.path, x, y, width, height);
      console.log('Image cropped, saved to:', newPath);
      
      // Add to index
      await addEditedPhotoToIndex(newPath);
      
      const filename = newPath.split(/[\\/]/).pop();
      alert(`✓ Image cropped and saved as:\n${filename}\n\nThe new image has been added to your library.`);
    } catch (error) {
      console.error('Failed to crop image:', error);
      alert(`Failed to crop image: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setProcessing(false);
    }
  };

  const handleCropCancel = () => {
    setCropMode(false);
  };

  const handleFilterChange = (brightness: number, contrast: number, saturation: number) => {
    setFilterPreview({ brightness, contrast, saturation });
  };

  const handleFilterApply = async (brightness: number, contrast: number, saturation: number) => {
    if (processing) return;
    
    try {
      setProcessing(true);
      setFilterMode(false);
      setFilterPreview({ brightness: 0, contrast: 0, saturation: 0 });
      const newPath = await applyFilters(photo.path, brightness, contrast, saturation);
      console.log('Filters applied, saved to:', newPath);
      
      // Add to index
      await addEditedPhotoToIndex(newPath);
      
      const filename = newPath.split(/[\\/]/).pop();
      alert(`✓ Filters applied and saved as:\n${filename}\n\nThe new image has been added to your library.`);
    } catch (error) {
      console.error('Failed to apply filters:', error);
      alert(`Failed to apply filters: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setProcessing(false);
    }
  };

  const handleFilterCancel = () => {
    setFilterMode(false);
    setFilterPreview({ brightness: 0, contrast: 0, saturation: 0 });
  };

  const handleRatingChange = async (rating: number) => {
    if (!photo) return;
    
    try {
      await setPhotoRating(photo.path, rating);
      // Update the photo object locally (mutate directly since it's passed by reference)
      photo.rating = rating;
      // Trigger a re-render by calling onPhotoAdded (which updates the store)
      if (onPhotoAdded) {
        onPhotoAdded({ ...photo, rating });
      }
    } catch (error) {
      console.error('Failed to set photo rating:', error);
    }
  };

  const enterCropMode = () => {
    if (processing) return;
    setCropMode(true);
    setFilterMode(false);
    setShowExif(false);
  };

  const enterFilterMode = () => {
    if (processing) return;
    setFilterMode(true);
    setCropMode(false);
    setShowExif(false);
    setFaceTaggingMode(false);
  };

  const toggleFaceTagging = async () => {
    if (processing) return;
    
    const newMode = !faceTaggingMode;
    setFaceTaggingMode(newMode);
    
    if (newMode) {
      // Entering face tagging mode
      setCropMode(false);
      setFilterMode(false);
      setShowExif(false);
      
      // Load faces for this photo and all people
      await loadFacesForPhoto();
    }
  };

  // DISABLED FOR PERFORMANCE: Face loading functions
  // @ts-ignore - Unused but needed for disabled features
  const loadFacesForPhoto = async () => {
    // No-op - face detection disabled
  };

  // @ts-ignore - Unused but needed for disabled features
  const handleFaceTagged = async () => {
    // No-op - face detection disabled
  };

  // @ts-ignore - Unused but needed for disabled features
  const handleFaceUntagged = async () => {
    // No-op - face detection disabled
  };

  const toggleSlideshow = () => {
    setSlideshowActive(prev => !prev);
  };

  // Toggle true fullscreen mode
  const toggleFullscreen = async () => {
    try {
      const appWindow = getCurrentWindow();
      console.log('Window label:', appWindow.label);
      
      const currentFullscreen = await appWindow.isFullscreen();
      console.log('Current fullscreen state:', currentFullscreen);
      
      const targetState = !currentFullscreen;
      console.log('Attempting to set fullscreen to:', targetState);
      
      await appWindow.setFullscreen(targetState);
      console.log('setFullscreen() call completed');
      
      // Verify the state changed
      const newState = await appWindow.isFullscreen();
      console.log('New fullscreen state after toggle:', newState);
      
      setIsFullscreen(newState);
      console.log('Fullscreen toggled successfully. UI state updated to:', newState);
      
      if (newState !== targetState) {
        console.warn('Warning: Fullscreen state mismatch. Expected:', targetState, 'Got:', newState);
      }
    } catch (error) {
      console.error('Failed to toggle fullscreen:', error);
      console.error('Error details:', {
        name: error instanceof Error ? error.name : 'Unknown',
        message: error instanceof Error ? error.message : String(error),
        stack: error instanceof Error ? error.stack : undefined
      });
      alert(`Failed to toggle fullscreen: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  // Check fullscreen state on mount and set up listener
  useEffect(() => {
    // Defer fullscreen check to not block initial render
    const timer = setTimeout(async () => {
      try {
        const appWindow = getCurrentWindow();
        const fullscreen = await appWindow.isFullscreen();
        setIsFullscreen(fullscreen);
      } catch (error) {
        console.error('Failed to check fullscreen state:', error);
      }
    }, 0);  // Run after render
    
    return () => clearTimeout(timer);
  }, []);

  // Exit fullscreen when viewer closes
  useEffect(() => {
    return () => {
      const exitFullscreen = async () => {
        try {
          const appWindow = getCurrentWindow();
          const currentFullscreen = await appWindow.isFullscreen();
          if (currentFullscreen) {
            await appWindow.setFullscreen(false);
          }
        } catch (error) {
          console.error('Failed to exit fullscreen:', error);
        }
      };
      exitFullscreen();
    };
  }, []);

  // Auto-hide UI after 3 seconds of inactivity
  const resetHideTimer = useCallback(() => {
    setShowUI(true);
    
    if (hideTimerRef.current) {
      clearTimeout(hideTimerRef.current);
    }
    
    // Don't auto-hide if in edit mode or slideshow is active
    if (cropMode || filterMode || showExif || slideshowActive || faceTaggingMode) return;
    
    hideTimerRef.current = window.setTimeout(() => {
      setShowUI(false);
    }, 3000);
  }, [cropMode, filterMode, showExif, slideshowActive, faceTaggingMode]);

  // Track mouse movement to show/hide UI and navigation arrows
  useEffect(() => {
    const handleMouseMove = (e: MouseEvent) => {
      resetHideTimer();
      
      // Show navigation arrows when mouse is near edges (within 150px)
      const edgeThreshold = 150;
      const windowWidth = window.innerWidth;
      
      setShowLeftNav(e.clientX < edgeThreshold);
      setShowRightNav(e.clientX > windowWidth - edgeThreshold);
    };

    window.addEventListener('mousemove', handleMouseMove);
    resetHideTimer(); // Initial timer

    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      if (hideTimerRef.current) {
        clearTimeout(hideTimerRef.current);
      }
    };
  }, [resetHideTimer]);

  const handleZoomIn = () => {
    const newLevel = Math.min(zoomState.level + ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.maxZoom);
    if (newLevel !== zoomState.level) {
      setZoomState(prev => ({ ...prev, fitToScreen: false }));
      animateZoom(zoomState.level, newLevel);
      
      // If zooming from <= 1.0 to > 1.0, keep pan centered
      if (zoomState.level <= 1.0 && newLevel > 1.0) {
        setPanState({
          offsetX: 0,
          offsetY: 0,
          dragging: false,
          dragStartX: 0,
          dragStartY: 0,
        });
      }
    }
  };

  const handleZoomOut = () => {
    const newLevel = Math.max(zoomState.level - ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.minZoom);
    if (newLevel !== zoomState.level) {
      setZoomState(prev => ({ ...prev, fitToScreen: false }));
      animateZoom(zoomState.level, newLevel);
      
      // Reset pan when zooming out to keep image centered
      if (newLevel <= 1.0) {
        setPanState({
          offsetX: 0,
          offsetY: 0,
          dragging: false,
          dragStartX: 0,
          dragStartY: 0,
        });
      }
    }
  };

  const handleFitToScreen = () => {
    setZoomState({
      level: 0.75,
      centerX: 0.5,
      centerY: 0.5,
      fitToScreen: true,
      animating: false,
    });
    setPanState(prev => ({
      ...prev,
      offsetX: 0,
      offsetY: 0,
    }));
  };

  const handleActualSize = () => {
    setZoomState(prev => ({
      ...prev,
      level: 1,
      fitToScreen: false,
    }));
  };

  // Pan/drag handlers
  const handleMouseDown = (e: React.MouseEvent) => {
    // Only allow dragging when not in fit-to-screen mode and zoomed in
    if (zoomState.fitToScreen || zoomState.level <= 1.0) return;
    
    e.preventDefault();
    setPanState(prev => ({
      ...prev,
      dragging: true,
      dragStartX: e.clientX - prev.offsetX,
      dragStartY: e.clientY - prev.offsetY,
    }));
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (!panState.dragging) return;
    
    e.preventDefault();
    setPanState(prev => ({
      ...prev,
      offsetX: e.clientX - prev.dragStartX,
      offsetY: e.clientY - prev.dragStartY,
    }));
  };

  const handleMouseUp = () => {
    setPanState(prev => ({ ...prev, dragging: false }));
  };

  const handleMouseLeave = () => {
    setPanState(prev => ({ ...prev, dragging: false }));
  };

  // Double-click zoom toggle
  const handleDoubleClick = useCallback((e: React.MouseEvent) => {
    if (zoomState.fitToScreen) {
      // Zoom to 100% centered on click position
      if (containerRef.current) {
        const rect = containerRef.current.getBoundingClientRect();
        const clickX = e.clientX - rect.left;
        const clickY = e.clientY - rect.top;
        
        const centerX = clickX / rect.width;
        const centerY = clickY / rect.height;
        
        setZoomState({
          level: 1,
          centerX,
          centerY,
          fitToScreen: false,
          animating: false,
        });
        
        // Center the click position
        setPanState(prev => ({
          ...prev,
          offsetX: rect.width / 2 - clickX,
          offsetY: rect.height / 2 - clickY,
        }));
      }
    } else {
      // Return to fit-to-screen
      handleFitToScreen();
    }
  }, [zoomState.fitToScreen]);

  // Mouse wheel zoom (centered on cursor)
  const handleWheel = useCallback((e: React.WheelEvent) => {
    e.preventDefault();
    
    // Calculate zoom direction
    const delta = -e.deltaY;
    if (Math.abs(delta) < 10) return; // Ignore very small scrolls
    
    const zoomIn = delta > 0;
    const newLevel = zoomIn
      ? Math.min(zoomState.level + ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.maxZoom)
      : Math.max(zoomState.level - ZOOM_CONFIG.zoomStep, ZOOM_CONFIG.minZoom);
    
    if (newLevel === zoomState.level) return; // Already at limit
    
    // Get cursor position relative to container
    if (containerRef.current) {
      const rect = containerRef.current.getBoundingClientRect();
      const cursorX = e.clientX - rect.left;
      const cursorY = e.clientY - rect.top;
      
      // Calculate cursor position as percentage of container
      const centerX = cursorX / rect.width;
      const centerY = cursorY / rect.height;
      
      // Update zoom state with cursor-centered zoom
      setZoomState(prev => ({
        ...prev,
        level: newLevel,
        centerX,
        centerY,
        fitToScreen: false,
        animating: false, // Instant zoom for wheel
      }));
      
      // Reset pan when zooming out to keep image centered
      if (newLevel <= 1.0) {
        setPanState({
          offsetX: 0,
          offsetY: 0,
          dragging: false,
          dragStartX: 0,
          dragStartY: 0,
        });
      } else {
        // Adjust pan to keep cursor position stable when zooming in
        const zoomRatio = newLevel / zoomState.level;
        setPanState(prev => ({
          ...prev,
          offsetX: cursorX - (cursorX - prev.offsetX) * zoomRatio,
          offsetY: cursorY - (cursorY - prev.offsetY) * zoomRatio,
        }));
      }
    }
  }, [zoomState.level]);

  // Keyboard navigation
  const handleKeyDown = useCallback(
    (e: KeyboardEvent) => {
      // Don't handle shortcuts when in edit mode
      if (cropMode || filterMode || colorGradingMode || faceTaggingMode || manualTaggingMode) return;
      
      switch (e.key) {
        case 'Escape':
          if (showExif) {
            setShowExif(false);
          } else if (faceTaggingMode) {
            setFaceTaggingMode(false);
          } else {
            onClose();
          }
          break;
        case 'ArrowLeft':
          handleOptimizedPrevious();
          break;
        case 'ArrowRight':
          handleOptimizedNext();
          break;
        case 'i':
        case 'I':
          if (!processing) setShowExif((prev) => !prev);
          break;
        case 'r':
        case 'R':
          if (!processing) handleRotate();
          break;
        case 'c':
        case 'C':
          if (!processing) enterCropMode();
          break;
        case 'f':
        case 'F':
          if (!processing) {
            // Check if Ctrl/Cmd is pressed for fullscreen, otherwise filter mode
            if (e.ctrlKey || e.metaKey) {
              e.preventDefault();
              toggleFullscreen();
            } else {
              enterFilterMode();
            }
          }
          break;
        case 'g':
        case 'G':
          if (!processing) setColorGradingMode(true);
          break;
        case 't':
        case 'T':
          if (!processing) toggleFaceTagging();
          break;
        case 'o':
        case 'O':
          // DISABLED: Object overlay feature disabled
          // if (!processing) setShowObjectOverlay((prev) => !prev);
          break;
        case 'a':
        case 'A':
          // DISABLED: Activity panel feature disabled
          // if (!processing) setShowActivityPanel((prev) => !prev);
          break;
        case 'F11':
          e.preventDefault();
          toggleFullscreen();
          break;
        case 's':
        case 'S':
        case ' ':
          if (!cropMode && !filterMode && !faceTaggingMode) {
            e.preventDefault();
            toggleSlideshow();
          }
          break;
        case '+':
        case '=':
          handleZoomIn();
          break;
        case '-':
        case '_':
          handleZoomOut();
          break;
        case '0':
          // If Ctrl/Cmd is pressed, it's a zoom command
          if (e.ctrlKey || e.metaKey) {
            handleFitToScreen();
          } else if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            // Otherwise it's a rating command (clear rating)
            e.preventDefault();
            handleRatingChange(0);
          }
          break;
        case '1':
          // If Ctrl/Cmd is pressed, it's a zoom command
          if (e.ctrlKey || e.metaKey) {
            handleActualSize();
          } else if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            // Otherwise it's a rating command
            e.preventDefault();
            handleRatingChange(1);
          }
          break;
        case '2':
          if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            e.preventDefault();
            handleRatingChange(2);
          }
          break;
        case '3':
          if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            e.preventDefault();
            handleRatingChange(3);
          }
          break;
        case '4':
          if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            e.preventDefault();
            handleRatingChange(4);
          }
          break;
        case '5':
          if (!cropMode && !filterMode && !faceTaggingMode && !processing) {
            e.preventDefault();
            handleRatingChange(5);
          }
          break;
      }
    },
    [onClose, handleOptimizedNext, handleOptimizedPrevious, showExif, handleRotate, cropMode, filterMode, colorGradingMode, faceTaggingMode, processing, handleRatingChange, toggleSlideshow, toggleFullscreen, handleZoomIn, handleZoomOut, handleFitToScreen, handleActualSize, toggleFaceTagging]
  );

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);

  const hasPrevious = currentIndex > 0;
  const hasNext = currentIndex < totalPhotos - 1;

  // Slideshow auto-advance
  useEffect(() => {
    if (!slideshowActive || cropMode || filterMode || faceTaggingMode || processing) {
      if (slideshowTimerRef.current) {
        clearTimeout(slideshowTimerRef.current);
        slideshowTimerRef.current = null;
      }
      return;
    }

    slideshowTimerRef.current = window.setTimeout(() => {
      if (hasNext) {
        handleOptimizedNext();
      } else {
        // Stop at the end
        setSlideshowActive(false);
      }
    }, slideshowSpeed);

    return () => {
      if (slideshowTimerRef.current) {
        clearTimeout(slideshowTimerRef.current);
        slideshowTimerRef.current = null;
      }
    };
  }, [slideshowActive, slideshowSpeed, hasNext, handleOptimizedNext, cropMode, filterMode, faceTaggingMode, processing, currentIndex]);

  // Track navigation performance when photo changes (but not on initial mount)
  const isInitialMount = useRef(true);
  useEffect(() => {
    if (!isInitialMount.current) {
      // This is navigation, not initial opening
      viewerPerformance.startNavigationTracking();
    } else {
      isInitialMount.current = false;
    }
  }, [photo.path, viewerPerformance]);

  // Progressive loading: Show thumbnail first, then upgrade to full-res
  useEffect(() => {
    let isMounted = true;
    let preloadImg: HTMLImageElement | null = null;
    setIsLoading(true);
    
    const loadProgressively = async () => {
      try {
        const loadStart = performance.now();
        startOperation();
        viewerPerformance.startOpeningTracking();
        
        if (import.meta.env.DEV) {
          console.log('🔍 [PERF] Starting progressive load for:', photo.path);
        }
        
        // DISABLED: Advanced image loading system disabled due to memory issues
        // The system was consuming 1.6GB+ memory and causing app freezes
        // Falling back to the proven fast loading system
        console.log('ℹ️ [PERF] Using standard fast loading system (advanced loading disabled)');
        
        // Fallback to existing progressive loading system
        // Step 1: Try to get cached thumbnail path (with timeout for performance)
        const invokeStart = performance.now();
        console.log('📞 [PERF] Calling invoke with timeout...');
        
        // Add timeout to prevent hanging on slow thumbnail cache
        const thumbnailPath = await Promise.race([
          invoke<string | null>('get_cached_thumbnail_command', { photoPath: photo.path }),
          new Promise<null>((resolve) => setTimeout(() => {
            console.warn('⚠️ [PERF] Thumbnail cache timeout, skipping to direct load');
            resolve(null);
          }, 1000)) // 1 second timeout
        ]);
        
        const invokeEnd = performance.now();
        console.log('⚡ [PERF] invoke() returned in:', (invokeEnd - invokeStart).toFixed(2), 'ms');
        
        if (!isMounted) return;
        
        const thumbnailTime = performance.now();
        console.log('📁 [PERF] Thumbnail check total:', (thumbnailTime - loadStart).toFixed(2), 'ms');
        console.log('🔍 [PERF] Time before invoke:', (invokeStart - loadStart).toFixed(2), 'ms');
        
        if (thumbnailPath) {
          // Check if we have a preloaded image first
          const preloadedUrl = viewerPerformance.getPreloadedImage();
          if (preloadedUrl) {
            console.log('🚀 [PERF] Using preloaded image (instant)');
            setPreviousImageUrl(imageUrl);
            setImageUrl(preloadedUrl);
            setIsLoading(false);
            if (isInitialMount.current) {
              viewerPerformance.completeOpeningTracking();
            } else {
              viewerPerformance.completeNavigationTracking();
            }
            return;
          }
          
          // Show thumbnail immediately using optimized thumbnail loading
          try {
            const thumbnailStart = performance.now();
            const thumbnailUrl = await loadThumbnailWithFsPlugin(thumbnailPath);
            
            if (!isMounted) return;
            
            const thumbnailLoadTime = performance.now();
            console.log('⚡ [PERF] Fast thumbnail loaded:', (thumbnailLoadTime - thumbnailStart).toFixed(2), 'ms');
            
            setPreviousImageUrl(imageUrl);
            setImageUrl(thumbnailUrl);
            setIsLoading(false);
            console.log('✅ [PERF] Thumbnail displayed');
            
            // Complete performance tracking when thumbnail is displayed
            if (isInitialMount.current) {
              viewerPerformance.completeOpeningTracking();
            } else {
              viewerPerformance.completeNavigationTracking();
            }
            
            // Register thumbnail with memory manager
            const thumbnailSizeMB = 0.5; // Thumbnails are small
            memoryManager.registerImage(`${photo.path}_thumbnail`, thumbnailUrl, thumbnailSizeMB);
          } catch (error) {
            if (!isMounted) return;
            console.warn('⚠️ [PERF] Fast thumbnail loading failed, cleaning up database entry:', error);
            // Clean up stale database entry
            invoke('remove_thumbnail_command', { photoPath: photo.path }).catch(console.error);
            // Fall back to full-res loading
            try {
              const fullResUrl = await loadImageWithFsPlugin(photo.path);
              setPreviousImageUrl(imageUrl);
              setImageUrl(fullResUrl);
              setIsLoading(false);
            } catch (fullResError) {
              console.error('❌ [PERF] Both thumbnail and full-res fast loading failed, using convertFileSrc fallback');
              const fallbackUrl = convertFileSrc(photo.path);
              setPreviousImageUrl(imageUrl);
              setImageUrl(fallbackUrl);
              setIsLoading(false);
            }
          }
          
          // Step 2: Preload full-resolution in background using fast method
          console.log('🖼️ [PERF] Preloading full-res in background...');
          
          // Use fast blob loading for full-res (60-80% faster than convertFileSrc)
          loadImageWithFsPlugin(photo.path).then(fullResUrl => {
            if (!isMounted) return;
            
            const fullResTime = performance.now();
            console.log('✅ [PERF] Fast full-res loaded:', (fullResTime - thumbnailTime).toFixed(2), 'ms after thumbnail');
            console.log('⚡ [PERF] Total time:', (fullResTime - loadStart).toFixed(2), 'ms');
            
            // Upgrade to full-res (data URL is instant)
            // Don't update previousImageUrl to avoid crossfade flicker
            setImageUrl(fullResUrl);
            
            // Register full-res image with memory manager
            const fullResSizeMB = (photo.width * photo.height * 3) / (1024 * 1024); // RGB estimate
            memoryManager.registerImage(photo.path, fullResUrl, Math.min(fullResSizeMB, 20)); // Cap at 20MB
          }).catch(error => {
            console.error('❌ Fast full-res preload failed, keeping thumbnail:', error);
            // Keep the thumbnail - it's better than nothing
          });
        } else {
          // Check if we have a preloaded image first
          const preloadedUrl = viewerPerformance.getPreloadedImage();
          if (preloadedUrl) {
            console.log('🚀 [PERF] Using preloaded image (instant)');
            setPreviousImageUrl(imageUrl);
            setImageUrl(preloadedUrl);
            setIsLoading(false);
            if (isInitialMount.current) {
              viewerPerformance.completeOpeningTracking();
            } else {
              viewerPerformance.completeNavigationTracking();
            }
            return;
          }
          
          // No thumbnail or thumbnail cache timed out, load full-res directly using fastest method
          console.log('⚠️ [PERF] No thumbnail or cache timeout, loading full-res directly with fastest method');
          try {
            const directStart = performance.now();
            const fullResUrl = await loadImageWithFsPlugin(photo.path);
            if (!isMounted) return;
            
            const directTime = performance.now();
            console.log('✅ [PERF] Direct fast load completed in:', (directTime - directStart).toFixed(2), 'ms');
            
            setPreviousImageUrl(imageUrl);
            setImageUrl(fullResUrl);
            setIsLoading(false);
            
            // Complete opening tracking when image is loaded
            viewerPerformance.completeOpeningTracking();
          } catch (error) {
            console.error('❌ [PERF] All fast loading methods failed, this should not happen with new fallback system:', error);
            // This should rarely happen now with the improved fallback system
            const fallbackUrl = convertFileSrc(photo.path);
            setPreviousImageUrl(imageUrl);
            setImageUrl(fallbackUrl);
            setIsLoading(false);
          }
        }
      } catch (error) {
        console.error('❌ Progressive load failed:', error);
        
        // Fallback to original image
        if (isMounted) {
          console.log('⚠️ [PERF] Falling back to convertFileSrc (slow method)');
          const fallbackUrl = convertFileSrc(photo.path);
          setPreviousImageUrl(imageUrl);
          setImageUrl(fallbackUrl);
          setIsLoading(false);
          
          // Complete opening tracking even for fallback
          viewerPerformance.completeOpeningTracking();
        }
      }
    };
    
    loadProgressively();
    
    // Cleanup
    return () => {
      isMounted = false;
      // Clean up preload image to prevent memory leaks
      if (preloadImg) {
        preloadImg.onload = null;
        preloadImg.onerror = null;
        preloadImg.src = '';
        preloadImg = null;
      }
    };
  }, [photo.path]); // Only re-run when photo changes, not when imageUrl changes

  // Trigger entrance animation
  useEffect(() => {
    const firstRenderTime = performance.now();
    const clickTime = (window as any).__photoClickTime || mountTime.current;
    const timeSinceClick = firstRenderTime - clickTime;
    console.log('🎨 [PERF] First render:', timeSinceClick.toFixed(2), 'ms after click');
    
    setIsEntering(true);
    const timer = setTimeout(() => setIsEntering(false), 50);
    return () => clearTimeout(timer);
  }, []);

  // Context menu handlers
  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY });
  };

  const handleCloseContextMenu = () => {
    setContextMenu(null);
  };

  const handleShowInFolder = async () => {
    try {
      await showInFolder(photo.path);
      handleCloseContextMenu();
    } catch (error) {
      console.error('Failed to show in folder:', error);
    }
  };

  const handleAddToAlbumClick = () => {
    setShowAlbumPicker(true);
    handleCloseContextMenu();
  };

  const handleAlbumSelect = async (albumId: string) => {
    try {
      await addPhotoToAlbum(albumId, photo.path);
      const album = albums.find(a => a.id === albumId);
      
      // Reload albums to update counts
      if (onAlbumsChanged) {
        onAlbumsChanged();
      }
      
      setToast({ 
        message: `Added to ${album?.name || 'album'}`, 
        type: 'success' 
      });
      setTimeout(() => setToast(null), 3000);
    } catch (error) {
      console.error('Failed to add photo to album:', error);
      setToast({ 
        message: 'Failed to add photo to album', 
        type: 'error' 
      });
      setTimeout(() => setToast(null), 3000);
    }
  };

  const handleCreateNewAlbum = async (name: string) => {
    try {
      const newAlbum = await createAlbum(name) as Album;
      await addPhotoToAlbum(newAlbum.id, photo.path);
      
      // Reload albums to show new album
      if (onAlbumsChanged) {
        onAlbumsChanged();
      }
      
      setToast({ 
        message: `Created "${name}" and added photo`, 
        type: 'success' 
      });
      setTimeout(() => setToast(null), 3000);
    } catch (error) {
      console.error('Failed to create album:', error);
      setToast({ 
        message: 'Failed to create album', 
        type: 'error' 
      });
      setTimeout(() => setToast(null), 3000);
    }
  };

  const handleDeleteClick = async () => {
    if (onDeletePhoto) {
      handleCloseContextMenu();
      onDeletePhoto(photo);
    }
  };

  const handlePrintPhoto = async () => {
    try {
      await printPhoto(photo.path);
      handleCloseContextMenu();
    } catch (error) {
      console.error('Failed to print photo:', error);
      setToast({ 
        message: 'Failed to print photo', 
        type: 'error' 
      });
      setTimeout(() => setToast(null), 3000);
    }
  };

  const handleSharePhoto = async () => {
    try {
      await sharePhoto(photo.path);
      handleCloseContextMenu();
    } catch (error) {
      console.error('Failed to share photo:', error);
      setToast({ 
        message: 'Failed to share photo', 
        type: 'error' 
      });
      setTimeout(() => setToast(null), 3000);
    }
  };

  // Close context menu when clicking outside
  useEffect(() => {
    if (contextMenu) {
      const handleClick = () => handleCloseContextMenu();
      window.addEventListener('click', handleClick);
      return () => window.removeEventListener('click', handleClick);
    }
  }, [contextMenu]);

  return (
    <div 
      className={`fixed inset-0 bg-black flex flex-col overflow-hidden transition-opacity duration-300 ${
        isEntering ? 'opacity-0' : 'opacity-100'
      }`}
      style={{ zIndex: VIEWER_Z_INDEX.VIEWER_BASE }}
      onContextMenu={handleContextMenu}
    >
      {/* Header */}
      <div 
        className={`absolute top-0 left-0 right-0 bg-gradient-to-b from-black/60 via-black/20 to-transparent backdrop-blur-md p-4 transition-all duration-300 ease-in-out ${
          showUI ? 'translate-y-0 opacity-100' : '-translate-y-full opacity-0'
        }`}
        style={{ zIndex: VIEWER_Z_INDEX.PHOTO + 1 }}
      >
        <div className="flex items-center justify-between text-white">
          <div className="flex-1">
            <h2 className="text-lg font-semibold truncate">{filename}</h2>
            <div className="flex items-center gap-4">
              <p className="text-base font-medium text-gray-300">
                {currentIndex + 1} of {totalPhotos} • {photo.width} × {photo.height}
              </p>
              <div className="flex items-center gap-2">
                <StarRating
                  rating={photo.rating}
                  onChange={handleRatingChange}
                  size="medium"
                  hoverPreview={true}
                />
              </div>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={handleZoomOut}
              className="p-2 hover:bg-white/10 rounded-lg transition-colors"
              aria-label="Zoom out"
              title="Zoom out (-)"
              disabled={zoomState.level <= ZOOM_CONFIG.minZoom}
            >
              <ZoomOut className="w-6 h-6" />
            </button>
            <button
              onClick={handleFitToScreen}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors ${
                zoomState.fitToScreen ? 'bg-white/10' : ''
              }`}
              aria-label="Fit to screen"
              title="Fit to screen (0)"
            >
              <Maximize className="w-6 h-6" />
            </button>
            <button
              onClick={handleZoomIn}
              className="p-2 hover:bg-white/10 rounded-lg transition-colors"
              aria-label="Zoom in"
              title="Zoom in (+)"
              disabled={zoomState.level >= ZOOM_CONFIG.maxZoom}
            >
              <ZoomIn className="w-6 h-6" />
            </button>
            <span className="text-sm text-gray-300 min-w-[4rem] text-center">
              {Math.round(zoomState.level * 100)}%
            </span>
            <button
              onClick={handleRotate}
              disabled={rotating || processing || cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                rotationAngle !== 0 ? 'bg-white/10' : ''
              }`}
              aria-label="Rotate 90° clockwise"
              title="Rotate 90° clockwise (R)"
            >
              <RotateCw className={`w-6 h-6 ${rotating ? 'animate-spin' : ''}`} />
            </button>
            {rotationAngle !== 0 && (
              <>
                <button
                  onClick={handleSaveRotation}
                  disabled={rotating || processing}
                  className="px-3 py-2 bg-white hover:bg-white/90 text-black rounded-lg text-sm font-semibold transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                  title="Save rotated image"
                >
                  Save
                </button>
                <button
                  onClick={handleCancelRotation}
                  disabled={rotating || processing}
                  className="px-3 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg text-sm font-medium transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                  title="Cancel rotation"
                >
                  Cancel
                </button>
              </>
            )}
            <button
              onClick={enterCropMode}
              disabled={processing || cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                cropMode ? 'bg-white/10' : ''
              }`}
              aria-label="Crop image"
              title="Crop image (C)"
            >
              <Crop className="w-6 h-6" />
            </button>
            <button
              onClick={enterFilterMode}
              disabled={processing || cropMode || filterMode || colorGradingMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                filterMode ? 'bg-white/10' : ''
              }`}
              aria-label="Adjust filters"
              title="Adjust filters (F)"
            >
              <Sliders className="w-6 h-6" />
            </button>
            {/* Color grading button - temporarily disabled (controls not working)
            <button
              onClick={() => setColorGradingMode(true)}
              disabled={processing || cropMode || filterMode || colorGradingMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                colorGradingMode ? 'bg-white/10' : ''
              }`}
              aria-label="Advanced color grading"
              title="Advanced color grading (G)"
            >
              <Palette className="w-6 h-6" />
            </button>
            */}
            {/* Face tagging disabled - feature not ready
            <button
              onClick={toggleFaceTagging}
              disabled={processing || cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                faceTaggingMode ? 'bg-white/10' : ''
              }`}
              aria-label="Tag faces"
              title="Tag faces (T)"
            >
              <Users className="w-6 h-6" />
            </button>
            */}
            
            {/* Divider between edit tools and info/view tools */}
            <div className="h-8 w-px bg-white/20 mx-1" />
            
            {/* Extension toolbar button */}
            <ExtensionToolbarButton context="viewer" selectedPhotos={[photo.path]} />
            
            <button
              onClick={toggleSlideshow}
              disabled={cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                slideshowActive ? 'bg-white/10' : ''
              }`}
              aria-label={slideshowActive ? 'Stop slideshow' : 'Start slideshow'}
              title={slideshowActive ? 'Stop slideshow (S/Space)' : 'Start slideshow (S/Space)'}
            >
              {slideshowActive ? <Pause className="w-6 h-6" /> : <Play className="w-6 h-6" />}
            </button>
            <button
              onClick={toggleFullscreen}
              disabled={cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                isFullscreen ? 'bg-white/10' : ''
              }`}
              aria-label={isFullscreen ? 'Exit fullscreen' : 'Enter fullscreen'}
              title={isFullscreen ? 'Exit fullscreen (F11 or Ctrl+F)' : 'Enter fullscreen (F11 or Ctrl+F)'}
            >
              {isFullscreen ? <Minimize2 className="w-6 h-6" /> : <Maximize2 className="w-6 h-6" />}
            </button>
            <button
              onClick={handlePrintPhoto}
              disabled={cropMode || filterMode}
              className="p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
              aria-label="Print photo"
              title="Print photo (Ctrl+P)"
            >
              <Printer className="w-6 h-6" />
            </button>
            <button
              onClick={() => setShowExif(!showExif)}
              disabled={cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                showExif ? 'bg-white/10' : ''
              }`}
              aria-label="Toggle EXIF info"
              title="Toggle EXIF info (I)"
            >
              <Info className="w-6 h-6" />
            </button>
            <button
              onClick={() => setShowKeyboardHints(!showKeyboardHints)}
              disabled={cropMode || filterMode}
              className={`p-2 hover:bg-white/10 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                showKeyboardHints ? 'bg-white/10' : ''
              }`}
              aria-label="Show keyboard shortcuts"
              title="Keyboard shortcuts (?)"
            >
              <HelpCircle className="w-6 h-6" />
            </button>
            <button
              onClick={onClose}
              className="p-2 hover:bg-white/10 rounded-lg transition-colors"
              aria-label="Close viewer"
              title="Close (ESC)"
            >
              <X className="w-6 h-6" />
            </button>
          </div>
        </div>
      </div>

      {/* Filmstrip navigation */}
      {!cropMode && !filterMode && !faceTaggingMode && (
        <Filmstrip
          photos={photos}
          currentIndex={currentIndex}
          onSelectPhoto={(index) => onSelectPhoto?.(index)}
          visible={showUI}
        />
      )}

      {/* Main image */}
      <div 
        ref={containerRef}
        className="flex-1 flex items-center justify-center p-4 overflow-hidden relative"
        onMouseDown={!faceTaggingMode ? handleMouseDown : undefined}
        onMouseMove={!faceTaggingMode ? handleMouseMove : undefined}
        onMouseUp={!faceTaggingMode ? handleMouseUp : undefined}
        onMouseLeave={!faceTaggingMode ? handleMouseLeave : undefined}
        onWheel={!faceTaggingMode ? handleWheel : undefined}
        onDoubleClick={!faceTaggingMode ? handleDoubleClick : undefined}
        style={{ cursor: faceTaggingMode ? 'default' : (zoomState.fitToScreen || zoomState.level <= 1.0 ? 'default' : panState.dragging ? 'grabbing' : 'grab') }}
      >
        {/* Previous image (fading out) - shown during transition (disabled during slideshow) */}
        {!slideshowActive && isTransitioning && previousPhoto && previousPhoto.path !== photo.path && previousImageUrl && (
          <img
            src={previousImageUrl}
            alt=""
            className="absolute inset-0 m-auto max-w-full max-h-full object-contain"
            style={{
              opacity: showPreviousImage ? 1 : 0,
              transition: 'opacity 0.3s ease-in-out',
              pointerEvents: 'none',
              zIndex: 1,
            }}
          />
        )}
        
        {/* Loading spinner */}
        {isLoading && !imageUrl && (
          <div className="absolute inset-0 flex items-center justify-center">
            <div className="animate-spin rounded-full h-16 w-16 border-t-2 border-b-2 border-white/50"></div>
          </div>
        )}
        
        {/* Current image (fading in) */}
        {imageUrl && (
          <img
            ref={imageRef}
            src={imageUrl}
            alt={filename}
            key={photo.path}
            className={`${zoomState.fitToScreen ? 'w-full h-full object-contain' : 'select-none'} ${filterMode ? 'filter-preview' : ''}`}
            draggable={false}
          onLoad={() => {
            endOperation();
            viewerPerformance.completeOpeningTracking();
            
            if (import.meta.env.DEV) {
              const loadTime = performance.now();
              const clickTime = (window as any).__photoClickTime || mountTime.current;
              const totalTime = loadTime - clickTime;
              console.log('🖼️ [PERF] Image loaded:', totalTime.toFixed(2), 'ms after click');
            }
            
            // Clear the global click time
            delete (window as any).__photoClickTime;
          }}
          style={
            zoomState.fitToScreen
              ? {
                  opacity: isTransitioning ? (showPreviousImage ? 0 : 1) : (isEntering ? 0 : 1),
                  transform: `${isEntering && !isTransitioning ? 'scale(0.95)' : 'scale(1)'} rotate(${rotationAngle}deg)`,
                  transition: isTransitioning ? 'opacity 0.3s ease-in-out' : 'opacity 0.3s ease-out, transform 0.3s ease-out',
                  zIndex: VIEWER_Z_INDEX.PHOTO,
                  position: 'relative',
                  filter: filterMode ? `brightness(${1 + filterPreview.brightness / 100}) contrast(${1 + filterPreview.contrast / 100}) saturate(${1 + filterPreview.saturation / 100})` : 'none',
                }
              : {
                  opacity: isTransitioning ? (showPreviousImage ? 0 : 1) : (isEntering ? 0 : 1),
                  transform: `scale(${zoomState.level}) translate(${panState.offsetX / zoomState.level}px, ${panState.offsetY / zoomState.level}px) rotate(${rotationAngle}deg)`,
                  transformOrigin: 'center',
                  transition: panState.dragging || zoomState.animating ? 'none' : (isTransitioning ? 'opacity 0.3s ease-in-out, transform 0.1s ease-out' : 'transform 0.1s ease-out'),
                  zIndex: VIEWER_Z_INDEX.PHOTO,
                  position: 'relative',
                  filter: filterMode ? `brightness(${1 + filterPreview.brightness / 100}) contrast(${1 + filterPreview.contrast / 100}) saturate(${1 + filterPreview.saturation / 100})` : 'none',
                }
          }
          />
        )}
        
        {/* DISABLED FOR PERFORMANCE: Face tagging overlay */}
        {/* {faceTaggingMode && containerRef.current && (
          <FaceTagging
            photoPath={photo.path}
            faces={faces}
            people={people}
            imageWidth={photo.width}
            imageHeight={photo.height}
            containerWidth={containerRef.current.clientWidth}
            containerHeight={containerRef.current.clientHeight}
            onFaceTagged={handleFaceTagged}
            onFaceUntagged={handleFaceUntagged}
            visible={faceTaggingMode}
          />
        )} */}
        
        {/* DISABLED FOR PERFORMANCE: Object detection overlay */}
        {/* {!faceTaggingMode && !manualTaggingMode && !cropMode && !filterMode && (
          <ObjectOverlay
            photoPath={photo.path}
            imageWidth={photo.width}
            imageHeight={photo.height}
            showOverlay={showObjectOverlay}
            onToggleOverlay={() => setShowObjectOverlay(!showObjectOverlay)}
          />
        )} */}
        
        {/* DISABLED FOR PERFORMANCE: Manual object tagging */}
        {/* {manualTaggingMode && containerRef.current && (
          <ManualObjectTagging
            photoPath={photo.path}
            imageWidth={photo.width}
            imageHeight={photo.height}
            onTagAdded={() => {
              // Refresh object overlay if visible
              if (showObjectOverlay) {
                setShowObjectOverlay(false);
                setTimeout(() => setShowObjectOverlay(true), 100);
              }
            }}
            onClose={() => setManualTaggingMode(false)}
          />
        )} */}
      </div>

      {/* Navigation buttons - hidden during edit modes */}
      {!cropMode && !filterMode && !faceTaggingMode && hasPrevious && (
        <button
          onClick={handleOptimizedPrevious}
          disabled={processing}
          className={`absolute left-4 top-1/2 -translate-y-1/2 p-4 bg-black/40 backdrop-blur-xl border border-white/10 hover:bg-black/60 text-white rounded-xl transition-all duration-300 ease-in-out disabled:opacity-50 disabled:cursor-not-allowed shadow-2xl ${
            showUI && showLeftNav ? 'opacity-100 translate-x-0' : 'opacity-0 -translate-x-8 pointer-events-none'
          }`}
          style={{ zIndex: VIEWER_Z_INDEX.PHOTO + 1 }}
          aria-label="Previous photo"
        >
          <ChevronLeft className="w-6 h-6" />
        </button>
      )}

      {!cropMode && !filterMode && !faceTaggingMode && hasNext && (
        <button
          onClick={handleOptimizedNext}
          disabled={processing}
          className={`absolute right-4 top-1/2 -translate-y-1/2 p-4 bg-black/40 backdrop-blur-xl border border-white/10 hover:bg-black/60 text-white rounded-xl transition-all duration-300 ease-in-out disabled:opacity-50 disabled:cursor-not-allowed shadow-2xl ${
            showUI && showRightNav ? 'opacity-100 translate-x-0' : 'opacity-0 translate-x-8 pointer-events-none'
          }`}
          style={{ zIndex: VIEWER_Z_INDEX.PHOTO + 1 }}
          aria-label="Next photo"
        >
          <ChevronRight className="w-6 h-6" />
        </button>
      )}

      {/* Slideshow indicator */}
      {!cropMode && !filterMode && !faceTaggingMode && slideshowActive && (
        <div className={`absolute bottom-24 left-1/2 -translate-x-1/2 transition-all duration-300 ease-in-out ${
          showUI ? 'translate-y-0 opacity-100' : 'translate-y-8 opacity-0'
        }`}>
          <div className="flex items-center gap-2 bg-black/80 backdrop-blur-md rounded-lg px-4 py-2">
            <span className="text-sm text-gray-400">
              Slideshow: {slideshowSpeedSetting === 'slow' ? 'Slow' : slideshowSpeedSetting === 'fast' ? 'Fast' : 'Normal'}
            </span>
          </div>
        </div>
      )}



      {/* Keyboard hints tooltip */}
      {showKeyboardHints && (
        <>
          {/* Backdrop - click to close */}
          <div 
            className="absolute inset-0 bg-black/20"
            style={{ zIndex: VIEWER_Z_INDEX.MODAL_BACKDROP }}
            onClick={() => setShowKeyboardHints(false)}
          />
          
          <div 
            className="absolute right-4 top-20 bg-black/40 backdrop-blur-xl border border-white/10 rounded-xl p-5 w-[340px] shadow-2xl"
            style={{ zIndex: VIEWER_Z_INDEX.MODAL_CONTENT }}
          >
            <div className="flex items-center justify-between mb-4">
              <h3 className="text-lg font-semibold text-white">Keyboard Shortcuts</h3>
              <button
                onClick={() => setShowKeyboardHints(false)}
                className="text-gray-400 hover:text-white transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
            <div className="grid grid-cols-1 gap-y-2 text-sm text-gray-300">
              <div><span className="text-white font-medium">← →</span> Navigate photos</div>
              <div><span className="text-white font-medium">1-5</span> Rate photo (stars)</div>
              <div><span className="text-white font-medium">0</span> Clear rating</div>
              <div><span className="text-white font-medium">Wheel / + -</span> Zoom in/out</div>
              <div><span className="text-white font-medium">Double-click</span> Toggle zoom</div>
              <div><span className="text-white font-medium">Ctrl+0</span> Fit to screen</div>
              <div><span className="text-white font-medium">Ctrl+1</span> Actual size (100%)</div>
              <div><span className="text-white font-medium">Drag</span> Pan image</div>
              <div><span className="text-white font-medium">R</span> Rotate 90°</div>
              <div><span className="text-white font-medium">C</span> Crop image</div>
              <div><span className="text-white font-medium">F</span> Apply filters</div>
              {/* AI features disabled
              <div><span className="text-white font-medium">T</span> Tag faces</div>
              <div><span className="text-white font-medium">O</span> Object detection</div>
              <div><span className="text-white font-medium">A</span> Activity suggestions</div>
              */}
              <div><span className="text-white font-medium">S / Space</span> Toggle slideshow</div>
              <div><span className="text-white font-medium">F11 / Ctrl+F</span> Fullscreen</div>
              <div><span className="text-white font-medium">I</span> Show EXIF info</div>
              <div><span className="text-white font-medium">ESC</span> Close viewer</div>
            </div>
          </div>
        </>
      )}

      {/* EXIF Panel with backdrop */}
      {showExif && !cropMode && !filterMode && !faceTaggingMode && (
        <>
          {/* Backdrop - click to close */}
          <div 
            className="absolute inset-0 bg-black/20"
            style={{ zIndex: VIEWER_Z_INDEX.MODAL_BACKDROP }}
            onClick={() => setShowExif(false)}
          />
          <ExifPanel 
            photo={photo} 
            onClose={() => setShowExif(false)} 
            isVisible={showExif}
            onTagClick={onTagClick}
          />
        </>
      )}
      
      {/* DISABLED FOR PERFORMANCE: Activity Suggestions Panel */}
      {/* {showActivityPanel && !cropMode && !filterMode && !faceTaggingMode && (
        <>
          <div 
            className="absolute inset-0 bg-black/20"
            style={{ zIndex: VIEWER_Z_INDEX.MODAL_BACKDROP }}
            onClick={() => setShowActivityPanel(false)}
          />
          <div 
            className="absolute right-4 top-20 bottom-20 w-96 overflow-y-auto"
            style={{ zIndex: VIEWER_Z_INDEX.MODAL_CONTENT }}
          >
            <ActivitySuggestions
              photoPath={photo.path}
              onActivityAdded={() => {
                // Could trigger a refresh or notification here
              }}
            />
          </div>
        </>
      )} */}

      {/* Crop Overlay */}
      {cropMode && (
        <CropOverlay
          imageWidth={photo.width}
          imageHeight={photo.height}
          onConfirm={handleCropConfirm}
          onCancel={handleCropCancel}
        />
      )}

      {/* Filter Panel - no backdrop, photo remains visible */}
      {filterMode && (
        <FilterPanel
          onApply={handleFilterApply}
          onCancel={handleFilterCancel}
          onChange={handleFilterChange}
          isVisible={filterMode}
        />
      )}

      {/* Color Grading Panel */}
      {colorGradingMode && (
        <ColorGradingPanel
          photoPath={photo.path}
          onClose={() => setColorGradingMode(false)}
          onApply={(newPhotoPath) => {
            setColorGradingMode(false);
            if (onPhotoAdded) {
              // Create a new photo object for the graded version
              const gradedPhoto: Photo = {
                ...photo,
                path: newPhotoPath,
              };
              onPhotoAdded(gradedPhoto);
            }
          }}
        />
      )}

      {/* Processing overlay */}
      {processing && (
        <div 
          className="absolute inset-0 bg-black/50 flex items-center justify-center"
          style={{ zIndex: VIEWER_Z_INDEX.PROCESSING_OVERLAY }}
        >
          <div className="bg-gray-900 rounded-lg p-6 flex flex-col items-center gap-4">
            <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-white"></div>
            <p className="text-white">Processing image...</p>
          </div>
        </div>
      )}

      {/* Context Menu */}
      {contextMenu && (
        <div
          className="fixed bg-gray-800/95 backdrop-blur-sm rounded-lg shadow-xl border border-gray-700 py-1 min-w-[200px]"
          style={{
            left: `${contextMenu.x}px`,
            top: `${contextMenu.y}px`,
            zIndex: VIEWER_Z_INDEX.CONTEXT_MENU,
          }}
          onClick={(e) => e.stopPropagation()}
        >
          <button
            onClick={handleShowInFolder}
            className="w-full px-4 py-2 text-left text-white hover:bg-gray-700/50 transition-colors flex items-center gap-3"
          >
            <FolderOpen className="w-4 h-4" />
            <span>Show in Folder</span>
          </button>
          
          <button
            onClick={handleAddToAlbumClick}
            className="w-full px-4 py-2 text-left text-white hover:bg-gray-700/50 transition-colors flex items-center gap-3"
          >
            <FolderPlus className="w-4 h-4" />
            <span>Add to Album</span>
          </button>
          
          <div className="border-t border-gray-700 my-1" />
          
          <button
            onClick={handlePrintPhoto}
            className="w-full px-4 py-2 text-left text-white hover:bg-gray-700/50 transition-colors flex items-center gap-3"
          >
            <Printer className="w-4 h-4" />
            <span>Print</span>
          </button>
          
          <button
            onClick={handleSharePhoto}
            className="w-full px-4 py-2 text-left text-white hover:bg-gray-700/50 transition-colors flex items-center gap-3"
          >
            <Share2 className="w-4 h-4" />
            <span>Share</span>
          </button>
          
          <div className="border-t border-gray-700 my-1" />
          
          <button
            onClick={handleDeleteClick}
            disabled={!onDeletePhoto}
            className="w-full px-4 py-2 text-left text-red-400 hover:bg-red-900/20 transition-colors flex items-center gap-3 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <Trash2 className="w-4 h-4" />
            <span>Delete Photo</span>
          </button>
        </div>
      )}

      {/* Album Picker Dialog */}
      {showAlbumPicker && (
        <AlbumPickerDialog
          albums={albums}
          onSelect={handleAlbumSelect}
          onCreateNew={handleCreateNewAlbum}
          onClose={() => setShowAlbumPicker(false)}
        />
      )}

      {/* Toast Notification */}
      {toast && (
        <Toast
          message={toast.message}
          type={toast.type}
          onClose={() => setToast(null)}
        />
      )}
    </div>
  );
};
