import React from 'react';
import { AlertTriangle, FolderOpen } from 'lucide-react';
import { ImportMode } from './ImportOptionsSelector';
import { SystemFolders } from '../../types';

interface ImportPreviewProps {
  mode: ImportMode;
  selectedFolders?: {
    documents: boolean;
    pictures: boolean;
    desktop: boolean;
    downloads: boolean;
  };
  systemFolders?: SystemFolders | null;
  customPath?: string | null;
}

export const ImportPreview: React.FC<ImportPreviewProps> = ({
  mode,
  selectedFolders,
  systemFolders,
  customPath,
}) => {
  if (!mode) {
    return (
      <div className="bg-gray-800 rounded-lg p-4 text-center text-gray-400">
        <p className="text-sm">Select an import option to continue</p>
      </div>
    );
  }

  if (mode === 'common') {
    // Build list of selected folder paths
    const selectedPaths: string[] = [];
    if (selectedFolders && systemFolders) {
      if (selectedFolders.documents && systemFolders.documents) {
        selectedPaths.push(systemFolders.documents);
      }
      if (selectedFolders.pictures && systemFolders.pictures) {
        selectedPaths.push(systemFolders.pictures);
      }
      if (selectedFolders.desktop && systemFolders.desktop) {
        selectedPaths.push(systemFolders.desktop);
      }
      if (selectedFolders.downloads && systemFolders.downloads) {
        selectedPaths.push(systemFolders.downloads);
      }
    }

    if (selectedPaths.length === 0) {
      return (
        <div className="bg-gray-800 rounded-lg p-4 text-center text-gray-400">
          <p className="text-sm">Select at least one folder to scan</p>
        </div>
      );
    }

    return (
      <div className="bg-gray-800 rounded-lg p-4 space-y-2">
        <div className="flex items-center gap-2 text-white font-medium">
          <FolderOpen className="w-4 h-4" />
          <span className="text-sm">Will scan {selectedPaths.length} folder{selectedPaths.length > 1 ? 's' : ''}:</span>
        </div>
        <div className="space-y-1">
          {selectedPaths.map((folder, index) => (
            <div
              key={index}
              className="text-xs text-gray-400 truncate"
              title={folder}
            >
              • {folder}
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (mode === 'whole') {
    return (
      <div className="bg-amber-900/20 border border-amber-700/50 rounded-lg p-4 space-y-2">
        <div className="flex items-start gap-2">
          <AlertTriangle className="w-5 h-5 text-amber-500 flex-shrink-0 mt-0.5" />
          <div className="space-y-1">
            <p className="text-sm text-amber-200 font-medium">
              Whole Computer Scan
            </p>
            <p className="text-xs text-amber-300/80">
              This will scan all accessible drives on your computer. Depending on
              the number of photos, this may take several minutes to complete.
              System directories will be automatically excluded.
            </p>
          </div>
        </div>
      </div>
    );
  }

  if (mode === 'custom') {
    if (!customPath) {
      return (
        <div className="bg-gray-800 rounded-lg p-4 text-center text-gray-400">
          <p className="text-sm">Select a folder to scan</p>
        </div>
      );
    }

    return (
      <div className="bg-gray-800 rounded-lg p-4 space-y-2">
        <div className="flex items-center gap-2 text-white font-medium">
          <FolderOpen className="w-4 h-4" />
          <span className="text-sm">Will scan:</span>
        </div>
        <div className="text-xs text-gray-400 truncate" title={customPath}>
          {customPath}
        </div>
      </div>
    );
  }

  return null;
};
