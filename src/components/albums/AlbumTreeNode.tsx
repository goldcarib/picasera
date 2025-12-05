import React, { useState, useRef, useEffect } from 'react';
import { Album } from '../../types';
import { ChevronRight, ChevronDown, Folder, FolderPlus, MoreVertical, Pencil, Trash2, AlertTriangle } from 'lucide-react';

interface AlbumTreeNodeProps {
  album: Album;
  depth: number;
  isExpanded: boolean;
  isSelected: boolean;
  hasChildren: boolean;
  onToggleExpand: (albumId: string) => void;
  onSelect: (albumId: string | null) => void;
  onDelete: (albumId: string) => void;
  onRename?: (albumId: string, newName: string) => void;
  onDrop?: (albumId: string, photoPath: string) => void;
}

export const AlbumTreeNode: React.FC<AlbumTreeNodeProps> = ({
  album,
  depth,
  isExpanded,
  isSelected,
  hasChildren,
  onToggleExpand,
  onSelect,
  onDelete,
  onRename,
  onDrop,
}) => {
  const [dragOver, setDragOver] = useState(false);
  const [contextMenuOpen, setContextMenuOpen] = useState(false);
  const [editing, setEditing] = useState(false);
  const [editName, setEditName] = useState(album.name);
  const contextMenuRef = useRef<HTMLDivElement>(null);
  const editInputRef = useRef<HTMLInputElement>(null);

  // Close context menu when clicking outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (contextMenuRef.current && !contextMenuRef.current.contains(event.target as Node)) {
        setContextMenuOpen(false);
      }
    };

    if (contextMenuOpen) {
      document.addEventListener('mousedown', handleClickOutside);
      return () => document.removeEventListener('mousedown', handleClickOutside);
    }
  }, [contextMenuOpen]);

  // Focus input when editing starts
  useEffect(() => {
    if (editing && editInputRef.current) {
      editInputRef.current.focus();
      editInputRef.current.select();
    }
  }, [editing]);

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    e.dataTransfer.dropEffect = 'copy';
    setDragOver(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(false);
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setDragOver(false);

    const photoPath = e.dataTransfer.getData('photo-path');
    if (photoPath && onDrop) {
      onDrop(album.id, photoPath);
    }
  };

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setContextMenuOpen(!contextMenuOpen);
  };

  const handleStartEdit = () => {
    setEditing(true);
    setEditName(album.name);
    setContextMenuOpen(false);
  };

  const handleCancelEdit = () => {
    setEditing(false);
    setEditName(album.name);
  };

  const handleSaveEdit = () => {
    const trimmed = editName.trim();
    if (trimmed && trimmed !== album.name && onRename) {
      onRename(album.id, trimmed);
    }
    setEditing(false);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleSaveEdit();
    } else if (e.key === 'Escape') {
      handleCancelEdit();
    }
  };

  const handleDeleteClick = () => {
    if (confirm(`Delete album "${album.name}"?`)) {
      onDelete(album.id);
    }
    setContextMenuOpen(false);
  };

  const indentStyle = { paddingLeft: `${depth * 20}px` };

  // Determine icon based on album type
  const AlbumIcon = album.is_orphaned ? AlertTriangle : (album.is_manual ? FolderPlus : Folder);
  const iconColor = album.is_orphaned ? 'text-yellow-500' : (album.is_manual ? 'text-blue-400' : 'text-gray-400');

  return (
    <div
      style={indentStyle}
      className={`
        group relative flex items-center gap-2 px-3 py-2 rounded-lg cursor-pointer
        transition-colors duration-150
        ${isSelected ? 'bg-white/10 text-white' : 'text-gray-300 hover:bg-white/5'}
        ${dragOver ? 'bg-blue-500/20 ring-2 ring-blue-500' : ''}
      `}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      onClick={() => !editing && onSelect(album.id)}
      onContextMenu={handleContextMenu}
    >
      {/* Expand/Collapse button */}
      {hasChildren && (
        <button
          onClick={(e) => {
            e.stopPropagation();
            onToggleExpand(album.id);
          }}
          className="flex-shrink-0 p-0.5 hover:bg-white/10 rounded"
        >
          {isExpanded ? (
            <ChevronDown className="w-4 h-4" />
          ) : (
            <ChevronRight className="w-4 h-4" />
          )}
        </button>
      )}
      
      {/* Spacer if no children */}
      {!hasChildren && <div className="w-5" />}

      {/* Album icon */}
      <AlbumIcon className={`w-4 h-4 flex-shrink-0 ${iconColor}`} />

      {/* Album name or edit input */}
      {editing ? (
        <input
          ref={editInputRef}
          type="text"
          value={editName}
          onChange={(e) => setEditName(e.target.value)}
          onKeyDown={handleKeyDown}
          onBlur={handleSaveEdit}
          onClick={(e) => e.stopPropagation()}
          autoComplete="off"
          className="flex-1 bg-white/10 px-2 py-1 rounded text-sm outline-none focus:ring-2 focus:ring-blue-500"
        />
      ) : (
        <span className="flex-1 text-sm truncate" title={album.folder_path || album.name}>
          {album.name}
        </span>
      )}

      {/* Photo count */}
      <span className="text-xs text-gray-500 flex-shrink-0">
        {album.photo_paths.length}
      </span>

      {/* Context menu button */}
      {!editing && (
        <button
          onClick={(e) => {
            e.stopPropagation();
            handleContextMenu(e);
          }}
          className="flex-shrink-0 p-1 opacity-0 group-hover:opacity-100 hover:bg-white/10 rounded transition-opacity"
        >
          <MoreVertical className="w-4 h-4" />
        </button>
      )}

      {/* Context menu */}
      {contextMenuOpen && (
        <div
          ref={contextMenuRef}
          className="absolute right-0 top-full mt-1 bg-gray-800 border border-gray-700 rounded-lg shadow-xl z-50 py-1 min-w-[150px]"
          onClick={(e) => e.stopPropagation()}
        >
          {onRename && (
            <button
              onClick={handleStartEdit}
              className="w-full px-4 py-2 text-left text-sm hover:bg-white/10 flex items-center gap-2"
            >
              <Pencil className="w-4 h-4" />
              Rename
            </button>
          )}
          <button
            onClick={handleDeleteClick}
            className="w-full px-4 py-2 text-left text-sm hover:bg-white/10 flex items-center gap-2 text-red-400"
          >
            <Trash2 className="w-4 h-4" />
            Delete
          </button>
        </div>
      )}
    </div>
  );
};
