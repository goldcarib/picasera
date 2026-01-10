import React, { useMemo } from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';

interface JustifiedGalleryGridProps {
  photos: Photo[];
  loading?: boolean;
  onPhotoClick?: (photo: Photo, index: number) => void;
  onPhotoContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  selectedPhotoPaths?: Set<string>;
  multiSelectMode?: boolean;
  onToggleSelect?: (photoPath: string) => void;
  sidebarCollapsed?: boolean; // Track sidebar state for responsive width
  matchedTagsByPhoto?: Map<string, string[]>; // Map of photo path to matched tag IDs
}

interface LayoutRow {
  photos: Photo[];
  indices: number[];
  height: number;
}

/**
 * Justified Gallery Grid - Google Photos / Flickr style horizontal packing
 * Packs photos into rows of consistent height, maintaining aspect ratios
 */
export const JustifiedGalleryGrid: React.FC<JustifiedGalleryGridProps> = ({
  photos,
  loading = false,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = new Set(),
  multiSelectMode = false,
  onToggleSelect,
  sidebarCollapsed = false,
  matchedTagsByPhoto = new Map(),
}) => {
  // Calculate sidebar width based on collapsed state
  const sidebarWidth = sidebarCollapsed ? 64 : 256;
  const padding = 32; // Account for padding on both sides
  
  // Track container width for responsive layout
  const [containerWidth, setContainerWidth] = React.useState(
    typeof window !== 'undefined' ? window.innerWidth - sidebarWidth - padding : 1200
  );

  // Update container width on resize or sidebar state change with debouncing
  React.useEffect(() => {
    const handleResize = () => {
      setContainerWidth(window.innerWidth - sidebarWidth - padding);
    };

    // Update immediately when sidebar state changes
    handleResize();

    // Debounce resize events for better performance
    let resizeTimeout: number | null = null;
    const debouncedResize = () => {
      if (resizeTimeout !== null) {
        clearTimeout(resizeTimeout);
      }
      resizeTimeout = window.setTimeout(handleResize, 150);
    };

    window.addEventListener('resize', debouncedResize);
    return () => {
      window.removeEventListener('resize', debouncedResize);
      if (resizeTimeout !== null) {
        clearTimeout(resizeTimeout);
      }
    };
  }, [sidebarWidth, sidebarCollapsed]);

  // Calculate justified layout
  const rows = useMemo(() => {
    if (photos.length === 0) return [];

    const TARGET_ROW_HEIGHT = 200; // Target height for each row (reduced from 250)
    const GAP = 4; // Gap between photos (reduced from 8)
    const CONTAINER_WIDTH = containerWidth;

    const layoutRows: LayoutRow[] = [];
    let currentRow: Photo[] = [];
    let currentIndices: number[] = [];
    let currentRowWidth = 0;

    photos.forEach((photo, index) => {
      // Use aspect ratio if available, otherwise calculate from dimensions
      // Note: aspect_ratio might be 0, so we need to check explicitly
      const aspectRatio = (photo.aspect_ratio && photo.aspect_ratio > 0) 
        ? photo.aspect_ratio 
        : (photo.width && photo.height) 
          ? (photo.width / photo.height) 
          : 1.5; // Default to 3:2 ratio if no dimensions available
      const photoWidth = TARGET_ROW_HEIGHT * aspectRatio;

      // Check if adding this photo would exceed container width
      const projectedWidth = currentRowWidth + photoWidth + (currentRow.length > 0 ? GAP : 0);

      if (projectedWidth > CONTAINER_WIDTH && currentRow.length > 0) {
        // Finalize current row
        const totalGaps = (currentRow.length - 1) * GAP;
        const availableWidth = CONTAINER_WIDTH - totalGaps;
        const scaleFactor = availableWidth / currentRowWidth;
        const finalHeight = TARGET_ROW_HEIGHT * scaleFactor;

        layoutRows.push({
          photos: currentRow,
          indices: currentIndices,
          height: finalHeight,
        });

        // Start new row
        currentRow = [photo];
        currentIndices = [index];
        currentRowWidth = photoWidth;
      } else {
        // Add to current row
        currentRow.push(photo);
        currentIndices.push(index);
        currentRowWidth += photoWidth + (currentRow.length > 1 ? GAP : 0);
      }
    });

    // Add last row (may be shorter)
    if (currentRow.length > 0) {
      layoutRows.push({
        photos: currentRow,
        indices: currentIndices,
        height: TARGET_ROW_HEIGHT, // Keep original height for last row
      });
    }

    return layoutRows;
  }, [photos, containerWidth]);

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
        </div>
      </div>
    );
  }

  return (
    <div className="p-4 space-y-1 resize-optimized">
      {rows.map((row, rowIndex) => (
        <div key={rowIndex} className="flex gap-1" style={{ height: `${row.height}px` }}>
          {row.photos.map((photo, photoIndex) => {
            const index = row.indices[photoIndex];
            const aspectRatio = (photo.aspect_ratio && photo.aspect_ratio > 0) 
              ? photo.aspect_ratio 
              : (photo.width && photo.height) 
                ? (photo.width / photo.height) 
                : 1.5;
            const width = row.height * aspectRatio;

            return (
              <div
                key={photo.path}
                style={{
                  width: `${width}px`,
                  height: `${row.height}px`,
                  flexShrink: 0,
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
            );
          })}
        </div>
      ))}
    </div>
  );
};
