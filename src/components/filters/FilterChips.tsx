import React from 'react';
import { X } from 'lucide-react';

interface FilterChip {
  id: string;
  label: string;
  value: string;
  onRemove: () => void;
}

interface FilterChipsProps {
  filters: FilterChip[];
  onClearAll?: () => void;
}

/**
 * FilterChips - Display active filters as removable chips
 * Shows which filters are currently applied and allows removing them individually
 */
export const FilterChips: React.FC<FilterChipsProps> = ({ filters, onClearAll }) => {
  if (filters.length === 0) {
    return null;
  }

  return (
    <div className="flex items-center gap-2 flex-wrap">
      <span className="text-xs text-gray-400 font-medium">Active filters:</span>
      {filters.map((filter) => (
        <div
          key={filter.id}
          className="flex items-center gap-1.5 bg-white/10 hover:bg-white/15 text-white px-2.5 py-1 rounded-full text-xs transition-colors"
        >
          <span className="font-medium">{filter.label}:</span>
          <span>{filter.value}</span>
          <button
            onClick={filter.onRemove}
            className="hover:bg-white/20 rounded-full p-0.5 transition-colors"
            aria-label={`Remove ${filter.label} filter`}
          >
            <X className="w-3 h-3" />
          </button>
        </div>
      ))}
      {filters.length > 1 && onClearAll && (
        <button
          onClick={onClearAll}
          className="text-xs text-gray-400 hover:text-white underline transition-colors"
        >
          Clear all
        </button>
      )}
    </div>
  );
};
