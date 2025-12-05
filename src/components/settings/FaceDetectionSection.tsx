import React, { useState, useEffect } from 'react';
import { useTauri } from '../../hooks';
import { useAppStore } from '../../stores/appStore';
import { ToastType } from '../Toast';

interface FaceDetectionSectionProps {
  onToast: (message: string, type: ToastType) => void;
}

export const FaceDetectionSection: React.FC<FaceDetectionSectionProps> = ({ onToast }) => {
  const { startFaceDetectionBatch, pauseFaceDetectionBatch, resumeFaceDetectionBatch, stopFaceDetectionBatch, getFaceDetectionStatus, loadFaces } = useTauri();
  const { photos, faceDetectionActive, setFaceDetectionActive } = useAppStore();
  const [isPaused, setIsPaused] = useState(false);
  const [faceCount, setFaceCount] = useState<number>(0);
  const [peopleCount, setPeopleCount] = useState<number>(0);

  useEffect(() => {
    const loadStats = async () => {
      try {
        const faceDb = await loadFaces();
        setFaceCount(faceDb.faces.length);
        setPeopleCount(faceDb.people.length);
        
        const status = await getFaceDetectionStatus();
        setFaceDetectionActive(status.is_running);
        setIsPaused(status.is_paused);
      } catch (error) {
        console.error('Failed to load face statistics:', error);
      }
    };
    loadStats();
  }, [loadFaces, getFaceDetectionStatus]);

  const handleStartDetection = async () => {
    if (faceDetectionActive) return;

    if (!confirm(`Start face detection for ${photos.length} photos?\n\nThis may take several minutes depending on your library size.`)) {
      return;
    }

    try {
      setFaceDetectionActive(true);
      await startFaceDetectionBatch();
      onToast('Face detection started in background', 'success');
    } catch (error) {
      console.error('Failed to start face detection:', error);
      onToast(`Failed to start face detection: ${error}`, 'error');
      setFaceDetectionActive(false);
    }
  };

  const handlePauseDetection = async () => {
    try {
      await pauseFaceDetectionBatch();
      setIsPaused(true);
      onToast('Face detection paused', 'info');
    } catch (error) {
      console.error('Failed to pause face detection:', error);
      onToast(`Failed to pause: ${error}`, 'error');
    }
  };

  const handleResumeDetection = async () => {
    try {
      await resumeFaceDetectionBatch();
      setIsPaused(false);
      onToast('Face detection resumed', 'success');
    } catch (error) {
      console.error('Failed to resume face detection:', error);
      onToast(`Failed to resume: ${error}`, 'error');
    }
  };

  const handleStopDetection = async () => {
    if (!confirm('Stop face detection? Progress will be saved.')) {
      return;
    }

    try {
      await stopFaceDetectionBatch();
      setFaceDetectionActive(false);
      setIsPaused(false);
      onToast('Face detection stopped', 'info');
    } catch (error) {
      console.error('Failed to stop face detection:', error);
      onToast(`Failed to stop: ${error}`, 'error');
    }
  };

  return (
    <section>
      <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" />
        </svg>
        Face Detection
      </h3>
      <div className="bg-gray-800 rounded-lg p-4 space-y-4">
        <div>
          <p className="text-white font-medium mb-2">Face Detection Status</p>
          <div className="text-sm text-gray-400 space-y-1">
            <p>✓ {faceCount} faces detected</p>
            <p>✓ {peopleCount} people tagged</p>
            {faceDetectionActive && (
              <p className="text-yellow-400">
                {isPaused ? '⏸ Detection paused' : '🔄 Detection in progress...'}
              </p>
            )}
          </div>
        </div>

        <div>
          <p className="text-white font-medium mb-2">Detect Faces</p>
          <p className="text-sm text-gray-400 mb-4">
            Automatically detect faces in all photos. You can then tag faces with names and filter photos by person.
          </p>
          
          {!faceDetectionActive ? (
            <button
              onClick={handleStartDetection}
              className="w-full flex items-center justify-center gap-2 bg-white/90 hover:bg-white text-black px-4 py-2 rounded-lg transition-colors font-medium"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" />
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
              Start Face Detection
            </button>
          ) : (
            <div className="space-y-2">
              {isPaused ? (
                <button
                  onClick={handleResumeDetection}
                  className="w-full flex items-center justify-center gap-2 bg-blue-500 hover:bg-blue-600 text-white px-4 py-2 rounded-lg transition-colors font-medium"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" />
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                  Resume Detection
                </button>
              ) : (
                <button
                  onClick={handlePauseDetection}
                  className="w-full flex items-center justify-center gap-2 bg-yellow-500 hover:bg-yellow-600 text-white px-4 py-2 rounded-lg transition-colors font-medium"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 9v6m4-6v6m7-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                  Pause Detection
                </button>
              )}
              <button
                onClick={handleStopDetection}
                className="w-full flex items-center justify-center gap-2 bg-red-500/20 hover:bg-red-500/30 text-red-400 px-4 py-2 rounded-lg transition-colors"
              >
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 10a1 1 0 011-1h4a1 1 0 011 1v4a1 1 0 01-1 1h-4a1 1 0 01-1-1v-4z" />
                </svg>
                Stop Detection
              </button>
            </div>
          )}
        </div>

        <div className="pt-4 border-t border-gray-700">
          <p className="text-xs text-gray-500">
            Tip: Face detection runs in the background and can be paused or stopped at any time. Progress is automatically saved.
          </p>
        </div>
      </div>
    </section>
  );
};
