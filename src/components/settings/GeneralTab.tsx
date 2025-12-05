import React, { useState } from 'react';
import { FolderOpen, RefreshCw } from 'lucide-react';
import { ToastType } from '../Toast';

interface GeneralTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const GeneralTab: React.FC<GeneralTabProps> = ({ onToast }) => {
  const [scanning, setScanning] = useState(false);

  const handleRescan = async () => {
    if (scanning) return;
    
    if (!confirm('Re-scan the current directory for new or deleted photos?')) {
      return;
    }

    try {
      setScanning(true);
      // TODO: Implement incremental scan
      alert('Re-scan functionality coming soon');
    } catch (error) {
      console.error('Failed to re-scan:', error);
      onToast(`Failed to re-scan: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setScanning(false);
    }
  };

  return (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <FolderOpen className="w-5 h-5" />
          Library Management
        </h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-4">
          <div>
            <p className="text-white font-medium mb-2">Re-scan Directory</p>
            <p className="text-sm text-gray-400 mb-4">
              Scan for new or deleted photos without changing the library folder
            </p>
            <button
              onClick={handleRescan}
              disabled={scanning}
              className="w-full flex items-center justify-center gap-2 bg-white/90 hover:bg-white disabled:bg-white/20 disabled:cursor-not-allowed text-black px-4 py-2 rounded-lg transition-colors font-medium"
            >
              <RefreshCw className={`w-4 h-4 ${scanning ? 'animate-spin' : ''}`} />
              {scanning ? 'Scanning...' : 'Re-scan Directory'}
            </button>
          </div>
        </div>
      </section>
    </div>
  );
};
