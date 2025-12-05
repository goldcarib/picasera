import React, { useEffect } from 'react';
import { useExtensionStore } from '../../stores/extensionStore';
import { useAppStore } from '../../stores/appStore';
import type { Extension } from '../../types/extensions';
import type { Photo } from '../../types';

interface ExtensionMenuItemsProps {
  onExecute?: (extensionId: string) => void;
}

export const ExtensionMenuItems: React.FC<ExtensionMenuItemsProps> = ({ onExecute }) => {
  const { loadExtensions, getExtensionsByHookType, executeExtension } = useExtensionStore();
  const { selectedPhotoPaths, photos } = useAppStore();
  
  useEffect(() => {
    loadExtensions();
  }, [loadExtensions]);
  
  const menuExtensions = getExtensionsByHookType('menu');
  
  const handleExtensionClick = async (extension: Extension) => {
    // Get selected photos or all photos if none selected
    const selectedPathsArray = Array.from(selectedPhotoPaths);
    const photosToProcess = selectedPathsArray.length > 0 
      ? selectedPathsArray.map((path: string) => photos.find((p: Photo) => p.path === path)).filter(Boolean) as Photo[]
      : [];
    
    if (photosToProcess.length === 0 && extension.ui_hooks.some(h => h.selection !== 'none')) {
      alert('Please select photos first');
      return;
    }
    
    try {
      const input = {
        photos: photosToProcess.map((photo: Photo) => ({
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
      
      await executeExtension(extension.id, input);
    } catch (error) {
      console.error('Extension execution failed:', error);
      alert(`Extension failed: ${error}`);
    }
  };
  
  if (menuExtensions.length === 0) {
    return null;
  }
  
  return (
    <>
      {menuExtensions.map(extension => {
        const menuHook = extension.ui_hooks.find(h => h.hook_type === 'menu');
        if (!menuHook) return null;
        
        return (
          <button
            key={extension.id}
            onClick={() => handleExtensionClick(extension)}
            className="w-full px-4 py-2 text-left text-sm text-white/90 hover:bg-white/10 transition-colors"
            disabled={!extension.is_enabled}
          >
            {menuHook.icon && <span className="mr-2">{menuHook.icon}</span>}
            {menuHook.label}
          </button>
        );
      })}
    </>
  );
};
