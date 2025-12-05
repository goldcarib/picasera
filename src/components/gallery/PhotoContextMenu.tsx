import React, { useEffect, useRef } from 'react';
import { Trash2, FolderPlus, Info, ExternalLink, Printer, Share2, Tag } from 'lucide-react';
import { Photo } from '../../types';
import { ExtensionContextMenu } from '../extensions/ExtensionContextMenu';

interface PhotoContextMenuProps {
  photo: Photo;
  position: { x: number; y: number };
  onClose: () => void;
  onDelete: (photo: Photo) => void;
  onAddToAlbum: (photo: Photo) => void;
  onShowInfo: (photo: Photo) => void;
  onShowInFolder: (photo: Photo) => void;
  onPrint: (photo: Photo) => void;
  onShare: (photo: Photo) => void;
  onRemoveFromAlbum?: (photo: Photo) => void;
  onEditTags: (photo: Photo) => void;
  isInAlbumView?: boolean;
  selectedPhotoCount?: number;
}

export const PhotoContextMenu: React.FC<PhotoContextMenuProps> = ({
  photo,
  position,
  onClose,
  onDelete,
  onAddToAlbum,
  onShowInfo,
  onShowInFolder,
  onPrint,
  onShare,
  onRemoveFromAlbum,
  onEditTags,
  isInAlbumView = false,
  selectedPhotoCount = 0,
}) => {
  const menuRef = useRef<HTMLDivElement>(null);

  // Close on click outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        onClose();
      }
    };

    const handleEscape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };

    document.addEventListener('mousedown', handleClickOutside);
    document.addEventListener('keydown', handleEscape);
    
    return () => {
      document.removeEventListener('mousedown', handleClickOutside);
      document.removeEventListener('keydown', handleEscape);
    };
  }, [onClose]);

  // Adjust position to keep menu on screen
  const adjustedPosition = { ...position };
  if (menuRef.current) {
    const menuRect = menuRef.current.getBoundingClientRect();
    const viewportWidth = window.innerWidth;
    const viewportHeight = window.innerHeight;

    if (position.x + menuRect.width > viewportWidth) {
      adjustedPosition.x = viewportWidth - menuRect.width - 10;
    }
    if (position.y + menuRect.height > viewportHeight) {
      adjustedPosition.y = viewportHeight - menuRect.height - 10;
    }
  }

  const handleAction = (action: () => void) => {
    // Close menu first to avoid z-index conflicts
    onClose();
    // Use setTimeout to ensure state updates don't conflict
    setTimeout(() => {
      action();
    }, 0);
  };

  return (
    <div
      ref={menuRef}
      className="fixed bg-gray-800 border border-gray-700 rounded-lg shadow-xl z-50 py-1 min-w-[200px]"
      style={{
        left: `${adjustedPosition.x}px`,
        top: `${adjustedPosition.y}px`,
      }}
    >
      <button
        onClick={() => handleAction(() => onShowInfo(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <Info className="w-4 h-4" />
        <span>Show Info</span>
      </button>
      
      <button
        onClick={() => handleAction(() => onEditTags(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <Tag className="w-4 h-4" />
        <span>
          {selectedPhotoCount > 1 
            ? `Edit Tags (${selectedPhotoCount} photos)` 
            : 'Edit Tags'}
        </span>
      </button>
      
      <button
        onClick={() => handleAction(() => onAddToAlbum(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <FolderPlus className="w-4 h-4" />
        <span>Add to Album</span>
      </button>
      
      {isInAlbumView && onRemoveFromAlbum && (
        <button
          onClick={() => handleAction(() => onRemoveFromAlbum(photo))}
          className="w-full flex items-center gap-3 px-4 py-2 text-sm text-orange-400 hover:bg-orange-500/20 hover:text-orange-300 transition-colors"
        >
          <FolderPlus className="w-4 h-4 rotate-45" />
          <span>Remove from Album</span>
        </button>
      )}
      
      <button
        onClick={() => handleAction(() => onShowInFolder(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <ExternalLink className="w-4 h-4" />
        <span>Show in Folder</span>
      </button>
      
      <div className="border-t border-gray-700 my-1" />
      
      <button
        onClick={() => handleAction(() => onPrint(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <Printer className="w-4 h-4" />
        <span>Print</span>
      </button>
      
      <button
        onClick={() => handleAction(() => onShare(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-gray-300 hover:bg-gray-700 hover:text-white transition-colors"
      >
        <Share2 className="w-4 h-4" />
        <span>Share</span>
      </button>
      
      <div className="border-t border-gray-700 my-1" />
      
      <button
        onClick={() => handleAction(() => onDelete(photo))}
        className="w-full flex items-center gap-3 px-4 py-2 text-sm text-red-400 hover:bg-red-500/20 hover:text-red-300 transition-colors"
      >
        <Trash2 className="w-4 h-4" />
        <span>Delete Photo</span>
      </button>
      
      {/* Extension Context Menu Items */}
      <ExtensionContextMenu 
        selectedPhotos={[photo]}
        onExecute={(extensionId) => {
          console.log('Executing extension:', extensionId);
        }}
        onClose={onClose}
      />
    </div>
  );
};
