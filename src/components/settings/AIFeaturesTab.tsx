import React from 'react';
import { ToastType } from '../Toast';

interface AIFeaturesTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const AIFeaturesTab: React.FC<AIFeaturesTabProps> = ({ onToast }) => {
  return (
    <div className="space-y-6">
      <div className="text-center py-8 text-gray-400">
        <p className="text-lg font-medium mb-2">AI Features Removed</p>
        <p className="text-sm">
          Face detection and object detection features have been removed to reduce application size and improve performance.
        </p>
      </div>
    </div>
  );
};
