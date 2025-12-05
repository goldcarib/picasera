import React, { useState, useEffect, useRef } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { invoke } from '@tauri-apps/api/core';
import { Photo } from '../../types';
import { RatingOverlay } from '../rating/RatingOverlay';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
import { TagTooltip } from '../tags/TagTooltip';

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
    const [imageLoaded, setImageLoaded] = useState(false);
    const [imageError, setImageError] = useState(false);
    const [isVisible, setIsVisible] = useState(false);
    const [thumbnailUrl, setThumbnailUrl] = useState<string | null>(null);
    const [retryCount, setRetryCount] = useState(0);
    const [isRetrying, setIsRetrying] = useState(false);
    const [useFallback, setUseFallback] = useState(false);
    const [showRatingOverlay, setShowRatingOverlay] = useState(false);
    const [showTagTooltip, setShowTagTooltip] = useState(false);
    const [hoverTimeout, setHoverTimeout] = useState<number | null>(null);
    const elementRef = useRef<HTMLDivElement>(null);
    const retryTimeoutRef = useRef<number | null>(null);
    
    const { setPhotoRating } = useTauri();
    const { updatePhotoRating } = useAppStore();
    
    const MAX_RETRIES = 3;

    // Set up IntersectionObserver for lazy loading
    // Once loaded, keep images in memory (don't unload when scrolling away)
    useEffect(() => {
      const element = elementRef.current;
      if (!element || isVisible) return; // Once visible, stay visible

      const observer = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (entry.isIntersecting) {
              setIsVisible(true);
              // Once visible, disconnect observer to keep image loaded
              observer.disconnect();
            }
          });
        },
        {
          rootMargin: '2000px', // Load ~10 rows (60-80 thumbnails) before entering viewport
          threshold: 0.01,
        }
      );

      observer.observe(element);

      return () => {
        observer.disconnect();
      };
    }, [isVisible]);

    // Load image with progressive enhancement: original first, then thumbnail if available
    useEffect(() => {
      if (!isVisible || thumbnailUrl) return;

      // Start with original image for immediate display (fast startup)
      const originalUrl = convertFileSrc(photo.path);
      setThumbnailUrl(originalUrl);

      // Asynchronously check if thumbnail exists and upgrade to it
      // This improves scrolling performance without delaying initial load
      invoke<string | null>('get_cached_thumbnail_command', { photoPath: photo.path })
        .then(cachedPath => {
          if (cachedPath) {
            // Thumbnail exists - upgrade to it for better performance
            const thumbnailSrc = convertFileSrc(cachedPath);
            setThumbnailUrl(thumbnailSrc);
          }
          // If no thumbnail, keep using original (already set)
        })
        .catch(err => {
          // If thumbnail check fails, keep using original
          console.debug('Thumbnail check failed, using original:', err);
        });
    }, [isVisible, photo.path, thumbnailUrl]);

    // Cleanup retry timeout on unmount
    useEffect(() => {
      return () => {
        if (retryTimeoutRef.current) {
          clearTimeout(retryTimeoutRef.current);
        }
      };
    }, []);

    // Retry logic with exponential backoff
    const handleRetry = () => {
      if (retryCount >= MAX_RETRIES) {
        // Max retries reached, fall back to original image
        console.log(`Max retries reached for ${photo.path}, using fallback`);
        setUseFallback(true);
        setImageError(false);
        setIsRetrying(false);
        return;
      }

      setIsRetrying(true);
      setImageError(false);
      
      // Exponential backoff: 1s, 2s, 4s
      const delay = Math.pow(2, retryCount) * 1000;
      
      console.log(`Retrying ${photo.path} (attempt ${retryCount + 1}/${MAX_RETRIES}) after ${delay}ms`);
      
      retryTimeoutRef.current = setTimeout(() => {
        setRetryCount(prev => prev + 1);
        setImageLoaded(false);
        setIsRetrying(false);
        // Force reload by updating the URL with a cache-busting parameter
        const url = convertFileSrc(photo.path);
        setThumbnailUrl(`${url}?retry=${retryCount + 1}`);
      }, delay);
    };

    // Handle image load error
    const handleImageError = () => {
      if (useFallback) {
        // Even fallback failed
        console.error(`Fallback image failed for ${photo.path}`);
        setImageError(true);
        setIsRetrying(false);
        return;
      }

      console.warn(`Image load failed for ${photo.path} (attempt ${retryCount + 1}/${MAX_RETRIES})`);
      setImageError(true);
      
      // Automatically retry
      handleRetry();
    };

    // Use fallback URL if needed
    const imageUrl = useFallback ? convertFileSrc(photo.path) : thumbnailUrl;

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

    const handleRatingChange = async (rating: number) => {
      try {
        console.log(`Setting rating for ${photo.path} to ${rating}`);
        await setPhotoRating(photo.path, rating);
        // Update the photo in the store to trigger re-render
        updatePhotoRating(photo.path, rating);
        console.log(`Rating updated in store for ${photo.path}`);
      } catch (error) {
        console.error('Failed to set photo rating:', error);
      }
    };

    // Clean up timeout on unmount
    useEffect(() => {
      return () => {
        if (hoverTimeout) {
          clearTimeout(hoverTimeout);
        }
      };
    }, [hoverTimeout]);

    return (
      <div
        ref={elementRef}
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        onMouseEnter={handleMouseEnter}
        onMouseLeave={handleMouseLeave}
        draggable={false}
        className={`w-full h-full bg-gray-800 rounded-lg overflow-hidden hover:ring-2 transition-all group relative select-none ${
          isSelected ? 'ring-2 ring-blue-500' : 'hover:ring-white/50'
        }`}
      >
        {/* Loading placeholder - subtle skeleton */}
        {!imageLoaded && !imageError && imageUrl ? (
          <div className="absolute inset-0 bg-gray-800">
            {/* Subtle shimmer effect */}
            <div className="absolute inset-0 bg-gradient-to-r from-gray-800 via-gray-750 to-gray-800 animate-pulse"></div>
            {isRetrying && (
              <div className="absolute bottom-2 left-2 text-xs text-gray-500">
                Retry {retryCount}/{MAX_RETRIES}
              </div>
            )}
          </div>
        ) : null}

        {/* Error state - only show if all retries failed */}
        {imageError && !isRetrying && (
          <div className="absolute inset-0 flex flex-col items-center justify-center text-gray-500 text-xs p-2">
            <svg
              className="w-8 h-8 mb-2"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z"
              />
            </svg>
            <span className="text-center">Failed to load</span>
            {retryCount >= MAX_RETRIES && (
              <span className="text-gray-600 mt-1">All retries exhausted</span>
            )}
          </div>
        )}

        {/* Only render image when we have a URL */}
        {imageUrl && (
          <img
            src={imageUrl}
            alt=""
            loading="lazy"
            decoding="async"
            draggable={false}
            className={`w-full h-full object-cover group-hover:scale-105 transition-all duration-300 ${
              imageLoaded ? 'opacity-100' : 'opacity-0'
            }`}
            style={{ 
              imageRendering: 'auto'  // Let browser optimize
            }}
            onLoad={() => {
              setImageLoaded(true);
              setImageError(false);
              setIsRetrying(false);
            }}
            onError={handleImageError}
          />
        )}
        
        {/* RAW format badge */}
        {photo.is_raw && (
          <div className="absolute top-2 left-2 z-10">
            <div className="bg-orange-600/90 backdrop-blur-sm text-white px-2 py-0.5 rounded text-xs font-medium">
              RAW
            </div>
          </div>
        )}
        
        {/* Selection checkbox (multi-select mode) */}
        {multiSelectMode && (
          <div className="absolute top-2 right-2 z-10">
            <div className={`w-6 h-6 rounded border-2 flex items-center justify-center transition-colors ${
              isSelected 
                ? 'bg-blue-500 border-blue-500' 
                : 'bg-black/50 border-white/50 backdrop-blur-sm'
            }`}>
              {isSelected && (
                <svg className="w-4 h-4 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={3} d="M5 13l4 4L19 7" />
                </svg>
              )}
            </div>
          </div>
        )}
        
        {/* Photo info on hover */}
        {imageLoaded && !multiSelectMode && (
          <div className="absolute inset-0 bg-gradient-to-t from-black/60 to-transparent opacity-0 group-hover:opacity-100 transition-opacity">
            <div className="absolute bottom-0 left-0 right-0 p-2 text-white text-xs">
              <p className="truncate">{photo.path.split(/[\\/]/).pop()}</p>
              <p className="text-gray-300">
                {photo.width} × {photo.height}
                {photo.is_raw && photo.raw_format && ` • ${photo.raw_format}`}
              </p>
            </div>
          </div>
        )}
        
        {/* Rating overlay (on hover) */}
        {!multiSelectMode && (
          <RatingOverlay
            photo={photo}
            onRatingChange={handleRatingChange}
            visible={showRatingOverlay}
          />
        )}
        
        {/* Tag tooltip (on hover) */}
        {!multiSelectMode && photo.tags && photo.tags.length > 0 && (
          <TagTooltip
            tags={photo.tags}
            maxVisible={3}
            visible={showTagTooltip}
            matchedTagIds={matchedTagIds}
          />
        )}
      </div>
    );
  },
  (prev, next) => 
    prev.photo.path === next.photo.path && 
    prev.photo.rating === next.photo.rating &&
    prev.photo.tags?.length === next.photo.tags?.length &&
    prev.isSelected === next.isSelected && 
    prev.multiSelectMode === next.multiSelectMode
);

PhotoThumbnail.displayName = 'PhotoThumbnail';
