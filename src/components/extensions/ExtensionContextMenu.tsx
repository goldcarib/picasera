import React, { useEffect } from 'react';
import { useExtensionStore } from '../../stores/extensionStore';
import type { Extension } from '../../types/extensions';
import type { Photo } from '../../types';

interface ExtensionContextMenuProps {
  selectedPhotos: Photo[];
  onExecute?: (extensionId: string) => void;
  onClose?: () => void;
}

export const ExtensionContextMenu: React.FC<ExtensionContextMenuProps> = ({
  selectedPhotos,
  onExecute,
  onClose,
}) => {
  const { extensions, loadExtensions, getExtensionsByHookType, executeExtension } = useExtensionStore();
  
  // Debug: log all extensions
  console.log('All extensions in store:', extensions);
  
  useEffect(() => {
    loadExtensions();
  }, [loadExtensions]);
  
  const contextMenuExtensions = getExtensionsByHookType('context_menu');
  
  // Debug logging
  console.log('Context menu extensions:', contextMenuExtensions);
  console.log('Selected photos count:', selectedPhotos.length);
  
  // Filter extensions based on selection requirements
  const availableExtensions = contextMenuExtensions.filter(extension => {
    const contextHook = extension.ui_hooks.find(h => h.hook_type === 'context_menu');
    if (!contextHook) return false;
    
    const selectionType = contextHook.selection || 'none';
    const selectedCount = selectedPhotos.length;
    
    if (selectionType === 'none') return true;
    if (selectionType === 'single') return selectedCount === 1;
    if (selectionType === 'multiple') return selectedCount > 0;
    
    return false;
  });
  
  const handleExtensionClick = async (extension: Extension) => {
    try {
      const input = {
        photos: selectedPhotos.map(photo => ({
          path: photo.path,
          metadata: {
            width: photo.width,
            height: photo.height,
            date_created: photo.date_created,
            exif: null,
          },
        })),
        settings: {},
      };
      
      if (onExecute) {
        onExecute(extension.id);
      }
      
      if (onClose) {
        onClose();
      }
      
      await executeExtension(extension.id, input);
    } catch (error) {
      console.error('Extension execution failed:', error);
      alert(`Extension failed: ${error}`);
    }
  };
  
  if (availableExtensions.length === 0) {
    return null;
  }
  
  return (
    <div className="border-t border-white/10 mt-1 pt-1">
      {availableExtensions.map(extension => {
        const contextHook = extension.ui_hooks.find(h => h.hook_type === 'context_menu');
        if (!contextHook) return null;
        
        return (
          <button
            key={extension.id}
            onClick={() => handleExtensionClick(extension)}
            className="w-full px-4 py-2 text-left text-sm text-white/90 hover:bg-white/10 transition-colors flex items-center"
            disabled={!extension.is_enabled}
          >
            {contextHook.icon && <span className="mr-2">{contextHook.icon}</span>}
            <span>{contextHook.label}</span>
          </button>
        );
      })}
    </div>
  );
};
