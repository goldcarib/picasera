import React, { useState, useMemo } from 'react';
import { Album } from '../../types';
import { buildAlbumTree, AlbumNode } from '../../utils/albumTree';
import { AlbumTreeNode } from './index';

interface AlbumTreeProps {
  albums: Album[];
  selectedAlbumId: string | null;
  onSelectAlbum: (albumId: string | null) => void;
  onDeleteAlbum: (albumId: string) => void;
  onRenameAlbum?: (albumId: string, newName: string) => void;
  onDrop?: (albumId: string, photoPath: string) => void;
}

export const AlbumTree: React.FC<AlbumTreeProps> = ({
  albums,
  selectedAlbumId,
  onSelectAlbum,
  onDeleteAlbum,
  onRenameAlbum,
  onDrop,
}) => {
  // Track which albums are expanded
  const [expandedAlbumIds, setExpandedAlbumIds] = useState<Set<string>>(new Set());

  // Build tree structure from flat album list
  const albumTree = useMemo(() => buildAlbumTree(albums), [albums]);

  const handleToggleExpand = (albumId: string) => {
    setExpandedAlbumIds(prev => {
      const next = new Set(prev);
      if (next.has(albumId)) {
        next.delete(albumId);
      } else {
        next.add(albumId);
      }
      return next;
    });
  };

  const renderNode = (node: AlbumNode) => {
    const isExpanded = expandedAlbumIds.has(node.album.id);
    const isSelected = selectedAlbumId === node.album.id;
    const hasChildren = node.children.length > 0;

    return (
      <div key={node.album.id}>
        <AlbumTreeNode
          album={node.album}
          depth={node.depth}
          isExpanded={isExpanded}
          isSelected={isSelected}
          hasChildren={hasChildren}
          onToggleExpand={handleToggleExpand}
          onSelect={onSelectAlbum}
          onDelete={onDeleteAlbum}
          onRename={onRenameAlbum}
          onDrop={onDrop}
        />
        
        {/* Render children if expanded */}
        {isExpanded && hasChildren && (
          <div>
            {node.children.map(childNode => renderNode(childNode))}
          </div>
        )}
      </div>
    );
  };

  if (albums.length === 0) {
    return (
      <div className="text-center py-8 text-gray-400">
        <p>No albums yet</p>
        <p className="text-sm mt-2">Scan a folder to create albums automatically</p>
      </div>
    );
  }

  return (
    <div className="space-y-1">
      {albumTree.map(node => renderNode(node))}
    </div>
  );
};
