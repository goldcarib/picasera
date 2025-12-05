import React, { useState, useEffect } from 'react';
import { Scan, Users, Download, AlertCircle } from 'lucide-react';
import { listen } from '@tauri-apps/api/event';
import { useTauri } from '../hooks';
import { useAppStore } from '../stores/appStore';

interface ModelStatus {
  yolo_available: boolean;
  face_available: boolean;
  yolo_path: string | null;
  face_path: string | null;
}

interface DownloadProgress {
  model: string;
  progress: number;
  downloaded: number;
  total: number;
}

export const AIToggleButtons: React.FC = () => {
  const { 
    checkModelStatus, 
    downloadYoloModelCommand, 
    downloadFaceModelCommand,
    getObjectDetectionStatus,
    getFaceDetectionStatus,
    startObjectDetectionBatch,
    stopObjectDetectionBatch,
    startFaceDetectionBatch,
    stopFaceDetectionBatch,
    verifyModelIntegrity,
  } = useTauri();
  
  const { 
    photos, 
    objectDetectionActive, 
    faceDetectionActive,
    setObjectDetectionActive,
    setFaceDetectionActive 
  } = useAppStore();
  
  const [modelStatus, setModelStatus] = useState<ModelStatus | null>(null);
  const [downloadingModel, setDownloadingModel] = useState<string | null>(null);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [downloadQueue, setDownloadQueue] = useState<string[]>([]);
  const [showObjectDetectionToast, setShowObjectDetectionToast] = useState(false);

  // Check model status on mount
  useEffect(() => {
    const loadModelStatus = async () => {
      try {
        const status = await checkModelStatus();
        setModelStatus(status);
      } catch (err) {
        console.error('Failed to check model status:', err);
      }
    };
    loadModelStatus();
  }, [checkModelStatus]);

  // Check detection status on mount
  useEffect(() => {
    const loadDetectionStatus = async () => {
      try {
        const objectStatus = await getObjectDetectionStatus();
        const faceStatus = await getFaceDetectionStatus();
        setObjectDetectionActive((objectStatus as any).is_running);
        setFaceDetectionActive((faceStatus as any).is_running);
      } catch (err) {
        console.error('Failed to check detection status:', err);
      }
    };
    loadDetectionStatus();
  }, [getObjectDetectionStatus, getFaceDetectionStatus]);

  // Process download queue when current download completes
  useEffect(() => {
    if (!downloadingModel && downloadQueue.length > 0) {
      const nextModel = downloadQueue[0];
      setDownloadQueue(prev => prev.slice(1));
      
      // Trigger the next download
      if (nextModel === 'YOLO') {
        handleObjectDetectionToggle();
      } else if (nextModel === 'Face Detection') {
        handleFaceDetectionToggle();
      }
    }
  }, [downloadingModel, downloadQueue]);

  // Listen for download progress events
  useEffect(() => {
    const unlistenProgress = listen('model-download-progress', (event: { payload: DownloadProgress }) => {
      setDownloadProgress(event.payload);
    });
    
    const unlistenComplete = listen('model-download-complete', async (event: { payload: { model: string } }) => {
      const modelName = event.payload.model;
      setDownloadingModel(null);
      setDownloadProgress(null);
      
      // Verify model integrity
      try {
        const modelFile = modelName === 'YOLO' ? 'yolov5s.onnx' : 'seeta_fd_frontal_v1.0.bin';
        const isValid = await verifyModelIntegrity(modelFile);
        
        if (!isValid) {
          setError(`Downloaded model appears corrupted. Please try again.`);
          return;
        }
      } catch (err) {
        console.error('Model verification failed:', err);
      }
      
      // Refresh model status
      const status = await checkModelStatus();
      setModelStatus(status);
    });
    
    const unlistenError = listen('model-download-error', (event: { payload: { error: string } }) => {
      setError(`Download failed: ${event.payload.error}`);
      setDownloadingModel(null);
      setDownloadProgress(null);
    });
    
    return () => {
      unlistenProgress.then((fn: () => void) => fn());
      unlistenComplete.then((fn: () => void) => fn());
      unlistenError.then((fn: () => void) => fn());
    };
  }, [checkModelStatus]);

  const handleObjectDetectionToggle = async () => {
    try {
      setError(null);
      
      // Check if model is available
      if (!modelStatus?.yolo_available) {
        // Check if already downloading something
        if (downloadingModel) {
          setDownloadQueue(prev => [...prev, 'YOLO']);
          return;
        }
        
        // Download model
        setDownloadingModel('YOLO');
        await downloadYoloModelCommand();
        // Model status will be updated by the download-complete event
        // After download completes, start detection
        await startObjectDetectionBatch(photos);
        setObjectDetectionActive(true);
        return;
      }
      
      // Toggle detection
      if (objectDetectionActive) {
        // Stop detection
        await stopObjectDetectionBatch();
        setObjectDetectionActive(false);
      } else {
        // Start detection
        await startObjectDetectionBatch(photos);
        setObjectDetectionActive(true);
        
        // Show toast notification
        setShowObjectDetectionToast(true);
        setTimeout(() => setShowObjectDetectionToast(false), 5000);
      }
    } catch (err) {
      setError(`Object detection error: ${err}`);
      console.error('Object detection toggle error:', err);
      setObjectDetectionActive(false);
    }
  };

  const handleFaceDetectionToggle = async () => {
    try {
      setError(null);
      
      // Check if model is available
      if (!modelStatus?.face_available) {
        // Check if already downloading something
        if (downloadingModel) {
          setDownloadQueue(prev => [...prev, 'Face Detection']);
          return;
        }
        
        // Download model
        setDownloadingModel('Face Detection');
        await downloadFaceModelCommand();
        // Model status will be updated by the download-complete event
        // After download completes, start detection
        await startFaceDetectionBatch();
        setFaceDetectionActive(true);
        return;
      }
      
      // Toggle detection
      if (faceDetectionActive) {
        // Stop detection
        await stopFaceDetectionBatch();
        setFaceDetectionActive(false);
      } else {
        // Start detection
        await startFaceDetectionBatch();
        setFaceDetectionActive(true);
      }
    } catch (err) {
      setError(`Face detection error: ${err}`);
      console.error('Face detection toggle error:', err);
      setFaceDetectionActive(false);
    }
  };

  return (
    <>
      {/* Object Detection Toggle - TEMPORARILY HIDDEN due to performance issues */}
      {/* TODO: Re-enable after implementing parallel processing with rayon */}
      {false && (
        <button
          onClick={handleObjectDetectionToggle}
          disabled={downloadingModel === 'YOLO'}
          className={`
            relative p-2 rounded-lg transition-all
            ${objectDetectionActive 
              ? 'bg-blue-600/20 text-blue-400 hover:bg-blue-600/30' 
              : 'bg-gray-800/50 text-gray-400 hover:bg-gray-700/50'
            }
            ${downloadingModel === 'YOLO' ? 'opacity-50 cursor-not-allowed' : ''}
          `}
          title="Object Detection"
        >
          <Scan className="w-5 h-5" />
          {objectDetectionActive && (
            <span className="absolute top-1 right-1 w-2 h-2 bg-blue-400 rounded-full animate-pulse" />
          )}
          {downloadingModel === 'YOLO' && (
            <span className="absolute top-1 right-1 w-2 h-2 bg-yellow-400 rounded-full animate-pulse" />
          )}
        </button>
      )}

      {/* Face Detection Toggle - HIDDEN (not ready for production) */}
      {false && (
        <button
          onClick={handleFaceDetectionToggle}
          disabled={downloadingModel === 'Face Detection'}
          className={`
            relative p-2 rounded-lg transition-all
            ${faceDetectionActive 
              ? 'bg-purple-600/20 text-purple-400 hover:bg-purple-600/30' 
              : 'bg-gray-800/50 text-gray-400 hover:bg-gray-700/50'
            }
            ${downloadingModel === 'Face Detection' ? 'opacity-50 cursor-not-allowed' : ''}
          `}
          title="Face Detection"
        >
          <Users className="w-5 h-5" />
          {faceDetectionActive && (
            <span className="absolute top-1 right-1 w-2 h-2 bg-purple-400 rounded-full animate-pulse" />
          )}
          {downloadingModel === 'Face Detection' && (
            <span className="absolute top-1 right-1 w-2 h-2 bg-yellow-400 rounded-full animate-pulse" />
          )}
        </button>
      )}

      {/* Download Progress Toast */}
      {downloadingModel && downloadProgress && (
        <div className="fixed bottom-4 right-4 bg-gray-800/95 backdrop-blur-sm rounded-lg p-4 shadow-xl border border-gray-700 min-w-[300px] z-50">
          <div className="flex items-start gap-3">
            <Download className="w-5 h-5 text-blue-400 animate-pulse flex-shrink-0 mt-0.5" />
            <div className="flex-1 min-w-0">
              <div className="text-sm font-medium text-white mb-1">
                Downloading {downloadingModel} model...
              </div>
              <div className="text-xs text-gray-400 mb-2">
                {downloadProgress.progress.toFixed(1)}% complete
              </div>
              <div className="w-full bg-gray-700 rounded-full h-1.5">
                <div 
                  className="bg-blue-500 h-1.5 rounded-full transition-all duration-300"
                  style={{ width: `${downloadProgress.progress}%` }}
                />
              </div>
              <div className="text-xs text-gray-500 mt-1">
                {(downloadProgress.downloaded / 1024 / 1024).toFixed(1)} MB / {(downloadProgress.total / 1024 / 1024).toFixed(1)} MB
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Error Toast */}
      {error && (
        <div className="fixed bottom-4 right-4 bg-red-900/95 backdrop-blur-sm rounded-lg p-4 shadow-xl border border-red-700 min-w-[300px] z-50">
          <div className="flex items-start gap-3">
            <AlertCircle className="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" />
            <div className="flex-1 min-w-0">
              <div className="text-sm font-medium text-white mb-1">Error</div>
              <div className="text-xs text-red-200 mb-2">{error}</div>
              {error.includes('Download') && (
                <button
                  onClick={() => {
                    setError(null);
                    // Retry the last download
                    if (downloadingModel === 'YOLO') {
                      handleObjectDetectionToggle();
                    } else if (downloadingModel === 'Face Detection') {
                      handleFaceDetectionToggle();
                    }
                  }}
                  className="text-xs px-3 py-1 bg-red-700 hover:bg-red-600 rounded transition-colors"
                >
                  Retry Download
                </button>
              )}
            </div>
            <button
              onClick={() => setError(null)}
              className="text-red-400 hover:text-red-300 transition-colors"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
              </svg>
            </button>
          </div>
        </div>
      )}

      {/* Object Detection Started Toast */}
      {showObjectDetectionToast && (
        <div className="fixed bottom-4 right-4 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg px-4 py-3 shadow-xl z-50">
          <div className="flex items-center gap-3">
            <div className="w-2 h-2 bg-blue-500 rounded-full animate-pulse" />
            <div>
              <div className="text-sm text-white font-medium">Object detection started</div>
              <div className="text-xs text-gray-400">Results will appear in search shortly</div>
            </div>
          </div>
        </div>
      )}
    </>
  );
};
