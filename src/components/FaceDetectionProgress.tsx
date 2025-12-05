import React, { useEffect, useState } from 'react';
import { FaceDetectionProgress as FaceDetectionProgressType } from '../types';
import { X, Play, Pause, Users } from 'lucide-react';

interface FaceDetectionProgressProps {
  progress: FaceDetectionProgressType | null;
  isPaused: boolean;
  onPause?: () => void;
  onResume?: () => void;
  onStop?: () => void;
  onClose?: () => void;
}

export const FaceDetectionProgress: React.FC<FaceDetectionProgressProps> = ({
  progress,
  isPaused,
  onPause,
  onResume,
  onStop,
  onClose,
}) => {
  const [isVisible, setIsVisible] = useState(false);
  const [shouldRender, setShouldRender] = useState(false);

  useEffect(() => {
    if (progress && progress.total > 0) {
      setShouldRender(true);
      setIsVisible(true);
    } else if (progress === null || progress.processed >= progress.total) {
      // Auto-hide after completion with a delay
      const timer = setTimeout(() => {
        setIsVisible(false);
        setTimeout(() => setShouldRender(false), 300); // Wait for fade animation
      }, 3000);
      return () => clearTimeout(timer);
    }
  }, [progress]);

  if (!shouldRender || !progress) {
    return null;
  }

  const percentage = progress.percentage;
  const isComplete = progress.processed >= progress.total;

  // Extract filename from path
  const currentFileName = progress.current_photo
    ? progress.current_photo.split(/[\\/]/).pop() || progress.current_photo
    : '';

  return (
    <div
      className={`fixed bottom-4 right-4 bg-gray-800 border border-gray-700 rounded-lg shadow-lg p-4 min-w-[320px] max-w-[400px] transition-opacity duration-300 z-50 ${
        isVisible ? 'opacity-100' : 'opacity-0'
      }`}
    >
      <div className="flex items-start justify-between mb-2">
        <div className="flex items-center gap-2 flex-1">
          <div className="p-1.5 bg-blue-500/20 rounded">
            <Users className="w-4 h-4 text-blue-400" />
          </div>
          <div className="flex-1">
            <h3 className="text-sm font-semibold text-white">
              {isComplete 
                ? 'Face Detection Complete' 
                : isPaused
                  ? 'Face Detection Paused'
                  : 'Detecting Faces'}
            </h3>
            <p className="text-xs text-gray-400 mt-1">
              {progress.processed} of {progress.total} photos ({percentage}%)
            </p>
          </div>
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
      <div className="w-full bg-gray-700 rounded-full h-2 mb-3 overflow-hidden">
        <div
          className={`h-full transition-all duration-300 ${
            isComplete ? 'bg-blue-500' : isPaused ? 'bg-yellow-500' : 'bg-blue-400'
          }`}
          style={{ width: `${percentage}%` }}
        />
      </div>

      {/* Current file being processed */}
      {!isComplete && currentFileName && (
        <p className="text-xs text-gray-400 truncate mb-3" title={progress.current_photo}>
          Processing: {currentFileName}
        </p>
      )}

      {isComplete && (
        <p className="text-xs text-green-400 mb-3">
          Face detection completed successfully
        </p>
      )}

      {/* Control buttons */}
      {!isComplete && (
        <div className="flex gap-2">
          {isPaused ? (
            <button
              onClick={onResume}
              className="flex-1 flex items-center justify-center gap-2 px-3 py-1.5 bg-blue-500 hover:bg-blue-600 text-white text-xs rounded transition-colors"
            >
              <Play className="w-3 h-3" />
              Resume
            </button>
          ) : (
            <button
              onClick={onPause}
              className="flex-1 flex items-center justify-center gap-2 px-3 py-1.5 bg-gray-700 hover:bg-gray-600 text-white text-xs rounded transition-colors"
            >
              <Pause className="w-3 h-3" />
              Pause
            </button>
          )}
          <button
            onClick={onStop}
            className="flex-1 px-3 py-1.5 bg-red-500/20 hover:bg-red-500/30 text-red-400 text-xs rounded transition-colors"
          >
            Stop
          </button>
        </div>
      )}
    </div>
  );
};
