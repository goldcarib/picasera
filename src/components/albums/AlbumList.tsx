import React, { useState, useRef, useEffect, useMemo } from 'react';
import { Album } from '../../types';
import { Folder, MoreVertical, Pencil, Trash2, ChevronRight, ChevronDown } from 'lucide-react';

interface AlbumListProps {
  albums: Album[];
  selectedAlbumId: string | null;
  expandedAlbumIds: Set<string>;
  onSelectAlbum: (albumId: string | null) => void;
  onDeleteAlbum: (albumId: string) => void;
  onRenameAlbum?: (albumId: string, newName: string) => void;
  onDrop?: (albumId: string, photoPath: string) => void;
  onToggleExpand?: (albumId: string) => void;
}

export const AlbumList: React.FC<AlbumListProps> = ({
  albums,
  selectedAlbumId,
  expandedAlbumIds,
  onSelectAlbum,
  onDeleteAlbum,
  onRenameAlbum,
  onDrop,
  onToggleExpand,
}) => {
  const [dragOverAlbumId, setDragOverAlbumId] = useState<string | null>(null);
  const [deletingAlbumId, setDeletingAlbumId] = useState<string | null>(null);
  const [editingAlbumId, setEditingAlbumId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState('');
  const [contextMenuAlbumId, setContextMenuAlbumId] = useState<string | null>(null);
  const contextMenuRef = useRef<HTMLDivElement>(null);
  const editInputRef = useRef<HTMLInputElement>(null);

  // Close context menu when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (contextMenuRef.current && !contextMenuRef.current.contains(event.target as Node)) {
        setContextMenuAlbumId(null);
      }
    };

    if (contextMenuAlbumId) {
      document.addEventListener('mousedown', handleClickOutside);
      return () => document.removeEventListener('mousedown', handleClickOutside);
    }
  }, [contextMenuAlbumId]);

  // Focus input when editing starts
  useEffect(() => {
    if (editingAlbumId && editInputRef.current) {
      editInputRef.current.focus();
      editInputRef.current.select();
    }
  }, [editingAlbumId]);

  const handleDragOver = (e: React.DragEvent, albumId: string) => {
    e.preventDefault();
    e.stopPropagation();
    e.dataTransfer.dropEffect = 'copy'; // Show copy cursor instead of blocked
    console.log('Drag over album:', albumId, 'dropEffect:', e.dataTransfer.dropEffect);
    setDragOverAlbumId(albumId);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOverAlbumId(null);
  };

  const handleDrop = (e: React.DragEvent, albumId: string) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOverAlbumId(null);

    const photoPath = e.dataTransfer.getData('photo-path');
    console.log('Drop event - photoPath:', photoPath, 'albumId:', albumId);
    if (photoPath && onDrop) {
      console.log('Calling onDrop handler');
      onDrop(albumId, photoPath);
    } else {
      console.warn('Drop failed - photoPath:', photoPath, 'onDrop:', !!onDrop);
    }
  };

  const handleContextMenu = (e: React.MouseEvent, albumId: string) => {
    e.preventDefault();
    e.stopPropagation();
    setContextMenuAlbumId(contextMenuAlbumId === albumId ? null : albumId);
  };

  const handleStartEdit = (album: Album) => {
    setEditingAlbumId(album.id);
    setEditingName(album.name);
    setContextMenuAlbumId(null);
  };

  const handleCancelEdit = () => {
    setEditingAlbumId(null);
    setEditingName('');
  };

  const handleSaveEdit = (albumId: string) => {
    const trimmed = editingName.trim();
    if (trimmed && trimmed !== albums.find(a => a.id === albumId)?.name) {
      onRenameAlbum?.(albumId, trimmed);
    }
    setEditingAlbumId(null);
    setEditingName('');
  };

  const handleEditKeyDown = (e: React.KeyboardEvent, albumId: string) => {
    if (e.key === 'Enter') {
      handleSaveEdit(albumId);
    } else if (e.key === 'Escape') {
      handleCancelEdit();
    }
  };

  const handleStartDelete = (albumId: string) => {
    setDeletingAlbumId(albumId);
    setContextMenuAlbumId(null);
  };

  const confirmDelete = (albumId: string) => {
    onDeleteAlbum(albumId);
    setDeletingAlbumId(null);
  };

  const cancelDelete = () => {
    setDeletingAlbumId(null);
  };

  // Organize albums into tree structure
  const albumTree = useMemo(() => {
    // Separate root albums (no parent) from child albums
    const rootAlbums = albums.filter(a => !a.parent_id);
    const childAlbums = albums.filter(a => a.parent_id);
    
    // Build a map of parent_id -> children
    const childrenMap = new Map<string, Album[]>();
    childAlbums.forEach(album => {
      const parentId = album.parent_id!;
      if (!childrenMap.has(parentId)) {
        childrenMap.set(parentId, []);
      }
      childrenMap.get(parentId)!.push(album);
    });
    
    // Sort children by name
    childrenMap.forEach(children => {
      children.sort((a, b) => a.name.localeCompare(b.name));
    });
    
    // Sort root albums by name
    rootAlbums.sort((a, b) => a.name.localeCompare(b.name));
    
    return { rootAlbums, childrenMap };
  }, [albums]);

  // Recursive component to render album with children
  const renderAlbum = (album: Album, depth: number = 0) => {
    const hasChildren = albumTree.childrenMap.has(album.id);
    const isExpanded = expandedAlbumIds.has(album.id);
    const children = hasChildren ? albumTree.childrenMap.get(album.id)! : [];
    
    return (
      <div key={album.id}>
        <div 
          className="relative group"
          onDragOver={(e) => handleDragOver(e, album.id)}
          onDragLeave={handleDragLeave}
          onDrop={(e) => handleDrop(e, album.id)}
          style={{ marginLeft: `${depth * 20}px` }}
        >
          {editingAlbumId === album.id ? (
            /* Inline edit mode */
            <div className="w-full p-3 bg-gray-800 rounded-lg border-2 border-white/40">
              <div className="flex items-center gap-2">
                <Folder className="w-5 h-5 flex-shrink-0 text-gray-400" />
                <input
                  ref={editInputRef}
                  type="text"
                  value={editingName}
                  onChange={(e) => setEditingName(e.target.value)}
                  onKeyDown={(e) => handleEditKeyDown(e, album.id)}
                  onBlur={() => handleSaveEdit(album.id)}
                  className="flex-1 bg-gray-700 text-white px-2 py-1 rounded text-sm focus:outline-none focus:ring-1 focus:ring-white/40"
                  autoComplete="off"
                  maxLength={100}
                />
              </div>
            </div>
          ) : (
            /* Normal display mode */
            <button
              onClick={() => onSelectAlbum(album.id)}
              onContextMenu={(e) => handleContextMenu(e, album.id)}
              className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 focus:ring-offset-2 focus:ring-offset-gray-800 ${
                selectedAlbumId === album.id
                  ? 'bg-white/30 text-white border-2 border-white/30'
                  : dragOverAlbumId === album.id
                  ? 'bg-white/10 border-2 border-white/40 text-white'
                  : 'bg-gray-700/50 text-gray-300 hover:bg-gray-700 hover:text-white border-2 border-transparent'
              }`}
            >
              <div className="flex items-center gap-2 flex-1 min-w-0">
                {/* Expand/collapse button for albums with children */}
                {hasChildren ? (
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      onToggleExpand?.(album.id);
                    }}
                    className="p-0.5 hover:bg-white/10 rounded transition-colors flex-shrink-0"
                  >
                    {isExpanded ? (
                      <ChevronDown className="w-4 h-4" />
                    ) : (
                      <ChevronRight className="w-4 h-4" />
                    )}
                  </button>
                ) : (
                  <div className="w-5" /> /* Spacer for alignment */
                )}
                <Folder className="w-5 h-5 flex-shrink-0" />
                <div className="flex-1 min-w-0 text-left">
                  <p className="font-medium truncate">{album.name}</p>
                  <p className="text-xs opacity-70">
                    {album.photo_paths.length} {album.photo_paths.length === 1 ? 'photo' : 'photos'}
                  </p>
                </div>
              </div>
              <div
                onClick={(e) => {
                  e.stopPropagation();
                  handleContextMenu(e, album.id);
                }}
                onContextMenu={(e) => {
                  e.stopPropagation();
                  handleContextMenu(e, album.id);
                }}
                className="p-1.5 opacity-0 group-hover:opacity-100 hover:bg-white/10 rounded transition-all flex-shrink-0 cursor-pointer"
                aria-label="Album options"
                role="button"
                tabIndex={0}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.preventDefault();
                    e.stopPropagation();
                    handleContextMenu(e as any, album.id);
                  }
                }}
              >
                <MoreVertical className="w-4 h-4" />
              </div>
            </button>
          )}

          {/* Context menu */}
          {contextMenuAlbumId === album.id && (
            <div
              ref={contextMenuRef}
              className="absolute right-0 top-full mt-1 bg-gray-800 border border-gray-700 rounded-lg shadow-lg z-20 py-1 min-w-[140px]"
            >
              <button
                onClick={() => handleStartEdit(album)}
                className="w-full flex items-center gap-2 px-3 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
              >
                <Pencil className="w-4 h-4" />
                <span>Rename</span>
              </button>
              <button
                onClick={() => handleStartDelete(album.id)}
                className="w-full flex items-center gap-2 px-3 py-2 text-sm text-red-400 hover:bg-red-500/20 hover:text-red-300 transition-colors"
              >
                <Trash2 className="w-4 h-4" />
                <span>Delete</span>
              </button>
            </div>
          )}

          {/* Delete confirmation */}
          {deletingAlbumId === album.id && (
            <div className="absolute inset-0 bg-black/90 backdrop-blur-md rounded-lg flex flex-col items-center justify-center p-3 z-10 border border-white/10">
              <p className="text-sm text-white mb-3 text-center">Delete "{album.name}"?</p>
              <div className="flex gap-2">
                <button
                  onClick={cancelDelete}
                  className="px-3 py-1.5 bg-white/10 hover:bg-white/20 text-white text-sm rounded-lg transition-colors"
                >
                  Cancel
                </button>
                <button
                  onClick={() => confirmDelete(album.id)}
                  className="px-3 py-1.5 bg-red-500/80 hover:bg-red-500 text-white text-sm rounded-lg transition-colors font-medium"
                >
                  Delete
                </button>
              </div>
            </div>
          )}
        </div>
        
        {/* Render children if expanded */}
        {hasChildren && isExpanded && (
          <div className="mt-1">
            {children.map(child => renderAlbum(child, depth + 1))}
          </div>
        )}
      </div>
    );
  };

  return (
    <div className="space-y-2">
      {/* All Photos option */}
      <button
        onClick={() => onSelectAlbum(null)}
        className={`w-full flex items-center justify-between p-3 rounded-lg transition-colors focus:outline-none focus:ring-2 focus:ring-white/50 focus:ring-offset-2 focus:ring-offset-gray-800 ${
          selectedAlbumId === null
            ? 'bg-white/30 text-white border-2 border-white/30'
            : 'bg-gray-700/50 text-gray-300 hover:bg-gray-700 hover:text-white border-2 border-transparent'
        }`}
      >
        <div className="flex items-center gap-2">
          <Folder className="w-5 h-5" />
          <span className="font-medium">All Photos</span>
        </div>
      </button>
      {/* Album tree - render root albums and their children */}
      {albumTree.rootAlbums.map((album) => renderAlbum(album, 0))}

      {albums.length === 0 && (
        <div className="text-center text-gray-500 text-sm py-4">
          No albums yet. Create one to get started!
        </div>
      )}
    </div>
  );
};
