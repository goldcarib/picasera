import React from 'react';
import { X } from 'lucide-react';

interface TagChipProps {
  tag: string;
  category?: string;
  onRemove?: () => void;
  onClick?: () => void;
  size?: 'small' | 'medium';
}

// Category color mapping for visual distinction
const getCategoryColor = (category?: string): string => {
  if (!category) return 'bg-neutral-700 text-neutral-200';
  
  switch (category.toLowerCase()) {
    case 'people':
      return 'bg-blue-900/50 text-blue-200 border-blue-700/50';
    case 'places':
      return 'bg-green-900/50 text-green-200 border-green-700/50';
    case 'events':
      return 'bg-purple-900/50 text-purple-200 border-purple-700/50';
    case 'things':
      return 'bg-orange-900/50 text-orange-200 border-orange-700/50';
    case 'activities':
      return 'bg-pink-900/50 text-pink-200 border-pink-700/50';
    case 'other':
      return 'bg-neutral-700 text-neutral-200 border-neutral-600';
    default:
      return 'bg-neutral-700 text-neutral-200 border-neutral-600';
  }
};

export const TagChip: React.FC<TagChipProps> = ({
  tag,
  category,
  onRemove,
  onClick,
  size = 'medium',
}) => {
  const colorClass = getCategoryColor(category);
  const isClickable = !!onClick;
  const isEditable = !!onRemove;
  
  // Size-specific classes
  const sizeClasses = size === 'small' 
    ? 'px-2 py-0.5 text-xs'
    : 'px-3 py-1 text-sm';
  
  const iconSize = size === 'small' ? 'w-3 h-3' : 'w-4 h-4';

  return (
    <div
      className={`
        inline-flex items-center gap-1.5 rounded-full border
        ${colorClass}
        ${sizeClasses}
        ${isClickable ? 'cursor-pointer hover:opacity-80 transition-opacity' : ''}
      `}
      onClick={isClickable && !isEditable ? onClick : undefined}
    >
      <span className="font-medium">
        {tag}
      </span>
      
      {category && (
        <span className="text-xs opacity-75">
          ({category})
        </span>
      )}
      
      {isEditable && (
        <button
          onClick={(e) => {
            e.stopPropagation();
            onRemove();
          }}
          className="hover:bg-white/10 rounded-full p-0.5 transition-colors"
          aria-label={`Remove ${tag} tag`}
        >
          <X className={iconSize} />
        </button>
      )}
    </div>
  );
};
