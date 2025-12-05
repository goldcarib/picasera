import React from 'react';
import Masonry, { ResponsiveMasonry } from 'react-responsive-masonry';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';

interface MasonryGalleryGridProps {
  photos: Photo[];
  loading?: boolean;
  onPhotoClick?: (photo: Photo, index: number) => void;
  onPhotoContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  selectedPhotoPaths?: Set<string>;
  multiSelectMode?: boolean;
  onToggleSelect?: (photoPath: string) => void;
}

// Threshold for using masonry - above this, performance degrades
const MASONRY_THRESHOLD = 500;

export const MasonryGalleryGrid: React.FC<MasonryGalleryGridProps> = ({
  photos,
  loading = false,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = new Set(),
  multiSelectMode = false,
  onToggleSelect,
}) => {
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

  // For large libraries, fall back to regular grid to avoid performance issues
  if (photos.length > MASONRY_THRESHOLD) {
    return (
      <div className="p-4">
        <div className="text-center text-yellow-500 mb-4 text-sm">
          ⚠️ Masonry layout is limited to {MASONRY_THRESHOLD} photos for performance. Showing grid layout.
        </div>
        <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-8 gap-2">
          {photos.map((photo, index) => (
            <PhotoThumbnail
              key={photo.path}
              photo={photo}
              onClick={() => onPhotoClick?.(photo, index)}
              onContextMenu={onPhotoContextMenu}
              isSelected={selectedPhotoPaths.has(photo.path)}
              multiSelectMode={multiSelectMode}
              onToggleSelect={() => onToggleSelect?.(photo.path)}
            />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="p-4">
      <ResponsiveMasonry
        columnsCountBreakPoints={{ 350: 2, 750: 3, 900: 4, 1200: 5, 1536: 6, 1920: 8 }}
      >
        <Masonry gutter="8px">
          {photos.map((photo, index) => (
            <PhotoThumbnail
              key={photo.path}
              photo={photo}
              onClick={() => onPhotoClick?.(photo, index)}
              onContextMenu={onPhotoContextMenu}
              isSelected={selectedPhotoPaths.has(photo.path)}
              multiSelectMode={multiSelectMode}
              onToggleSelect={() => onToggleSelect?.(photo.path)}
            />
          ))}
        </Masonry>
      </ResponsiveMasonry>
    </div>
  );
};
