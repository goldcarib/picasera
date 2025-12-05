import React from 'react';
import { Tag } from '../../types';
import { TagChip } from './TagChip';

interface TagTooltipProps {
  tags: Tag[];
  maxVisible?: number;
  visible: boolean;
  matchedTagIds?: string[]; // IDs of tags that match the current search query
}

export const TagTooltip: React.FC<TagTooltipProps> = ({
  tags,
  maxVisible = 3,
  visible,
  matchedTagIds = []
}) => {
  if (!visible || tags.length === 0) return null;

  // Prioritize matched tags to show them first
  const sortedTags = [...tags].sort((a, b) => {
    const aMatched = matchedTagIds.includes(a.id);
    const bMatched = matchedTagIds.includes(b.id);
    if (aMatched && !bMatched) return -1;
    if (!aMatched && bMatched) return 1;
    return 0;
  });

  const visibleTags = sortedTags.slice(0, maxVisible);
  const remainingCount = tags.length - maxVisible;

  return (
    <div className="absolute bottom-2 left-2 z-10">
      <div className="bg-black/70 backdrop-blur-sm rounded-lg px-3 py-2 border border-white/20 shadow-lg">
        <div className="flex flex-wrap gap-1.5 items-center">
          {visibleTags.map((tag) => {
            const isMatched = matchedTagIds.includes(tag.id);
            return (
              <div
                key={tag.id}
                className={isMatched ? 'ring-2 ring-blue-400 rounded-full' : ''}
              >
                <TagChip
                  tag={tag.name}
                  category={tag.category}
                  size="small"
                />
              </div>
            );
          })}
          {remainingCount > 0 && (
            <span className="text-xs text-neutral-400">
              +{remainingCount} more
            </span>
          )}
        </div>
      </div>
    </div>
  );
};
