import React, { useEffect, useState } from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';
// @ts-ignore - react-window has complex module structure
import ReactWindow from 'react-window';

interface VirtualGalleryGridProps {
  photos: Photo[];
  onPhotoClick?: (photo: Photo, index: number) => void;
}

const COLUMN_WIDTH = 200;
const ROW_HEIGHT = 200;
const GUTTER_SIZE = 8;

export const VirtualGalleryGrid: React.FC<VirtualGalleryGridProps> = ({
  photos,
  onPhotoClick,
}) => {
  const [dimensions, setDimensions] = useState({ 
    width: window.innerWidth, 
    height: window.innerHeight - 200 
  });

  // Update dimensions on window resize
  useEffect(() => {
    const handleResize = () => {
      setDimensions({
        width: window.innerWidth,
        height: window.innerHeight - 200,
      });
    };

    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, []);

  const columnCount = Math.max(1, Math.floor(dimensions.width / (COLUMN_WIDTH + GUTTER_SIZE)));
  const rowCount = Math.ceil(photos.length / columnCount);

  // Cell renderer for react-window
  const Cell = ({ columnIndex, rowIndex, style }: any) => {
    const index = rowIndex * columnCount + columnIndex;
    
    if (index >= photos.length) {
      return null;
    }

    const photo = photos[index];

    return (
      <div
        style={{
          ...style,
          left: (style.left as number) + GUTTER_SIZE / 2,
          top: (style.top as number) + GUTTER_SIZE / 2,
          width: (style.width as number) - GUTTER_SIZE,
          height: (style.height as number) - GUTTER_SIZE,
        }}
      >
        <PhotoThumbnail
          photo={photo}
          onClick={() => onPhotoClick?.(photo, index)}
        />
      </div>
    );
  };

  // Access FixedSizeGrid from the default export
  const FixedSizeGrid = (ReactWindow as any)?.FixedSizeGrid || (ReactWindow as any);

  if (!FixedSizeGrid) {
    console.error('FixedSizeGrid not found in react-window');
    return (
      <div className="flex items-center justify-center min-h-[400px]">
        <div className="text-center text-red-400">
          <p>Error loading virtual grid component</p>
        </div>
      </div>
    );
  }

  return (
    <div className="w-full">
      <FixedSizeGrid
        columnCount={columnCount}
        columnWidth={COLUMN_WIDTH + GUTTER_SIZE}
        height={dimensions.height}
        rowCount={rowCount}
        rowHeight={ROW_HEIGHT + GUTTER_SIZE}
        width={dimensions.width}
        overscanRowCount={2}
      >
        {Cell}
      </FixedSizeGrid>
    </div>
  );
};
