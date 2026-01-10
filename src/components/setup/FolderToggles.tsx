import React from 'react';
import { FileText, Image, Monitor, Download } from 'lucide-react';

export interface FolderSelection {
  documents: boolean;
  pictures: boolean;
  desktop: boolean;
  downloads: boolean;
}

interface FolderTogglesProps {
  folders: FolderSelection;
  onToggle: (folder: keyof FolderSelection) => void;
  folderPaths: {
    documents: string | null;
    pictures: string | null;
    desktop: string | null;
    downloads: string | null;
  };
  disabled?: boolean;
}

export const FolderToggles: React.FC<FolderTogglesProps> = ({
  folders,
  onToggle,
  folderPaths,
  disabled = false,
}) => {
  const folderConfigs = [
    {
      key: 'documents' as const,
      icon: FileText,
      label: 'Documents',
      path: folderPaths.documents,
    },
    {
      key: 'pictures' as const,
      icon: Image,
      label: 'Pictures',
      path: folderPaths.pictures,
    },
    {
      key: 'desktop' as const,
      icon: Monitor,
      label: 'Desktop',
      path: folderPaths.desktop,
    },
    {
      key: 'downloads' as const,
      icon: Download,
      label: 'Downloads',
      path: folderPaths.downloads,
    },
  ];

  return (
    <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
      {folderConfigs.map((config) => {
        const Icon = config.icon;
        const isSelected = folders[config.key];
        const isAvailable = config.path !== null;

        return (
          <button
            key={config.key}
            onClick={() => isAvailable && !disabled && onToggle(config.key)}
            disabled={!isAvailable || disabled}
            title={config.path || 'Folder not available'}
            className={`
              p-4 rounded-lg border-2 transition-all
              ${
                isSelected && isAvailable
                  ? 'border-white/90 bg-white/10'
                  : 'border-gray-700 bg-gray-800'
              }
              ${
                isAvailable && !disabled
                  ? 'hover:border-gray-600 cursor-pointer'
                  : 'opacity-50 cursor-not-allowed'
              }
            `}
          >
            <div className="flex flex-col items-center gap-2">
              <Icon
                className={`w-8 h-8 ${
                  isSelected && isAvailable ? 'text-white' : 'text-gray-400'
                }`}
              />
              <div className="text-center">
                <div
                  className={`font-medium text-sm ${
                    isSelected && isAvailable ? 'text-white' : 'text-gray-300'
                  }`}
                >
                  {config.label}
                </div>
                {config.path && (
                  <div className="text-xs text-gray-500 mt-1 truncate max-w-full">
                    {config.path.split(/[\\/]/).pop()}
                  </div>
                )}
                {!isAvailable && (
                  <div className="text-xs text-red-400 mt-1">Unavailable</div>
                )}
              </div>
              {isSelected && isAvailable && (
                <div className="w-4 h-4 rounded-full bg-white flex items-center justify-center">
                  <div className="w-2 h-2 rounded-full bg-gray-900" />
                </div>
              )}
            </div>
          </button>
        );
      })}
    </div>
  );
};
