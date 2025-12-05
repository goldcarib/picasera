import React, { useState } from 'react';
import { X, Folder, Plus } from 'lucide-react';
import { Album } from '../../types';

interface AlbumPickerDialogProps {
  albums: Album[];
  onSelect: (albumId: string) => void;
  onCreateNew: (name: string) => void;
  onClose: () => void;
}

export const AlbumPickerDialog: React.FC<AlbumPickerDialogProps> = ({
  albums,
  onSelect,
  onCreateNew,
  onClose,
}) => {
  const [showCreateNew, setShowCreateNew] = useState(false);
  const [newAlbumName, setNewAlbumName] = useState('');
  const [error, setError] = useState<string | null>(null);

  const handleSelectAlbum = (albumId: string) => {
    onSelect(albumId);
    onClose();
  };

  const handleCreateNew = () => {
    const trimmed = newAlbumName.trim();
    if (!trimmed) {
      setError('Album name cannot be empty');
      return;
    }

    if (trimmed.length > 100) {
      setError('Album name too long (max 100 characters)');
      return;
    }

    onCreateNew(trimmed);
    setNewAlbumName('');
    setShowCreateNew(false);
    onClose();
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleCreateNew();
    } else if (e.key === 'Escape') {
      if (showCreateNew) {
        setShowCreateNew(false);
        setNewAlbumName('');
        setError(null);
      } else {
        onClose();
      }
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-[60] p-4">
      <div className="bg-black/40 backdrop-blur-xl border border-white/10 rounded-xl p-6 max-w-md w-full max-h-[80vh] flex flex-col shadow-2xl">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-xl font-semibold text-white">Add to Album</h2>
          <button
            onClick={onClose}
            className="p-1 hover:bg-white/10 rounded transition-colors"
            aria-label="Close"
          >
            <X className="w-5 h-5 text-gray-400 hover:text-white" />
          </button>
        </div>

        {!showCreateNew ? (
          <>
            {/* Album list */}
            <div className="flex-1 overflow-y-auto mb-4 space-y-2">
              {albums.length === 0 ? (
                <div className="text-center text-gray-400 py-8">
                  <p className="mb-2">No albums yet</p>
                  <p className="text-sm">Create your first album below</p>
                </div>
              ) : (
                albums.map((album) => (
                  <button
                    key={album.id}
                    onClick={() => handleSelectAlbum(album.id)}
                    className="w-full flex items-center gap-3 p-3 bg-white/5 hover:bg-white/10 border border-white/10 rounded-lg transition-colors text-left"
                  >
                    <Folder className="w-5 h-5 text-gray-400 flex-shrink-0" />
                    <div className="flex-1 min-w-0">
                      <p className="font-medium text-white truncate">{album.name}</p>
                      <p className="text-xs text-gray-400">
                        {album.photo_paths.length} {album.photo_paths.length === 1 ? 'photo' : 'photos'}
                      </p>
                    </div>
                  </button>
                ))
              )}
            </div>

            {/* Create new album button */}
            <button
              onClick={() => setShowCreateNew(true)}
              className="w-full flex items-center justify-center gap-2 px-4 py-2 bg-white/90 hover:bg-white text-black rounded-lg transition-colors font-medium"
            >
              <Plus className="w-4 h-4" />
              <span>Create New Album</span>
            </button>
          </>
        ) : (
          <>
            {/* Create new album form */}
            <div className="space-y-4">
              <div>
                <label htmlFor="new-album-name" className="block text-sm font-medium text-gray-300 mb-2">
                  Album Name
                </label>
                <input
                  id="new-album-name"
                  type="text"
                  value={newAlbumName}
                  onChange={(e) => setNewAlbumName(e.target.value)}
                  onKeyDown={handleKeyDown}
                  placeholder="Enter album name..."
                  className="w-full px-3 py-2 bg-white/5 text-white rounded-lg border border-white/20 focus:border-white/40 focus:outline-none"
                  autoFocus
                  autoComplete="off"
                  maxLength={100}
                />
                <p className="text-xs text-gray-400 mt-1">
                  {newAlbumName.length}/100 characters
                </p>
              </div>

              {error && (
                <div className="text-sm text-red-400 bg-red-900/20 p-3 rounded">
                  {error}
                </div>
              )}

              <div className="flex gap-3">
                <button
                  onClick={handleCreateNew}
                  disabled={!newAlbumName.trim()}
                  className="flex-1 px-4 py-2 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black rounded-lg transition-colors font-medium"
                >
                  Create & Add
                </button>
                <button
                  onClick={() => {
                    setShowCreateNew(false);
                    setNewAlbumName('');
                    setError(null);
                  }}
                  className="px-4 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors"
                >
                  Cancel
                </button>
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
