import React, { useState } from 'react';
import { Plus, X } from 'lucide-react';

interface AlbumManagerProps {
  onCreateAlbum: (name: string) => Promise<void>;
}

export const AlbumManager: React.FC<AlbumManagerProps> = ({ onCreateAlbum }) => {
  const [showDialog, setShowDialog] = useState(false);
  const [albumName, setAlbumName] = useState('');
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleCreate = async () => {
    const trimmed = albumName.trim();
    if (!trimmed) {
      setError('Album name cannot be empty');
      return;
    }

    if (trimmed.length > 100) {
      setError('Album name too long (max 100 characters)');
      return;
    }

    try {
      setCreating(true);
      setError(null);
      await onCreateAlbum(trimmed);
      setAlbumName('');
      setShowDialog(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create album');
    } finally {
      setCreating(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleCreate();
    } else if (e.key === 'Escape') {
      setShowDialog(false);
      setAlbumName('');
      setError(null);
    }
  };

  const handleClose = () => {
    setShowDialog(false);
    setAlbumName('');
    setError(null);
  };

  return (
    <>
      <button
        onClick={() => setShowDialog(true)}
        className="w-full flex items-center justify-center gap-2 px-3 py-2 bg-gray-800 hover:bg-gray-700 text-gray-300 hover:text-white rounded-lg transition-colors text-sm border border-gray-700 hover:border-gray-600"
      >
        <Plus className="w-4 h-4" />
        <span>New Album</span>
      </button>

      {/* Create Album Dialog */}
      {showDialog && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
          <div className="bg-gray-800 rounded-lg p-6 max-w-md w-full">
            <div className="flex items-center justify-between mb-4">
              <h2 className="text-xl font-semibold text-white">Create New Album</h2>
              <button
                onClick={handleClose}
                className="p-1 hover:bg-gray-700 rounded transition-colors"
                aria-label="Close"
              >
                <X className="w-5 h-5 text-gray-400" />
              </button>
            </div>

            <div className="space-y-4">
              <div>
                <label htmlFor="album-name" className="block text-sm font-medium text-gray-300 mb-2">
                  Album Name
                </label>
                <input
                  id="album-name"
                  type="text"
                  value={albumName}
                  onChange={(e) => setAlbumName(e.target.value)}
                  onKeyDown={handleKeyDown}
                  placeholder="Enter album name..."
                  className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg border border-gray-600 focus:border-blue-500 focus:outline-none"
                  autoFocus
                  autoComplete="off"
                  maxLength={100}
                />
                <p className="text-xs text-gray-400 mt-1">
                  {albumName.length}/100 characters
                </p>
              </div>

              {error && (
                <div className="text-sm text-red-400 bg-red-900/20 p-3 rounded">
                  {error}
                </div>
              )}

              <div className="flex gap-3">
                <button
                  onClick={handleCreate}
                  disabled={creating || !albumName.trim()}
                  className="flex-1 px-4 py-2 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black rounded-lg transition-colors font-medium"
                >
                  {creating ? 'Creating...' : 'Create'}
                </button>
                <button
                  onClick={handleClose}
                  disabled={creating}
                  className="px-4 py-2 bg-gray-700 hover:bg-gray-600 disabled:bg-gray-600 disabled:cursor-not-allowed text-white rounded-lg transition-colors"
                >
                  Cancel
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </>
  );
};
