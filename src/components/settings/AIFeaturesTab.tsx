import React from 'react';
import { ToastType } from '../Toast';
import { FaceDetectionSection } from './FaceDetectionSection';
import { ObjectDetectionSection } from './ObjectDetectionSection';

interface AIFeaturesTabProps {
  onToast: (message: string, type: ToastType) => void;
}

export const AIFeaturesTab: React.FC<AIFeaturesTabProps> = ({ onToast }) => {
  return (
    <div className="space-y-6">
      <FaceDetectionSection onToast={onToast} />
      {/* ObjectDetectionSection temporarily hidden due to performance issues */}
      {/* TODO: Re-enable after implementing parallel processing with rayon */}
      {false && <ObjectDetectionSection onToast={onToast} />}
    </div>
  );
};
