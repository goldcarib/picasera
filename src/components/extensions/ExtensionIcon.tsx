import React from 'react';
import { Puzzle } from 'lucide-react';
import { Extension } from '../../types/extensions';

interface ExtensionIconProps {
  extension: Extension;
  size?: number;
  className?: string;
}

export const ExtensionIcon: React.FC<ExtensionIconProps> = ({
  extension,
  size = 20,
  className = '',
}) => {
  // Extension type doesn't have icon property - always use default Puzzle icon
  return (
    <Puzzle 
      size={size} 
      className={`${className} ${!extension.is_enabled ? 'opacity-50' : ''}`}
    />
  );
};
