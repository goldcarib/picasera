import React from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';
import { SimpleVirtualGrid } from './SimpleVirtualGrid';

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
const VIRTUAL_SCROLL_THRESHOLD = 100;

export const GalleryGrid: React.FC<GalleryGridProps> = ({
  photos,
  loading = false,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = new Set(),
  multiSelectMode = false,
  onToggleSelect,
  matchedTagsByPhoto = new Map(),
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

  // Use virtual scrolling for large libraries
  if (photos.length > VIRTUAL_SCROLL_THRESHOLD) {
    return (
      <SimpleVirtualGrid 
        photos={photos} 
        onPhotoClick={onPhotoClick} 
        onPhotoContextMenu={onPhotoContextMenu}
        selectedPhotoPaths={selectedPhotoPaths}
        multiSelectMode={multiSelectMode}
        onToggleSelect={onToggleSelect}
        matchedTagsByPhoto={matchedTagsByPhoto}
      />
    );
  }

  // Use regular grid for small libraries
  return (
    <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-8 gap-2 p-4">
      {photos.map((photo, index) => (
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
};
