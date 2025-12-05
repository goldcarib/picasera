import React, { useEffect, useState } from 'react';
import { X, Loader2, CheckCircle, XCircle } from 'lucide-react';
import { useExtensionStore } from '../../stores/extensionStore';

interface ExtensionProgressDialogProps {
  extensionId: string;
  onClose: () => void;
}

export const ExtensionProgressDialog: React.FC<ExtensionProgressDialogProps> = ({
  extensionId,
  onClose,
}) => {
  const { extensions, runningExtensions } = useExtensionStore();
  const [result, setResult] = useState<'success' | 'error' | null>(null);
  const [message, setMessage] = useState<string>('');
  
  const extension = extensions.find(ext => ext.id === extensionId);
  const execution = runningExtensions.get(extensionId);
  
  useEffect(() => {
    // Check if extension finished
    if (!execution && result === null) {
      // Extension completed
      setResult('success');
      setMessage('Extension completed successfully');
    }
  }, [execution, result]);
  
  const handleClose = () => {
    if (execution) {
      // Extension still running, confirm cancellation
      if (confirm('Extension is still running. Are you sure you want to close?')) {
        onClose();
      }
    } else {
      onClose();
    }
  };
  
  if (!extension) {
    return null;
  }
  
  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-neutral-900 rounded-lg shadow-xl w-full max-w-md border border-white/10">
        {/* Header */}
        <div className="flex items-center justify-between p-4 border-b border-white/10">
          <h2 className="text-lg font-semibold text-white">
            {extension.name}
          </h2>
          <button
            onClick={handleClose}
            className="p-1 hover:bg-white/10 rounded transition-colors"
          >
            <X className="w-5 h-5 text-white/60" />
          </button>
        </div>
        
        {/* Content */}
        <div className="p-6">
          {execution ? (
            // Running
            <div className="space-y-4">
              <div className="flex items-center gap-3">
                <Loader2 className="w-6 h-6 text-blue-400 animate-spin" />
                <div className="flex-1">
                  <p className="text-white font-medium">Processing...</p>
                  <p className="text-sm text-white/60 mt-1">{execution.status}</p>
                </div>
              </div>
              
              {/* Progress Bar */}
              <div className="space-y-2">
                <div className="flex justify-between text-sm text-white/60">
                  <span>Progress</span>
                  <span>{Math.round(execution.progress)}%</span>
                </div>
                <div className="h-2 bg-white/10 rounded-full overflow-hidden">
                  <div
                    className="h-full bg-blue-500 transition-all duration-300"
                    style={{ width: `${execution.progress}%` }}
                  />
                </div>
              </div>
              
              {/* Elapsed Time */}
              <div className="text-sm text-white/60">
                Elapsed: {Math.round((Date.now() - execution.startTime) / 1000)}s
              </div>
            </div>
          ) : result === 'success' ? (
            // Success
            <div className="space-y-4">
              <div className="flex items-center gap-3">
                <CheckCircle className="w-6 h-6 text-green-400" />
                <div className="flex-1">
                  <p className="text-white font-medium">Success</p>
                  <p className="text-sm text-white/60 mt-1">{message}</p>
                </div>
              </div>
              
              <button
                onClick={onClose}
                className="w-full px-4 py-2 rounded bg-white/10 hover:bg-white/20 text-white transition-colors"
              >
                Close
              </button>
            </div>
          ) : result === 'error' ? (
            // Error
            <div className="space-y-4">
              <div className="flex items-center gap-3">
                <XCircle className="w-6 h-6 text-red-400" />
                <div className="flex-1">
                  <p className="text-white font-medium">Error</p>
                  <p className="text-sm text-white/60 mt-1">{message}</p>
                </div>
              </div>
              
              <button
                onClick={onClose}
                className="w-full px-4 py-2 rounded bg-white/10 hover:bg-white/20 text-white transition-colors"
              >
                Close
              </button>
            </div>
          ) : (
            // Initializing
            <div className="flex items-center gap-3">
              <Loader2 className="w-6 h-6 text-blue-400 animate-spin" />
              <p className="text-white">Initializing extension...</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
