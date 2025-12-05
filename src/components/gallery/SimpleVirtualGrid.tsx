import React, { useState, useEffect, useRef } from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';

interface SimpleVirtualGridProps {
  photos: Photo[];
  onPhotoClick?: (photo: Photo, index: number) => void;
  onPhotoContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  selectedPhotoPaths?: Set<string>;
  multiSelectMode?: boolean;
  onToggleSelect?: (photoPath: string) => void;
  matchedTagsByPhoto?: Map<string, string[]>; // Map of photo path to matched tag IDs
}

const ITEM_SIZE = 208; // 200px + 8px gap
const OVERSCAN = 10; // Render 10 extra rows above/below for smoother scrolling

export const SimpleVirtualGrid: React.FC<SimpleVirtualGridProps> = ({
  photos,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = new Set(),
  multiSelectMode = false,
  onToggleSelect,
  matchedTagsByPhoto = new Map(),
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [containerHeight, setContainerHeight] = useState(800);
  const [containerWidth, setContainerWidth] = useState(1200);
  const scrollRafRef = useRef<number | null>(null);

  // Update dimensions on mount and resize
  useEffect(() => {
    const updateDimensions = () => {
      if (containerRef.current) {
        setContainerHeight(containerRef.current.clientHeight);
        setContainerWidth(containerRef.current.clientWidth);
      }
    };

    updateDimensions();
    window.addEventListener('resize', updateDimensions);
    return () => window.removeEventListener('resize', updateDimensions);
  }, []);

  // Handle scroll with RAF throttling for better performance
  const handleScroll = (e: React.UIEvent<HTMLDivElement>) => {
    const scrollTop = e.currentTarget.scrollTop;
    
    // Cancel any pending RAF
    if (scrollRafRef.current !== null) {
      cancelAnimationFrame(scrollRafRef.current);
    }
    
    // Schedule update on next animation frame
    scrollRafRef.current = requestAnimationFrame(() => {
      setScrollTop(scrollTop);
      scrollRafRef.current = null;
    });
  };

  // Cleanup RAF on unmount
  useEffect(() => {
    return () => {
      if (scrollRafRef.current !== null) {
        cancelAnimationFrame(scrollRafRef.current);
      }
    };
  }, []);

  // Calculate grid dimensions
  const columnCount = Math.max(1, Math.floor(containerWidth / ITEM_SIZE));
  const rowCount = Math.ceil(photos.length / columnCount);
  const totalHeight = rowCount * ITEM_SIZE;

  // Calculate visible range
  const startRow = Math.max(0, Math.floor(scrollTop / ITEM_SIZE) - OVERSCAN);
  const endRow = Math.min(
    rowCount,
    Math.ceil((scrollTop + containerHeight) / ITEM_SIZE) + OVERSCAN
  );

  // Get visible items
  const visibleItems: Array<{ photo: Photo; index: number; row: number; col: number }> = [];
  for (let row = startRow; row < endRow; row++) {
    for (let col = 0; col < columnCount; col++) {
      const index = row * columnCount + col;
      if (index < photos.length) {
        visibleItems.push({
          photo: photos[index],
          index,
          row,
          col,
        });
      }
    }
  }

  return (
    <div
      ref={containerRef}
      onScroll={handleScroll}
      className="h-full overflow-y-auto"
      style={{ 
        position: 'relative',
        willChange: 'scroll-position',
        contain: 'layout style paint',
      }}
    >
      <div style={{ height: totalHeight, position: 'relative' }}>
        {visibleItems.map(({ photo, index, row, col }) => (
          <div
            key={photo.path}
            style={{
              position: 'absolute',
              top: row * ITEM_SIZE + 4,
              left: col * ITEM_SIZE + 4,
              width: ITEM_SIZE - 8,
              height: ITEM_SIZE - 8,
            }}
          >
            <PhotoThumbnail
              photo={photo}
              onClick={() => onPhotoClick?.(photo, index)}
              onContextMenu={onPhotoContextMenu}
              isSelected={selectedPhotoPaths.has(photo.path)}
              multiSelectMode={multiSelectMode}
              onToggleSelect={() => onToggleSelect?.(photo.path)}
              matchedTagIds={matchedTagsByPhoto.get(photo.path) || []}
            />
          </div>
        ))}
      </div>
    </div>
  );
};
