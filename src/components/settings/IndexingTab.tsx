import React from 'react';
import { ToastType } from '../Toast';
import { ColorIndexingSection } from './ColorIndexingSection';

interface IndexingTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const IndexingTab: React.FC<IndexingTabProps> = ({ onToast }) => {
  return (
    <div className="space-y-6">
      <ColorIndexingSection onToast={onToast} />
      {/* Location indexing disabled - feature not ready */}
    </div>
  );
};
