import React, { useRef, useEffect } from 'react';
import { Loader2 } from 'lucide-react';
import { Extension } from '../../types/extensions';
import { ExtensionIcon } from './ExtensionIcon';

interface ExtensionMenuProps {
  extensions: Extension[];
  context: 'gallery' | 'viewer';
  selectedPhotos: string[];
  currentPhoto?: string; // Used for viewer context
  onAction: (extensionId: string, action: string) => void;
  onClose: () => void;
  isProcessing?: boolean; // Whether an extension is currently processing
  processingExtension?: string | null; // ID of the extension being processed
}

export const ExtensionMenu: React.FC<ExtensionMenuProps> = ({
  extensions,
  context,
  selectedPhotos,
  onAction,
  onClose,
  isProcessing = false,
  processingExtension = null,
}) => {
  const menuRef = useRef<HTMLDivElement>(null);
  
  // Close on click outside
  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(event.target as Node)) {
        onClose();
      }
    };
    
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, [onClose]);
  
  // Close on Escape key
  useEffect(() => {
    const handleEscape = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        onClose();
      }
    };
    
    document.addEventListener('keydown', handleEscape);
    return () => document.removeEventListener('keydown', handleEscape);
  }, [onClose]);
  
  const getPhotoCount = () => {
    if (context === 'viewer') return 1;
    return selectedPhotos.length;
  };
  
  const isActionDisabled = (extension: Extension) => {
    // Disable all actions if processing
    if (isProcessing) {
      return true;
    }
    
    const photoCount = getPhotoCount();
    
    // Check if extension requires selection
    if (context === 'gallery' && photoCount === 0) {
      return true;
    }
    
    // Check if extension requires multiple photos (heuristic based on label)
    const requiresMultiple = extension.ui_hooks?.some(h => 
      h.label?.toLowerCase().includes('batch') ||
      h.label?.toLowerCase().includes('multiple')
    );
    
    if (requiresMultiple && photoCount < 2) {
      return true;
    }
    
    return false;
  };
  
  const getDisabledReason = (extension: Extension) => {
    // Show processing status
    if (isProcessing) {
      if (processingExtension === extension.id) {
        return 'Processing...';
      }
      return 'Another extension is processing';
    }
    
    const photoCount = getPhotoCount();
    
    if (context === 'gallery' && photoCount === 0) {
      return 'No photos selected';
    }
    
    const requiresMultiple = extension.ui_hooks?.some(h => 
      h.label?.toLowerCase().includes('batch') ||
      h.label?.toLowerCase().includes('multiple')
    );
    
    if (requiresMultiple && photoCount < 2) {
      return 'Requires multiple photos';
    }
    
    return '';
  };
  
  return (
    <div
      ref={menuRef}
      className="absolute right-0 top-full mt-2 w-64 bg-gray-800 rounded-lg shadow-xl border border-gray-700 py-2 z-50"
    >
      <div className="px-3 py-2 text-xs text-gray-400 border-b border-gray-700">
        Extensions ({extensions.length})
        {context === 'gallery' && selectedPhotos.length > 0 && (
          <span className="ml-2">• {selectedPhotos.length} photo{selectedPhotos.length !== 1 ? 's' : ''} selected</span>
        )}
      </div>
      
      {extensions.map(extension => {
        const disabled = isActionDisabled(extension);
        const disabledReason = getDisabledReason(extension);
        // Show only toolbar hooks to avoid duplicates (menu, toolbar, context_menu all have same labels)
        const hooks = extension.ui_hooks?.filter(h => h.hook_type === 'toolbar') || [];
        
        // Fallback: if no toolbar hooks, show first hook of each unique label
        const displayHooks = hooks.length > 0 ? hooks : 
          extension.ui_hooks?.filter((h, i, arr) => 
            arr.findIndex(x => x.label === h.label) === i
          ).slice(0, 1) || [];
        
        return (
          <div key={extension.id} className="border-b border-gray-700 last:border-0">
            <div className="px-3 py-2">
              <div className="flex items-center gap-2 mb-1">
                <ExtensionIcon extension={extension} size={20} />
                <span className="text-sm font-medium text-white">
                  {extension.name}
                </span>
              </div>
              
              {displayHooks.map(hook => {
                const isThisProcessing = isProcessing && processingExtension === extension.id;
                
                return (
                  <button
                    key={hook.label}
                    onClick={() => !disabled && onAction(extension.id, hook.label)}
                    disabled={disabled}
                    className={`
                      w-full text-left px-2 py-1.5 rounded text-sm flex items-center gap-2
                      ${disabled 
                        ? 'text-gray-500 cursor-not-allowed' 
                        : 'text-gray-300 hover:bg-gray-700 cursor-pointer'
                      }
                    `}
                    title={disabled ? disabledReason : hook.label}
                  >
                    {isThisProcessing && (
                      <Loader2 className="w-3 h-3 animate-spin flex-shrink-0" />
                    )}
                    <span className="flex-1">{hook.label}</span>
                  </button>
                );
              })}
            </div>
          </div>
        );
      })}
      
      {extensions.length === 0 && (
        <div className="px-3 py-4 text-center text-gray-400 text-sm space-y-2">
          <p>No extensions available</p>
          <p className="text-xs text-gray-500">
            Install extensions to add functionality
          </p>
        </div>
      )}
    </div>
  );
};
