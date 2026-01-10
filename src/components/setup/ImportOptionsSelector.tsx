import React from 'react';
import { Folder, HardDrive, FolderOpen } from 'lucide-react';

export type ImportMode = 'common' | 'whole' | 'custom' | null;

interface ImportOptionsSelectorProps {
  selectedMode: ImportMode;
  onModeChange: (mode: 'common' | 'whole' | 'custom') => void;
  disabled?: boolean;
}

export const ImportOptionsSelector: React.FC<ImportOptionsSelectorProps> = ({
  selectedMode,
  onModeChange,
  disabled = false,
}) => {
  const options = [
    {
      mode: 'common' as const,
      icon: FolderOpen,
      title: 'Common Folders',
      description: 'Documents, Pictures, Desktop, Downloads',
    },
    {
      mode: 'whole' as const,
      icon: HardDrive,
      title: 'Whole Computer',
      description: 'Search all accessible drives',
    },
    {
      mode: 'custom' as const,
      icon: Folder,
      title: 'Custom Folder',
      description: 'Choose a specific folder',
    },
  ];

  return (
    <div className="space-y-3">
      {options.map((option) => {
        const Icon = option.icon;
        const isSelected = selectedMode === option.mode;

        return (
          <button
            key={option.mode}
            onClick={() => !disabled && onModeChange(option.mode)}
            disabled={disabled}
            className={`
              w-full p-4 rounded-lg border-2 transition-all text-left
              ${
                isSelected
                  ? 'border-white/90 bg-white/10'
                  : 'border-gray-700 bg-gray-800 hover:border-gray-600 hover:bg-gray-750'
              }
              ${disabled ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'}
            `}
          >
            <div className="flex items-start gap-3">
              <Icon
                className={`w-6 h-6 mt-0.5 ${
                  isSelected ? 'text-white' : 'text-gray-400'
                }`}
              />
              <div className="flex-1">
                <h3
                  className={`font-semibold ${
                    isSelected ? 'text-white' : 'text-gray-200'
                  }`}
                >
                  {option.title}
                </h3>
                <p className="text-sm text-gray-400 mt-0.5">
                  {option.description}
                </p>
              </div>
              {isSelected && (
                <div className="w-5 h-5 rounded-full bg-white flex items-center justify-center">
                  <div className="w-2.5 h-2.5 rounded-full bg-gray-900" />
                </div>
              )}
            </div>
          </button>
        );
      })}
    </div>
  );
};
