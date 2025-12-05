import React, { useState, useEffect } from 'react';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
import { ToastType } from '../Toast';

interface ObjectDetectionSectionProps {
  onToast: (message: string, type: ToastType) => void;
}

export const ObjectDetectionSection: React.FC<ObjectDetectionSectionProps> = ({ onToast }) => {
  const { startObjectDetectionBatch, pauseObjectDetectionBatch, resumeObjectDetectionBatch, stopObjectDetectionBatch, getObjectDetectionStatus, getObjectClassCounts, isObjectDetectionAvailable } = useTauri();
  const { photos, objectDetectionActive, setObjectDetectionActive } = useAppStore();
  const [isPaused, setIsPaused] = useState(false);
  const [detectionCount, setDetectionCount] = useState<number>(0);
  const [objectClassCount, setObjectClassCount] = useState<number>(0);
  const [modelAvailable, setModelAvailable] = useState(false);

  useEffect(() => {
    const loadStats = async () => {
      try {
        // Check model availability first (fast)
        const available = await isObjectDetectionAvailable();
        setModelAvailable(available);
        
        if (available) {
          // Load status first (fast)
          const status = await getObjectDetectionStatus();
          setObjectDetectionActive((status as any).is_running);
          setIsPaused((status as any).is_paused);
          
          // Load counts in background (can be slow)
          getObjectClassCounts().then(counts => {
            const totalDetections = counts.reduce((sum, [_, count]) => sum + count, 0);
            setDetectionCount(totalDetections);
            setObjectClassCount(counts.length);
          }).catch(error => {
            console.error('Failed to load object class counts:', error);
            // Set to 0 if fails
            setDetectionCount(0);
            setObjectClassCount(0);
          });
        }
      } catch (error) {
        console.error('Failed to load object detection statistics:', error);
      }
    };
    loadStats();
  }, [isObjectDetectionAvailable, getObjectClassCounts, getObjectDetectionStatus]);

  const handleStartDetection = async () => {
    if (objectDetectionActive) return;

    if (!confirm(`Start object detection for ${photos.length} photos?\n\nThis may take several minutes depending on your library size.`)) {
      return;
    }

    try {
      setObjectDetectionActive(true);
      await startObjectDetectionBatch(photos);
      onToast('Object detection started in background', 'success');
    } catch (error) {
      console.error('Failed to start object detection:', error);
      onToast(`Failed to start object detection: ${error}`, 'error');
      setObjectDetectionActive(false);
    }
  };

  const handlePauseDetection = async () => {
    try {
      await pauseObjectDetectionBatch();
      setIsPaused(true);
      onToast('Object detection paused', 'info');
    } catch (error) {
      console.error('Failed to pause object detection:', error);
      onToast(`Failed to pause: ${error}`, 'error');
    }
  };

  const handleResumeDetection = async () => {
    try {
      await resumeObjectDetectionBatch();
      setIsPaused(false);
      onToast('Object detection resumed', 'success');
    } catch (error) {
      console.error('Failed to resume object detection:', error);
      onToast(`Failed to resume: ${error}`, 'error');
    }
  };

  const handleStopDetection = async () => {
    if (!confirm('Stop object detection? Progress will be saved.')) {
      return;
    }

    try {
      await stopObjectDetectionBatch();
      setObjectDetectionActive(false);
      setIsPaused(false);
      onToast('Object detection stopped', 'info');
    } catch (error) {
      console.error('Failed to stop object detection:', error);
      onToast(`Failed to stop: ${error}`, 'error');
    }
  };

  if (!modelAvailable) {
    return (
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <rect x="3" y="3" width="7" height="7" strokeWidth="2" rx="1"/>
            <rect x="14" y="3" width="7" height="7" strokeWidth="2" rx="1"/>
            <rect x="3" y="14" width="7" height="7" strokeWidth="2" rx="1"/>
            <rect x="14" y="14" width="7" height="7" strokeWidth="2" rx="1"/>
          </svg>
          Object Detection
        </h3>
        <div className="bg-gray-800 rounded-lg p-4">
          <p className="text-yellow-400 mb-2">⚠️ YOLO model not available</p>
          <p className="text-sm text-gray-400">
            The object detection model needs to be downloaded. Run the setup script in src-tauri/download_yolo_model.ps1
          </p>
        </div>
      </section>
    );
  }

  return (
    <section>
      <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <rect x="3" y="3" width="7" height="7" strokeWidth="2" rx="1"/>
          <rect x="14" y="3" width="7" height="7" strokeWidth="2" rx="1"/>
          <rect x="3" y="14" width="7" height="7" strokeWidth="2" rx="1"/>
          <rect x="14" y="14" width="7" height="7" strokeWidth="2" rx="1"/>
        </svg>
        Object Detection
      </h3>
      <div className="bg-gray-800 rounded-lg p-4 space-y-4">
        <div>
          <p className="text-white font-medium mb-2">Object Detection Status</p>
          <div className="text-sm text-gray-400 space-y-1">
            <p>✓ {detectionCount} objects detected</p>
            <p>✓ {objectClassCount} different object types found</p>
            <p>✓ {photos.length} photos in library</p>
          </div>
        </div>

        <div>
          {!objectDetectionActive ? (
            <button
              onClick={handleStartDetection}
              className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors flex items-center justify-center gap-2"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 10l6 2-6 2V10z" />
              </svg>
              Start Object Detection
            </button>
          ) : (
            <div className="space-y-2">
              <div className="flex items-center gap-2 text-sm text-gray-400">
                <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-blue-500"></div>
                <span>{isPaused ? 'Paused' : 'Detecting objects...'}</span>
              </div>
              <div className="flex gap-2">
                {!isPaused ? (
                  <button
                    onClick={handlePauseDetection}
                    className="flex-1 px-4 py-2 bg-yellow-600 hover:bg-yellow-700 text-white rounded-lg transition-colors"
                  >
                    Pause
                  </button>
                ) : (
                  <button
                    onClick={handleResumeDetection}
                    className="flex-1 px-4 py-2 bg-green-600 hover:bg-green-700 text-white rounded-lg transition-colors"
                  >
                    Resume
                  </button>
                )}
                <button
                  onClick={handleStopDetection}
                  className="flex-1 px-4 py-2 bg-red-600 hover:bg-red-700 text-white rounded-lg transition-colors"
                >
                  Stop
                </button>
              </div>
            </div>
          )}
        </div>

        <div className="pt-4 border-t border-gray-700">
          <p className="text-xs text-gray-500">
            Tip: Object detection runs in the background and can be paused or stopped at any time. Progress is automatically saved.
          </p>
        </div>
      </div>
    </section>
  );
};
