import React from 'react';
import { Trash2, FolderPlus, X, CheckSquare } from 'lucide-react';

interface BatchOperationsToolbarProps {
  selectedCount: number;
  onDelete: () => void;
  onAddToAlbum: () => void;
  onClearSelection: () => void;
  onSelectAll: () => void;
}

export const BatchOperationsToolbar: React.FC<BatchOperationsToolbarProps> = ({
  selectedCount,
  onDelete,
  onAddToAlbum,
  onClearSelection,
  onSelectAll,
}) => {
  if (selectedCount === 0) {
    return null;
  }

  return (
    <div className="fixed bottom-6 left-1/2 -translate-x-1/2 bg-black/90 backdrop-blur-xl border border-white/20 rounded-xl px-6 py-4 shadow-2xl z-50">
      <div className="flex items-center gap-4">
        {/* Selection count */}
        <div className="text-white font-medium">
          {selectedCount} {selectedCount === 1 ? 'photo' : 'photos'} selected
        </div>

        {/* Divider */}
        <div className="w-px h-6 bg-white/20" />

        {/* Actions */}
        <div className="flex items-center gap-2">
          <button
            onClick={onSelectAll}
            className="flex items-center gap-2 bg-white/10 hover:bg-white/20 text-white px-4 py-2 rounded-lg transition-colors text-sm"
            title="Select all"
          >
            <CheckSquare className="w-4 h-4" />
            Select All
          </button>

          <button
            onClick={onAddToAlbum}
            className="flex items-center gap-2 bg-white/10 hover:bg-white/20 text-white px-4 py-2 rounded-lg transition-colors text-sm"
            title="Add to album"
          >
            <FolderPlus className="w-4 h-4" />
            Add to Album
          </button>

          <button
            onClick={onDelete}
            className="flex items-center gap-2 bg-red-600/90 hover:bg-red-600 text-white px-4 py-2 rounded-lg transition-colors text-sm"
            title="Delete selected"
          >
            <Trash2 className="w-4 h-4" />
            Delete
          </button>

          <button
            onClick={onClearSelection}
            className="flex items-center gap-2 bg-white/10 hover:bg-white/20 text-white px-4 py-2 rounded-lg transition-colors text-sm"
            title="Clear selection"
          >
            <X className="w-4 h-4" />
            Clear
          </button>
        </div>
      </div>
    </div>
  );
};
