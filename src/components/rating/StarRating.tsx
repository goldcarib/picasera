import React, { useState } from 'react';
import { Star } from 'lucide-react';

interface StarRatingProps {
  rating: number;              // Current rating (0-5)
  onChange?: (rating: number) => void;  // Callback when rating changes
  readonly?: boolean;          // Display only, no interaction
  size?: 'small' | 'medium' | 'large';
  showCount?: boolean;         // Show number next to stars
  hoverPreview?: boolean;      // Show preview on hover
}

export const StarRating: React.FC<StarRatingProps> = ({
  rating,
  onChange,
  readonly = false,
  size = 'medium',
  showCount = false,
  hoverPreview = true
}) => {
  const [hoverRating, setHoverRating] = useState<number | null>(null);
  
  const sizeClasses = {
    small: 'w-3 h-3',
    medium: 'w-4 h-4',
    large: 'w-6 h-6'
  };
  
  const displayRating = hoverRating !== null ? hoverRating : rating;
  
  const handleStarClick = (e: React.MouseEvent, starIndex: number) => {
    if (readonly || !onChange) return;
    
    // Stop propagation to prevent triggering parent click handlers
    e.stopPropagation();
    
    // If clicking the same star as current rating, clear the rating
    const newRating = starIndex === rating ? 0 : starIndex;
    onChange(newRating);
  };
  
  const handleStarHover = (starIndex: number) => {
    if (readonly || !hoverPreview) return;
    setHoverRating(starIndex);
  };
  
  const handleMouseLeave = () => {
    if (readonly || !hoverPreview) return;
    setHoverRating(null);
  };
  
  return (
    <div className="flex items-center gap-1" onMouseLeave={handleMouseLeave}>
      {[1, 2, 3, 4, 5].map((starIndex) => {
        const isFilled = starIndex <= displayRating;
        const isHovering = hoverRating !== null && starIndex <= hoverRating;
        
        return (
          <button
            key={starIndex}
            type="button"
            disabled={readonly}
            className={`
              ${readonly ? 'cursor-default' : 'cursor-pointer hover:scale-110'}
              transition-all duration-150 ease-in-out
              ${!readonly ? 'focus:outline-none focus:ring-2 focus:ring-yellow-400 focus:ring-opacity-50 rounded' : ''}
            `}
            onClick={(e) => handleStarClick(e, starIndex)}
            onMouseEnter={() => handleStarHover(starIndex)}
            aria-label={`Rate ${starIndex} star${starIndex !== 1 ? 's' : ''}`}
          >
            <Star
              className={`
                ${sizeClasses[size]}
                transition-colors duration-150
                ${
                  isFilled
                    ? isHovering
                      ? 'text-yellow-300 fill-yellow-300'  // Lighter when hovering
                      : 'text-yellow-400 fill-yellow-400'  // Gold when filled
                    : isHovering
                    ? 'text-yellow-300 fill-yellow-300'    // Light gold when hovering empty
                    : 'text-gray-400 fill-transparent'     // Gray when empty
                }
              `}
            />
          </button>
        );
      })}
      
      {showCount && (
        <span className={`
          ml-2 text-gray-400
          ${size === 'small' ? 'text-xs' : size === 'large' ? 'text-base' : 'text-sm'}
        `}>
          {rating > 0 ? `${rating}/5` : 'Unrated'}
        </span>
      )}
    </div>
  );
};
