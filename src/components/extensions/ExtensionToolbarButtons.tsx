import React, { useEffect } from 'react';
import { useExtensionStore } from '../../stores/extensionStore';
import { useAppStore } from '../../stores/appStore';
import type { Extension } from '../../types/extensions';
import type { Photo } from '../../types';

interface ExtensionToolbarButtonsProps {
  onExecute?: (extensionId: string) => void;
}

export const ExtensionToolbarButtons: React.FC<ExtensionToolbarButtonsProps> = ({ onExecute }) => {
  const { loadExtensions, getExtensionsByHookType, executeExtension } = useExtensionStore();
  const { selectedPhotoPaths, photos } = useAppStore();
  
  useEffect(() => {
    loadExtensions();
  }, [loadExtensions]);
  
  const toolbarExtensions = getExtensionsByHookType('toolbar');
  
  const handleExtensionClick = async (extension: Extension) => {
    const selectedPhotosArray = Array.from(selectedPhotoPaths);
    const photosToProcess = selectedPhotosArray.length > 0 
      ? selectedPhotosArray.map((path: string) => photos.find((p: Photo) => p.path === path)).filter(Boolean) as Photo[]
      : [];
    
    const toolbarHook = extension.ui_hooks.find(h => h.hook_type === 'toolbar');
    const selectionType = toolbarHook?.selection || 'none';
    
    if (selectionType !== 'none' && photosToProcess.length === 0) {
      alert('Please select photos first');
      return;
    }
    
    if (selectionType === 'single' && photosToProcess.length !== 1) {
      alert('Please select exactly one photo');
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
  
  if (toolbarExtensions.length === 0) {
    return null;
  }
  
  return (
    <div className="flex items-center gap-2">
      {toolbarExtensions.map(extension => {
        const toolbarHook = extension.ui_hooks.find(h => h.hook_type === 'toolbar');
        if (!toolbarHook) return null;
        
        return (
          <button
            key={extension.id}
            onClick={() => handleExtensionClick(extension)}
            className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-white/90 text-sm transition-colors flex items-center gap-2 disabled:opacity-50 disabled:cursor-not-allowed"
            disabled={!extension.is_enabled}
            title={extension.description}
          >
            {toolbarHook.icon && <span>{toolbarHook.icon}</span>}
            <span>{toolbarHook.label}</span>
          </button>
        );
      })}
    </div>
  );
};
