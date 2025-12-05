import React from 'react';
import { StarRating } from './StarRating';
import { Photo } from '../../types';

interface RatingOverlayProps {
  photo: Photo;
  onRatingChange: (rating: number) => void;
  visible: boolean;
}

export const RatingOverlay: React.FC<RatingOverlayProps> = ({
  photo,
  onRatingChange,
  visible
}) => {
  if (!visible) return null;
  
  const handleClick = (e: React.MouseEvent) => {
    // Stop propagation to prevent opening the photo
    e.stopPropagation();
  };
  
  return (
    <div 
      className="
        absolute top-2 right-2 z-20
        transition-opacity duration-200 ease-in-out
      "
      onClick={handleClick}
    >
      <div className="
        bg-black bg-opacity-20 
        rounded-lg 
        px-3 py-2
        shadow-lg
        backdrop-blur-sm
      ">
        <StarRating
          rating={photo.rating}
          onChange={onRatingChange}
          size="medium"
          hoverPreview={true}
        />
      </div>
    </div>
  );
};
