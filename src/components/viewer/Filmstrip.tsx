import React, { useRef, useEffect } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { Photo } from '../../types';
import { VIEWER_Z_INDEX } from './zIndexConstants';

interface FilmstripProps {
  photos: Photo[];
  currentIndex: number;
  onSelectPhoto: (index: number) => void;
  visible: boolean;
}

export const Filmstrip: React.FC<FilmstripProps> = ({
  photos,
  currentIndex,
  onSelectPhoto,
  visible,
}) => {
  const filmstripRef = useRef<HTMLDivElement>(null);
  const currentThumbnailRef = useRef<HTMLButtonElement>(null);

  // Auto-scroll to keep current photo centered
  useEffect(() => {
    if (currentThumbnailRef.current && filmstripRef.current) {
      const thumbnail = currentThumbnailRef.current;
      const container = filmstripRef.current;
      
      const thumbnailLeft = thumbnail.offsetLeft;
      const thumbnailWidth = thumbnail.offsetWidth;
      const containerWidth = container.offsetWidth;
      
      // Center the current thumbnail
      const scrollPosition = thumbnailLeft - (containerWidth / 2) + (thumbnailWidth / 2);
      
      container.scrollTo({
        left: scrollPosition,
        behavior: 'smooth',
      });
    }
  }, [currentIndex]);

  // Handle scroll wheel for horizontal scrolling
  useEffect(() => {
    const container = filmstripRef.current;
    if (!container) return;

    const handleWheel = (e: WheelEvent) => {
      // Prevent default vertical scroll
      e.preventDefault();
      
      // Scroll horizontally based on wheel delta
      // Use deltaY for vertical wheel, deltaX for horizontal wheel/trackpad
      const scrollAmount = e.deltaY !== 0 ? e.deltaY : e.deltaX;
      
      container.scrollBy({
        left: scrollAmount,
        behavior: 'auto', // Instant scroll for responsive feel
      });
    };

    container.addEventListener('wheel', handleWheel, { passive: false });
    
    return () => {
      container.removeEventListener('wheel', handleWheel);
    };
  }, []);

  // Calculate visible range - show more photos for smoother infinite scroll feel
  const visibleRange = 20; // Increased from 10 to 20 for better buffering
  const startIndex = Math.max(0, currentIndex - visibleRange);
  const endIndex = Math.min(photos.length, currentIndex + visibleRange + 1);
  const visiblePhotos = photos.slice(startIndex, endIndex);

  return (
    <div
      className={`absolute bottom-0 left-0 right-0 bg-gradient-to-t from-black/80 via-black/60 to-transparent backdrop-blur-md transition-all duration-300 ease-in-out ${
        visible ? 'translate-y-0 opacity-100' : 'translate-y-full opacity-0 pointer-events-none'
      }`}
      style={{ zIndex: VIEWER_Z_INDEX.CROP_CONTROLS }}
    >
      <div
        ref={filmstripRef}
        className="filmstrip-scroll flex gap-2 p-4 overflow-x-auto"
      >
        {visiblePhotos.map((photo, idx) => {
          const actualIndex = startIndex + idx;
          const isCurrent = actualIndex === currentIndex;
          
          return (
            <button
              key={photo.path}
              ref={isCurrent ? currentThumbnailRef : null}
              onClick={() => onSelectPhoto(actualIndex)}
              className={`flex-shrink-0 relative group transition-all duration-200 rounded ${
                isCurrent
                  ? 'ring-2 ring-white scale-110 z-10'
                  : 'ring-1 ring-white/20 hover:ring-white/60 hover:scale-105'
              }`}
              style={{
                width: '120px',
                height: '80px',
              }}
            >
              <img
                src={convertFileSrc(photo.path)}
                alt=""
                className="w-full h-full object-cover rounded"
                loading="lazy"
              />
              {isCurrent && (
                <div className="absolute inset-0 bg-white/10 rounded pointer-events-none" />
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
};
