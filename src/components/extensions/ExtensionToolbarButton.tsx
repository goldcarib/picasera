import React, { useState, useMemo } from 'react';
import { Puzzle, Loader2 } from 'lucide-react';
import { ExtensionMenu } from './ExtensionMenu';
import { ExtensionSettingsDialog } from './ExtensionSettingsDialog';
import { Toast } from '../Toast';
import { useExtensionStore } from '../../stores/extensionStore';
import type { Extension, SettingsSchema } from '../../types/extensions';

interface ExtensionToolbarButtonProps {
  context: 'gallery' | 'viewer';
  selectedPhotos?: string[];
  currentPhoto?: string;
  className?: string;
}

export const ExtensionToolbarButton: React.FC<ExtensionToolbarButtonProps> = ({
  context,
  selectedPhotos = [],
  currentPhoto,
  className = '',
}) => {
  const [isOpen, setIsOpen] = useState(false);
  const [isProcessing, setIsProcessing] = useState(false);
  const [toast, setToast] = useState<{ message: string; type: 'success' | 'error' | 'info' } | null>(null);
  const [processingExtension, setProcessingExtension] = useState<string | null>(null);
  const [showSettingsDialog, setShowSettingsDialog] = useState(false);
  const [currentExtension, setCurrentExtension] = useState<Extension | null>(null);
  const [currentSchema, setCurrentSchema] = useState<SettingsSchema | null>(null);
  const [currentAction, setCurrentAction] = useState<string>('');
  const { extensions, loadSettingsSchema, executeExtension } = useExtensionStore();
  
  // Filter extensions - just show all enabled extensions
  // The unified toolbar button approach means we don't need hook type filtering
  const availableExtensions = useMemo(() => {
    return extensions.filter(ext => ext.is_enabled);
  }, [extensions]);
  
  // Debug logging (only when menu opens to avoid spam)
  React.useEffect(() => {
    if (isOpen) {
      console.log(`🧩 ExtensionToolbarButton (${context}):`, {
        totalExtensions: extensions.length,
        enabledExtensions: availableExtensions.length,
        extensions: availableExtensions.map(e => ({ 
          name: e.name, 
          actions: e.ui_hooks.map(h => h.label)
        }))
      });
    }
  }, [isOpen, context, extensions.length, availableExtensions]);
  
  // Always show button - let the menu handle empty state
  // This provides better UX and avoids hook type matching issues
  
  const handleExtensionAction = async (extensionId: string, action: string) => {
    // Prevent multiple simultaneous invocations
    if (isProcessing) {
      console.warn('Extension already processing, ignoring new invocation');
      return;
    }
    
    const extension = extensions.find(e => e.id === extensionId);
    if (!extension) {
      console.error(`Extension ${extensionId} not found`);
      return;
    }
    
    // Check if extension has settings schema
    const schema = await loadSettingsSchema(extensionId);
    
    if (schema) {
      // Show settings dialog
      setCurrentExtension(extension);
      setCurrentSchema(schema);
      setCurrentAction(action);
      setShowSettingsDialog(true);
      setIsOpen(false); // Close menu
    } else {
      // No settings needed, invoke immediately
      await invokeExtensionWithSettings(extensionId, action, {});
    }
  };
  
  const invokeExtensionWithSettings = async (
    extensionId: string,
    action: string,
    settings: Record<string, any>
  ) => {
    setIsProcessing(true);
    setProcessingExtension(extensionId);
    
    try {
      const photos = context === 'viewer' && currentPhoto 
        ? [currentPhoto] 
        : selectedPhotos;
      
      // Find extension name for better messaging
      const extension = extensions.find(e => e.id === extensionId);
      const extensionName = extension?.name || 'Extension';
      
      console.log(`🚀 Invoking ${extensionName} (${extensionId}) with action "${action}" and ${photos.length} photo(s):`, photos);
      console.log('Settings:', settings);
      
      // Execute extension with settings
      const input = {
        photos: photos.map(path => ({
          path,
          metadata: {
            width: 0,
            height: 0,
            date_created: 0,
          }
        })),
        action,
        settings,
      };
      
      await executeExtension(extensionId, input);
      
      // Show success toast
      const photoCount = photos.length;
      const photoText = photoCount === 1 ? 'photo' : 'photos';
      setToast({
        message: `${extensionName} completed successfully (${photoCount} ${photoText})`,
        type: 'success'
      });
      
      // Close menu on success
      setIsOpen(false);
      
      console.log(`✅ ${extensionName} completed successfully`);
    } catch (error) {
      // Show error toast with details
      const extension = extensions.find(e => e.id === extensionId);
      const extensionName = extension?.name || 'Extension';
      const errorMessage = error instanceof Error ? error.message : String(error);
      
      const photos = context === 'viewer' && currentPhoto 
        ? [currentPhoto] 
        : selectedPhotos;
      
      console.error(`❌ ${extensionName} failed:`, {
        error,
        errorType: typeof error,
        errorMessage,
        extensionId,
        action,
        photoCount: photos.length
      });
      
      setToast({
        message: `${extensionName} failed: ${errorMessage}`,
        type: 'error'
      });
      
      // Keep menu open on error so user can try again
    } finally {
      setIsProcessing(false);
      setProcessingExtension(null);
    }
  };
  
  const handleSettingsSubmit = async (settings: Record<string, any>) => {
    setShowSettingsDialog(false);
    
    if (currentExtension && currentAction) {
      await invokeExtensionWithSettings(currentExtension.id, currentAction, settings);
    }
  };
  
  const handleSettingsCancel = () => {
    setShowSettingsDialog(false);
    setCurrentExtension(null);
    setCurrentSchema(null);
    setCurrentAction('');
  };
  
  return (
    <div className="relative">
      <button
        onClick={() => setIsOpen(!isOpen)}
        className={`
          p-2 rounded-lg transition-colors
          ${isOpen 
            ? 'bg-gray-700 text-white' 
            : 'text-gray-400 hover:bg-gray-700 hover:text-white'
          }
          ${isProcessing ? 'opacity-50 cursor-not-allowed' : ''}
          ${className}
        `}
        disabled={isProcessing}
        title="Extensions"
        aria-label="Open extensions menu"
        aria-expanded={isOpen}
      >
        {isProcessing ? (
          <Loader2 className="w-5 h-5 animate-spin" />
        ) : (
          <Puzzle className="w-5 h-5" />
        )}
      </button>
      
      {isOpen && (
        <ExtensionMenu
          extensions={availableExtensions}
          context={context}
          selectedPhotos={selectedPhotos}
          currentPhoto={currentPhoto}
          onAction={handleExtensionAction}
          onClose={() => setIsOpen(false)}
          isProcessing={isProcessing}
          processingExtension={processingExtension}
        />
      )}
      
      {/* Settings Dialog */}
      {showSettingsDialog && currentExtension && currentSchema && (
        <ExtensionSettingsDialog
          extension={currentExtension}
          schema={currentSchema}
          photoCount={context === 'viewer' ? 1 : selectedPhotos.length}
          onSubmit={handleSettingsSubmit}
          onCancel={handleSettingsCancel}
        />
      )}
      
      {/* Toast notification */}
      {toast && (
        <Toast
          message={toast.message}
          type={toast.type}
          onClose={() => setToast(null)}
        />
      )}
    </div>
  );
};
