import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

interface BackupProgress {
  current_file?: string;
  completed_files?: number;
  total_files?: number;
  progress_percent?: number;
  queue_size?: number;
}

interface BackupEvent {
  processed_files?: number;
  total_files?: number;
  errors?: number;
  filename?: string;
  file_id?: string;
  error?: string;
}

export const BackupStatus: React.FC = () => {
  const [isConnected, setIsConnected] = useState(false);
  const [queueSize, setQueueSize] = useState(0);
  const [isBackingUp, setIsBackingUp] = useState(false);
  const [progress, setProgress] = useState<BackupProgress>({});
  const [lastBackupResult, setLastBackupResult] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // Check connection and queue status
  useEffect(() => {
    checkStatus();
  }, []);

  // Listen for backup events
  useEffect(() => {
    const unlistenPromises = [
      listen('backup-started', (event) => {
        const data = event.payload as BackupEvent;
        setIsBackingUp(true);
        setProgress({ total_files: data.total_files, completed_files: 0 });
        setError(null);
        setLastBackupResult(null);
      }),

      listen('backup-progress', (event) => {
        const data = event.payload as BackupProgress;
        setProgress(data);
      }),

      listen('backup-file-complete', (event) => {
        const data = event.payload as BackupEvent;
        console.log(`Uploaded: ${data.filename} (ID: ${data.file_id})`);
      }),

      listen('backup-file-error', (event) => {
        const data = event.payload as BackupEvent;
        console.error(`Failed to upload ${data.filename}: ${data.error}`);
      }),

      listen('backup-complete', (event) => {
        const data = event.payload as BackupEvent;
        setIsBackingUp(false);
        setProgress({});
        
        if (data.errors && data.errors > 0) {
          setLastBackupResult(`Completed with ${data.errors} errors`);
        } else {
          setLastBackupResult(`Successfully backed up ${data.processed_files} photos`);
        }
        
        // Refresh queue size
        checkQueueSize();
      }),

      listen('backup-queue-empty', () => {
        setIsBackingUp(false);
        setProgress({});
        setLastBackupResult('Backup queue is empty');
      }),
    ];

    return () => {
      Promise.all(unlistenPromises).then(unlisteners => {
        unlisteners.forEach(unlisten => unlisten());
      });
    };
  }, []);

  const checkStatus = async () => {
    try {
      const connected = await invoke<boolean>('is_backup_connected');
      setIsConnected(connected);
      
      if (connected) {
        await checkQueueSize();
      }
    } catch (err) {
      console.error('Failed to check backup status:', err);
      setIsConnected(false);
    }
  };

  const checkQueueSize = async () => {
    try {
      const size = await invoke<number>('get_backup_queue_status');
      setQueueSize(size);
    } catch (err) {
      console.error('Failed to check queue size:', err);
    }
  };

  const handleStartBackup = async () => {
    if (queueSize === 0) {
      setError('No photos in backup queue');
      return;
    }

    try {
      setError(null);
      const result = await invoke<string>('process_entire_backup_queue');
      console.log('Backup result:', result);
    } catch (err) {
      setError(err as string);
      setIsBackingUp(false);
      console.error('Backup failed:', err);
    }
  };

  const handleClearQueue = async () => {
    if (!confirm('Are you sure you want to clear the backup queue?')) {
      return;
    }

    try {
      await invoke('clear_google_backup_queue');
      setQueueSize(0);
      setLastBackupResult('Backup queue cleared');
    } catch (err) {
      setError(err as string);
      console.error('Failed to clear queue:', err);
    }
  };

  if (!isConnected) {
    return (
      <div className="p-4 bg-neutral-800 rounded-lg">
        <p className="text-gray-400">Google Drive not connected</p>
      </div>
    );
  }

  return (
    <div className="p-4 bg-neutral-800 rounded-lg">
      <h3 className="text-white font-semibold mb-4">Backup Status</h3>

      {/* Queue Status */}
      <div className="mb-4">
        <div className="flex items-center justify-between mb-2">
          <span className="text-gray-400">Queue:</span>
          <span className="text-white">{queueSize} photos</span>
        </div>

        {isBackingUp && progress.total_files && (
          <div className="mb-2">
            <div className="flex items-center justify-between text-sm mb-1">
              <span className="text-gray-400">Progress:</span>
              <span className="text-white">
                {progress.completed_files || 0} of {progress.total_files}
              </span>
            </div>
            
            {/* Progress Bar */}
            <div className="w-full bg-neutral-700 rounded-full h-2">
              <div
                className="bg-white h-2 rounded-full transition-all duration-300"
                style={{
                  width: `${progress.progress_percent || 0}%`
                }}
              />
            </div>
            
            {progress.current_file && (
              <p className="text-sm text-gray-400 mt-1 truncate">
                Uploading: {progress.current_file}
              </p>
            )}
          </div>
        )}
      </div>

      {/* Action Buttons */}
      <div className="flex gap-3 mb-4">
        <button
          onClick={handleStartBackup}
          disabled={isBackingUp || queueSize === 0}
          className="px-4 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
        >
          {isBackingUp ? 'Backing up...' : 'Start Backup'}
        </button>

        {queueSize > 0 && !isBackingUp && (
          <button
            onClick={handleClearQueue}
            className="px-4 py-2 bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded-lg transition-colors"
          >
            Clear Queue
          </button>
        )}
      </div>

      {/* Status Messages */}
      {error && (
        <div className="mb-4 p-3 bg-red-500/20 border border-red-500/50 rounded-lg">
          <p className="text-red-400 text-sm">{error}</p>
        </div>
      )}

      {lastBackupResult && (
        <div className="mb-4 p-3 bg-green-500/20 border border-green-500/50 rounded-lg">
          <p className="text-green-400 text-sm">{lastBackupResult}</p>
        </div>
      )}

      {/* Instructions */}
      {queueSize === 0 && !isBackingUp && (
        <div className="p-3 bg-neutral-700 rounded-lg">
          <p className="text-gray-400 text-sm">
            No photos in backup queue. Add photos from the gallery to start backing up.
          </p>
        </div>
      )}
    </div>
  );
};