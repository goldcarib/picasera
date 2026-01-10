import React, { useState, useEffect, useCallback } from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';
import { EnhancedVirtualGrid } from './EnhancedVirtualGrid';
import { useAppStore } from '../../stores/appStore';

// PERFORMANCE MONITORING TEMPORARILY DISABLED - CAUSING RENDERING ISSUES
// import { useRenderOptimization, useMemoizedPhotos } from '../../hooks/useRenderOptimization';
const EMPTY_SET = new Set<string>();
const EMPTY_MAP = new Map<string, string[]>();

interface GalleryGridProps {
  photos: Photo[];
  loading?: boolean;
  onPhotoClick?: (photo: Photo, index: number) => void;
  onPhotoContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  selectedPhotoPaths?: Set<string>;
  multiSelectMode?: boolean;
  onToggleSelect?: (photoPath: string) => void;
  matchedTagsByPhoto?: Map<string, string[]>; // Map of photo path to matched tag IDs
}

// Threshold for switching to virtual scrolling
// Lower threshold = better performance for large libraries
// Optimized: Use virtual scrolling for 25+ photos to ensure smooth performance
const VIRTUAL_SCROLL_THRESHOLD = 25;

export const GalleryGrid: React.FC<GalleryGridProps> = React.memo(({
  photos,
  loading = false,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = EMPTY_SET, // Use the stable reference
  multiSelectMode = false,
  onToggleSelect,
  matchedTagsByPhoto = EMPTY_MAP, // Use the stable reference
}) => {
  const renderStart = React.useRef<number>(0);
  const setComplete = useAppStore(state => state.setInitialScanComplete);
  const isComplete = useAppStore(state => state.isInitialScanComplete);

  useEffect(() => {
    console.log(isComplete);
    console.log(photos.length);
    if (isComplete || photos.length === 0) return;

    // Every time 'photos.length' changes, we reset this timer.
    // It will only fire once the length hasn't changed for 2 seconds.
    const timer = setTimeout(() => {
      //console.log("🛠️ Photos list stable for 2s. Unlocking thumbnails.");
      setComplete(true);
    }, 2000);

    return () => clearTimeout(timer);
  }, [photos.length, isComplete]);

  // 2. Consolidate performance tracking into one Effect
  React.useEffect(() => {
    if (import.meta.env.DEV) {
      const renderTime = performance.now() - renderStart.current;
      if (renderTime > 16) {
        console.log(`[PERF] GalleryGrid render: ${renderTime.toFixed(2)}ms`);
      }
    }
  });

  // Set the start time for the NEXT render tracking
  renderStart.current = performance.now();

  // 3. Fix memoization dependency
  const memoizedPhotos = React.useMemo(() => photos, [photos, loading]);

  // 4. Remove side-effects (setTimeout) from the render body
  if (import.meta.env.DEV) {
     console.log('🖼️ [GALLERY] Render cycle complete', { count: photos.length });
  }
  
  
  // Debug logging
  if (import.meta.env.DEV) {
    console.log('🖼️ [GALLERY] GalleryGrid render:', { 
      photosLength: photos.length, 
      loading, 
      memoizedLength: memoizedPhotos.length,
      usingVirtualGrid: memoizedPhotos.length > VIRTUAL_SCROLL_THRESHOLD
    });
    
    // Add performance timing
    /*const perfStart = performance.now();
    setTimeout(() => {
      const perfEnd = performance.now();
      console.log(`🚀 [PERF] GalleryGrid component ready in ${(perfEnd - perfStart).toFixed(2)}ms`);
    }, 0);*/
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-[400px]">
        <div className="text-center">
          <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500 mx-auto mb-4"></div>
          <p className="text-gray-400">Loading photos...</p>
        </div>
      </div>
    );
  }

  if (photos.length === 0) {
    return (
      <div className="flex items-center justify-center min-h-[400px]">
        <div className="text-center text-gray-400">
          <p className="text-lg">No photos to display</p>
          <p className="text-sm mt-2">Photos array length: {photos.length}</p>
        </div>
      </div>
    );
  }

  // Use enhanced virtual scrolling for large libraries
  if (memoizedPhotos.length > VIRTUAL_SCROLL_THRESHOLD) {
    return (
      <EnhancedVirtualGrid 
        photos={memoizedPhotos} 
        onPhotoClick={onPhotoClick} 
        onPhotoContextMenu={onPhotoContextMenu}
        selectedPhotoPaths={selectedPhotoPaths as Set<string>}
        multiSelectMode={multiSelectMode}
        onToggleSelect={onToggleSelect}
        matchedTagsByPhoto={matchedTagsByPhoto}
      />
    );
  }

  // Use regular grid for small libraries
  return (
    <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-8 gap-2 p-4">
      {memoizedPhotos.map((photo, index) => (
        <PhotoThumbnail
          key={photo.path}
          photo={photo}
          onClick={() => onPhotoClick?.(photo, index)}
          onContextMenu={onPhotoContextMenu}
          isSelected={selectedPhotoPaths.has(photo.path)}
          multiSelectMode={multiSelectMode}
          onToggleSelect={() => onToggleSelect?.(photo.path)}
          matchedTagIds={matchedTagsByPhoto.get(photo.path) || []}
        />
      ))}
    </div>
  );
}, (prevProps, nextProps) => {
  // Custom memoization check for optimal performance
  return (
    prevProps.photos.length === nextProps.photos.length &&
    prevProps.loading === nextProps.loading &&
    prevProps.multiSelectMode === nextProps.multiSelectMode &&
    (prevProps.selectedPhotoPaths?.size || 0) === (nextProps.selectedPhotoPaths?.size || 0) &&
    (prevProps.matchedTagsByPhoto?.size || 0) === (nextProps.matchedTagsByPhoto?.size || 0)
  );
});
