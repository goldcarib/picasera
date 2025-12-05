import React, { useEffect, useState } from 'react';
import { ThumbnailProgress } from '../types';
import { X } from 'lucide-react';

interface ThumbnailProgressBarProps {
  progress: ThumbnailProgress | null;
  onClose?: () => void;
}

export const ThumbnailProgressBar: React.FC<ThumbnailProgressBarProps> = ({
  progress,
  onClose,
}) => {
  const [isVisible, setIsVisible] = useState(false);
  const [shouldRender, setShouldRender] = useState(false);

  useEffect(() => {
    if (progress && progress.total > 0) {
      setShouldRender(true);
      setIsVisible(true);
    } else if (progress === null || progress.completed >= progress.total) {
      // Auto-hide after completion with a delay
      const timer = setTimeout(() => {
        setIsVisible(false);
        setTimeout(() => setShouldRender(false), 300); // Wait for fade animation
      }, 2000);
      return () => clearTimeout(timer);
    }
  }, [progress]);

  if (!shouldRender || !progress) {
    return null;
  }

  const percentage = progress.total > 0 
    ? Math.round((progress.completed / progress.total) * 100) 
    : 0;

  const isComplete = progress.completed >= progress.total;
  const isFirst30 = progress.total <= 30;

  // Extract filename from path
  const currentFileName = progress.current_path
    ? progress.current_path.split(/[\\/]/).pop() || progress.current_path
    : '';

  // Note: Failed count tracking removed from ThumbnailProgress interface

  return (
    <div
      className={`fixed bottom-4 right-4 bg-gray-800 border border-gray-700 rounded-lg shadow-lg p-4 min-w-[320px] max-w-[400px] transition-opacity duration-300 ${
        isVisible ? 'opacity-100' : 'opacity-0'
      }`}
    >
      <div className="flex items-start justify-between mb-2">
        <div className="flex-1">
          <h3 className="text-sm font-semibold text-white">
            {isComplete 
              ? 'Thumbnails Generated' 
              : isFirst30 
                ? 'Generating first 30 thumbnails...' 
                : 'Generating Thumbnails'}
          </h3>
          <p className="text-xs text-gray-400 mt-1">
            {progress.completed} of {progress.total} {isFirst30 ? 'complete' : `(${percentage}%)`}
          </p>
        </div>
        {onClose && (
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-white transition-colors"
            aria-label="Close"
          >
            <X size={16} />
          </button>
        )}
      </div>

      {/* Progress bar */}
      <div className="w-full bg-gray-700 rounded-full h-2 mb-2 overflow-hidden">
        <div
          className={`h-full transition-all duration-300 ${
            isComplete ? 'bg-white/80' : 'bg-white/60'
          }`}
          style={{ width: `${percentage}%` }}
        />
      </div>

      {/* Current file being processed */}
      {!isComplete && currentFileName && (
        <p className="text-xs text-gray-400 truncate" title={progress.current_path}>
          Processing: {currentFileName}
        </p>
      )}

      {isComplete && (
        <p className="text-xs text-green-400">
          All thumbnails generated successfully
        </p>
      )}
    </div>
  );
};
