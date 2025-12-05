import React, { useState } from 'react';
import { X, Trash2, CheckCircle } from 'lucide-react';
import { Photo } from '../../types';
import { convertFileSrc } from '@tauri-apps/api/core';

interface DuplicateGroup {
  photos: Photo[];
  selectedToKeep: string; // Path of photo to keep
}

interface DuplicateReviewProps {
  duplicateGroups: string[][]; // Groups of photo paths
  photos: Photo[];
  onDelete: (pathsToDelete: string[]) => Promise<void>;
  onClose: () => void;
}

export const DuplicateReview: React.FC<DuplicateReviewProps> = ({
  duplicateGroups,
  photos,
  onDelete,
  onClose,
}) => {
  const [groups, setGroups] = useState<DuplicateGroup[]>(() =>
    duplicateGroups.map((paths) => ({
      photos: paths.map((path) => photos.find((p) => p.path === path)!).filter(Boolean),
      selectedToKeep: paths[0], // Default to first photo
    }))
  );
  const [deleting, setDeleting] = useState(false);

  const handleSelectToKeep = (groupIndex: number, photoPath: string) => {
    setGroups((prev) =>
      prev.map((group, idx) =>
        idx === groupIndex ? { ...group, selectedToKeep: photoPath } : group
      )
    );
  };

  const handleDeleteDuplicates = async () => {
    const totalToDelete = groups.reduce(
      (sum, group) => sum + (group.photos.length - 1),
      0
    );

    if (
      !confirm(
        `Delete ${totalToDelete} duplicate ${totalToDelete === 1 ? 'photo' : 'photos'}?\n\nThis will permanently delete the files from your computer.`
      )
    ) {
      return;
    }

    setDeleting(true);

    // Collect all paths to delete (everything except selected to keep)
    const pathsToDelete: string[] = [];
    groups.forEach((group) => {
      group.photos.forEach((photo) => {
        if (photo.path !== group.selectedToKeep) {
          pathsToDelete.push(photo.path);
        }
      });
    });

    try {
      await onDelete(pathsToDelete);
      onClose();
    } catch (error) {
      console.error('Failed to delete duplicates:', error);
      alert(`Failed to delete duplicates: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setDeleting(false);
    }
  };

  if (groups.length === 0) {
    return (
      <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
        <div className="bg-gray-900 rounded-lg shadow-xl p-8 max-w-md">
          <div className="text-center">
            <CheckCircle className="w-16 h-16 text-green-500 mx-auto mb-4" />
            <h2 className="text-2xl font-semibold text-white mb-2">No Duplicates Found</h2>
            <p className="text-gray-400 mb-6">Your photo library looks clean!</p>
            <button
              onClick={onClose}
              className="bg-white/90 hover:bg-white text-black px-6 py-2 rounded-lg transition-colors font-medium"
            >
              Close
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-6">
      <div className="bg-gray-900 rounded-lg shadow-xl w-full max-w-6xl max-h-[90vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-gray-800">
          <div>
            <h2 className="text-2xl font-semibold text-white">Review Duplicates</h2>
            <p className="text-gray-400 text-sm mt-1">
              Found {groups.length} {groups.length === 1 ? 'group' : 'groups'} of similar photos
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-gray-800 rounded-lg transition-colors text-gray-400 hover:text-white"
            aria-label="Close"
          >
            <X className="w-6 h-6" />
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-auto p-6 space-y-6">
          {groups.map((group, groupIndex) => (
            <div key={groupIndex} className="bg-gray-800 rounded-lg p-4">
              <h3 className="text-white font-medium mb-4">
                Group {groupIndex + 1} - {group.photos.length} similar photos
              </h3>
              <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4">
                {group.photos.map((photo) => (
                  <div
                    key={photo.path}
                    onClick={() => handleSelectToKeep(groupIndex, photo.path)}
                    className={`relative cursor-pointer rounded-lg overflow-hidden transition-all ${
                      group.selectedToKeep === photo.path
                        ? 'ring-4 ring-green-500'
                        : 'ring-2 ring-gray-700 hover:ring-white/50'
                    }`}
                  >
                    <img
                      src={convertFileSrc(photo.path)}
                      alt=""
                      className="w-full aspect-square object-cover"
                    />
                    {group.selectedToKeep === photo.path && (
                      <div className="absolute top-2 right-2 bg-green-500 rounded-full p-1">
                        <CheckCircle className="w-5 h-5 text-white" />
                      </div>
                    )}
                    <div className="absolute bottom-0 left-0 right-0 bg-gradient-to-t from-black/80 to-transparent p-2">
                      <p className="text-white text-xs truncate">{photo.path.split(/[\\/]/).pop()}</p>
                      <p className="text-gray-300 text-xs">
                        {photo.width} × {photo.height}
                      </p>
                    </div>
                  </div>
                ))}
              </div>
              <p className="text-gray-400 text-sm mt-3">
                Click a photo to keep it. Others will be deleted.
              </p>
            </div>
          ))}
        </div>

        {/* Footer */}
        <div className="p-6 border-t border-gray-800 flex gap-3">
          <button
            onClick={onClose}
            className="flex-1 bg-gray-700 hover:bg-gray-600 text-white px-4 py-2 rounded-lg transition-colors"
          >
            Cancel
          </button>
          <button
            onClick={handleDeleteDuplicates}
            disabled={deleting}
            className="flex-1 flex items-center justify-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-red-800 disabled:cursor-not-allowed text-white px-4 py-2 rounded-lg transition-colors font-medium"
          >
            <Trash2 className="w-4 h-4" />
            {deleting ? 'Deleting...' : `Delete ${groups.reduce((sum, g) => sum + (g.photos.length - 1), 0)} Duplicates`}
          </button>
        </div>
      </div>
    </div>
  );
};
