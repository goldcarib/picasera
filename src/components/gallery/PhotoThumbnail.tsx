import React, { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core'; 
import { convertFileSrc } from '@tauri-apps/api/core';
import { Photo } from '../../types';
import { RatingOverlay } from '../rating/RatingOverlay';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
// DISABLED: ImageSize import removed (advanced loading disabled)
// import { ImageSize } from '../../types';
import { TagTooltip } from '../tags/TagTooltip';
import { useScrollContainer } from './EnhancedVirtualGrid';
import { memoryManager } from '../../utils/memoryManager';
import { throttledInvoke } from '../../utils/ipc';
// PERFORMANCE MONITORING IMPORTS TEMPORARILY DISABLED
// import { useLightweightPerformance } from '../../hooks/useLightweightPerformance';


interface PhotoThumbnailProps {
  photo: Photo;
  onClick?: () => void;
  onContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  isSelected?: boolean;
  multiSelectMode?: boolean;
  onToggleSelect?: () => void;
  matchedTagIds?: string[]; // IDs of tags that match the current search query
}

export const PhotoThumbnail: React.FC<PhotoThumbnailProps> = React.memo(
  ({ photo, onClick, onContextMenu, isSelected = false, multiSelectMode = false, onToggleSelect, matchedTagIds = [] }) => {
    // Keep all your original state variables for compatibility
    const [imageLoaded, setImageLoaded] = useState(false);
    const [imageError, setImageError] = useState(false);
    const [isVisible, setIsVisible] = useState(false);
    const [thumbnailUrl, setThumbnailUrl] = useState<string | null>(null);
    const [showRatingOverlay, setShowRatingOverlay] = useState(false);
    const [showTagTooltip, setShowTagTooltip] = useState(false);
    const [hoverTimeout, setHoverTimeout] = useState<number | null>(null);
    
    const elementRef = useRef<HTMLDivElement>(null);
    const { setPhotoRating } = useTauri();
    const { updatePhotoRating } = useAppStore();
    const scrollContainer = useScrollContainer();
    const isInitialScanComplete = useAppStore(state => state.isInitialScanComplete);
    
    // Intersection Observer Fix
    useEffect(() => {
      const element = elementRef.current;
      if (!element) return;
      const observer = new IntersectionObserver(
        ([entry]) => {
          if (entry.isIntersecting) {
            setIsVisible(true);
            memoryManager.accessImage(photo.path);
          } else {
            memoryManager.markImageInvisible(photo.path);
          }
        },
        { root: scrollContainer, rootMargin: '300px', threshold: 0.01 }
      );
      observer.observe(element);
      return () => observer.disconnect();
    }, [scrollContainer, photo.path]);

    // Simplified Loading logic - REMOVED the imageKey and cache-check loop
    useEffect(() => {
  // 1. Added isInitialScanComplete to the Guard
  if (!isInitialScanComplete || !isVisible || thumbnailUrl) return;

  let isMounted = true;
  const loadThumbnail = async () => {
    // 🔥 NEW: THE STAGGERED START
    // This spreads the load so 100 images don't hit the CPU at once.
    // Use a small random delay (0-400ms)
    await new Promise(r => setTimeout(r, Math.random() * 400));

    if (!isMounted) return;

    try {
      const cachedThumbnail = await throttledInvoke<string | null>(
        'get_cached_thumbnail_command', 
        { photoPath: photo.path }
      );
      
      if (!isMounted) return;

      const url = cachedThumbnail ? convertFileSrc(cachedThumbnail) : convertFileSrc(photo.path);
      
      setThumbnailUrl(url);
      setImageError(false);
      
      // Keep this if it's non-reactive (doesn't trigger a state update)
      memoryManager.registerImage(photo.path, url, 1);
    } catch (error) {
      if (isMounted) {
        setThumbnailUrl(convertFileSrc(photo.path));
        setImageError(true);
      }
    }
  };

  loadThumbnail();
  return () => { isMounted = false; };
  // 2. Added isInitialScanComplete to dependencies so it "wakes up"
}, [isVisible, photo.path, thumbnailUrl, isInitialScanComplete]);

    const handleContextMenu = (e: React.MouseEvent) => {
      e.preventDefault();
      if (onContextMenu) {
        onContextMenu(photo, e);
      }
    };

    const handleClick = () => {
      if (multiSelectMode && onToggleSelect) {
        onToggleSelect();
      } else if (onClick) {
        onClick();
      }
    };

    const handleMouseEnter = () => {
      // Debounce the rating overlay to prevent flicker
      const timeout = window.setTimeout(() => {
        setShowRatingOverlay(true);
        setShowTagTooltip(true);
      }, 100);
      setHoverTimeout(timeout);
    };

    const handleMouseLeave = () => {
      // Clear the timeout and hide overlay
      if (hoverTimeout) {
        clearTimeout(hoverTimeout);
        setHoverTimeout(null);
      }
      setShowRatingOverlay(false);
      setShowTagTooltip(false);
    };
    const handleRatingChange = useCallback(async (rating: number) => {
      try {
        await setPhotoRating(photo.path, rating);
        updatePhotoRating(photo.path, rating);
      } catch (error) {
        console.error('Failed to set photo rating:', error);
      }
    }, [photo.path, setPhotoRating, updatePhotoRating]);

    return (
      <div
        ref={elementRef}
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        className={`w-full h-full bg-gray-800 rounded-lg overflow-hidden transition-all relative group ${
          isSelected ? 'ring-2 ring-blue-500' : ''
        }`}
      >
        {/* Simplified Image Rendering */}
        {thumbnailUrl && (
          <img
            decoding="async"
            src={thumbnailUrl}
            key={photo.path} // Stable key is vital
            onLoad={() => setImageLoaded(true)}
            onError={() => setImageError(true)}
            className={`w-full h-full object-cover transition-opacity duration-300 ${
              imageLoaded ? 'opacity-100' : 'opacity-0'
            }`}
          />
        )}

        {/* Placeholder logic */}
        {!imageLoaded && !imageError && (
          <div className="absolute inset-0 bg-gray-800 animate-pulse" />
        )}

        {/* Your original overlays */}
        {imageLoaded && (
          <>
            <RatingOverlay 
              photo={photo} 
              onRatingChange={handleRatingChange} 
              visible={showRatingOverlay} 
            />
            <TagTooltip 
              tags={photo.tags || []} 
              visible={showTagTooltip} 
              matchedTagIds={matchedTagIds} 
            />
          </>
        )}
      </div>
    );
  },
  (prev, next) => 
    prev.photo.path === next.photo.path && 
    prev.photo.rating === next.photo.rating &&
    prev.isSelected === next.isSelected && 
    prev.multiSelectMode === next.multiSelectMode
);



PhotoThumbnail.displayName = 'PhotoThumbnail';
