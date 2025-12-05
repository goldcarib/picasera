import React, { useEffect, useState } from 'react';
import { Download, X, AlertCircle, CheckCircle, Loader, FolderOpen, Cloud, HardDrive } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { listen } from '@tauri-apps/api/event';

interface CloudFile {
  path: string;
  size: number;
  modified: number;
  metadata?: string;
}

interface RestoreDialogProps {
  onClose: () => void;
  onSuccess?: (restoredPaths: string[]) => void;
}

interface RestoreProgress {
  status: 'started' | 'completed' | 'error';
  total: number;
  completed: number;
  paths?: string[];
  error?: string;
}

export const RestoreDialog: React.FC<RestoreDialogProps> = ({ onClose, onSuccess }) => {
  const [availableBackups, setAvailableBackups] = useState<CloudFile[]>([]);
  const [selectedFiles, setSelectedFiles] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [restoreDir, setRestoreDir] = useState<string>('');
  const [restoring, setRestoring] = useState(false);
  const [restoreProgress, setRestoreProgress] = useState<RestoreProgress | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  useEffect(() => {
    loadAvailableBackups();
    
    // Listen for restore progress events
    const unlisten = listen<RestoreProgress>('restore-progress', (event) => {
      setRestoreProgress(event.payload);
      
      if (event.payload.status === 'completed') {
        setRestoring(false);
        setSuccess(`Successfully restored ${event.payload.completed} photo(s)`);
        if (onSuccess && event.payload.paths) {
          onSuccess(event.payload.paths);
        }
      } else if (event.payload.status === 'error') {
        setRestoring(false);
        setError(`Restore failed: ${event.payload.error}`);
      }
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, [onSuccess]);

  const loadAvailableBackups = async () => {
    setLoading(true);
    setError(null);
    
    try {
      const backups = await invoke<CloudFile[]>('list_available_backups', {
        prefix: '',
      });
      setAvailableBackups(backups);
    } catch (err) {
      console.error('Failed to load backups:', err);
      setError(`Failed to load backups: ${err}`);
    } finally {
      setLoading(false);
    }
  };

  const handleSelectDirectory = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Select Restore Directory',
      });
      
      if (selected && typeof selected === 'string') {
        setRestoreDir(selected);
      }
    } catch (err) {
      console.error('Failed to select directory:', err);
      setError(`Failed to select directory: ${err}`);
    }
  };

  const toggleFileSelection = (path: string) => {
    const newSelection = new Set(selectedFiles);
    if (newSelection.has(path)) {
      newSelection.delete(path);
    } else {
      newSelection.add(path);
    }
    setSelectedFiles(newSelection);
  };

  const toggleSelectAll = () => {
    if (selectedFiles.size === availableBackups.length) {
      setSelectedFiles(new Set());
    } else {
      setSelectedFiles(new Set(availableBackups.map(f => f.path)));
    }
  };

  const handleRestore = async () => {
    if (selectedFiles.size === 0) {
      setError('Please select at least one file to restore');
      return;
    }

    if (!restoreDir) {
      setError('Please select a restore directory');
      return;
    }

    setRestoring(true);
    setError(null);
    setSuccess(null);
    setRestoreProgress(null);

    try {
      const remotePaths = Array.from(selectedFiles);
      await invoke<string[]>('restore_photos', {
        remotePaths,
        localDir: restoreDir,
      });
    } catch (err) {
      console.error('Restore failed:', err);
      setError(`Restore failed: ${err}`);
      setRestoring(false);
    }
  };

  const formatBytes = (bytes: number): string => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${(bytes / Math.pow(k, i)).toFixed(2)} ${sizes[i]}`;
  };

  const formatDate = (timestamp: number): string => {
    const date = new Date(timestamp * 1000);
    return date.toLocaleString();
  };

  const getFileName = (path: string): string => {
    return path.split('/').pop() || path;
  };

  const totalSelectedSize = Array.from(selectedFiles).reduce((sum, path) => {
    const file = availableBackups.find(f => f.path === path);
    return sum + (file?.size || 0);
  }, 0);

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
      <div className="bg-gray-900 rounded-lg border border-gray-700 max-w-4xl w-full max-h-[90vh] flex flex-col">
        {/* Header */}
        <div className="border-b border-gray-700 px-6 py-4 flex items-center justify-between flex-shrink-0">
          <div className="flex items-center space-x-3">
            <Download className="w-6 h-6 text-blue-400" />
            <h2 className="text-xl font-semibold text-white">Restore from Backup</h2>
          </div>
          <button
            onClick={onClose}
            disabled={restoring}
            className="text-gray-400 hover:text-white transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6 space-y-6">
          {/* Restore Directory Selection */}
          <div className="bg-gray-800 rounded-lg p-4 border border-gray-700">
            <label className="block text-sm font-medium text-gray-300 mb-3">
              Restore Directory
            </label>
            <div className="flex items-center space-x-3">
              <button
                onClick={handleSelectDirectory}
                disabled={restoring}
                className="px-4 py-2 bg-gray-700 hover:bg-gray-600 disabled:bg-gray-700 disabled:opacity-50 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center space-x-2"
              >
                <FolderOpen className="w-4 h-4" />
                <span>Select Directory</span>
              </button>
              {restoreDir && (
                <div className="flex-1 flex items-center space-x-2 text-sm">
                  <HardDrive className="w-4 h-4 text-gray-400 flex-shrink-0" />
                  <span className="text-gray-300 truncate" title={restoreDir}>
                    {restoreDir}
                  </span>
                </div>
              )}
            </div>
          </div>

          {/* Available Backups */}
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <h3 className="text-lg font-medium text-white">Available Backups</h3>
              {availableBackups.length > 0 && (
                <button
                  onClick={toggleSelectAll}
                  disabled={restoring}
                  className="text-sm text-blue-400 hover:text-blue-300 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  {selectedFiles.size === availableBackups.length ? 'Deselect All' : 'Select All'}
                </button>
              )}
            </div>

            {loading ? (
              <div className="bg-gray-800 rounded-lg p-8 border border-gray-700 flex items-center justify-center">
                <Loader className="w-8 h-8 text-blue-400 animate-spin" />
              </div>
            ) : availableBackups.length === 0 ? (
              <div className="bg-gray-800 rounded-lg p-8 border border-gray-700 text-center">
                <Cloud className="w-12 h-12 text-gray-600 mx-auto mb-3" />
                <p className="text-gray-400 text-sm">No backups found</p>
                <p className="text-gray-500 text-xs mt-1">
                  Start a backup to see files here
                </p>
              </div>
            ) : (
              <div className="bg-gray-800 rounded-lg border border-gray-700 max-h-96 overflow-y-auto">
                {availableBackups.map((file) => (
                  <div
                    key={file.path}
                    onClick={() => !restoring && toggleFileSelection(file.path)}
                    className={`p-4 border-b border-gray-700 last:border-b-0 cursor-pointer transition-colors ${
                      selectedFiles.has(file.path)
                        ? 'bg-blue-500/10 hover:bg-blue-500/20'
                        : 'hover:bg-gray-700/50'
                    } ${restoring ? 'opacity-50 cursor-not-allowed' : ''}`}
                  >
                    <div className="flex items-start space-x-3">
                      <input
                        type="checkbox"
                        checked={selectedFiles.has(file.path)}
                        onChange={() => toggleFileSelection(file.path)}
                        disabled={restoring}
                        className="mt-1 w-4 h-4 rounded border-gray-600 bg-gray-700 text-blue-500 focus:ring-2 focus:ring-blue-500 disabled:opacity-50 disabled:cursor-not-allowed"
                        onClick={(e) => e.stopPropagation()}
                      />
                      <div className="flex-1 min-w-0">
                        <p className="text-white text-sm font-medium truncate" title={file.path}>
                          {getFileName(file.path)}
                        </p>
                        <p className="text-gray-400 text-xs mt-1 truncate" title={file.path}>
                          {file.path}
                        </p>
                        <div className="flex items-center space-x-4 mt-2 text-xs text-gray-500">
                          <span>{formatBytes(file.size)}</span>
                          <span>•</span>
                          <span>{formatDate(file.modified)}</span>
                        </div>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Selection Summary */}
          {selectedFiles.size > 0 && (
            <div className="bg-blue-500/10 border border-blue-500/30 rounded-lg p-4">
              <div className="flex items-center justify-between text-sm">
                <span className="text-blue-300">
                  {selectedFiles.size} file(s) selected
                </span>
                <span className="text-blue-300 font-medium">
                  Total: {formatBytes(totalSelectedSize)}
                </span>
              </div>
            </div>
          )}

          {/* Restore Progress */}
          {restoreProgress && restoreProgress.status === 'started' && (
            <div className="bg-gray-800 rounded-lg p-4 border border-gray-700 space-y-3">
              <div className="flex items-center space-x-2 text-blue-400">
                <Loader className="w-4 h-4 animate-spin" />
                <span className="text-sm font-medium">Restoring photos...</span>
              </div>
              
              <div className="space-y-2">
                <div className="flex items-center justify-between text-xs text-gray-400">
                  <span>{restoreProgress.completed} of {restoreProgress.total}</span>
                  <span>{Math.round((restoreProgress.completed / restoreProgress.total) * 100)}%</span>
                </div>
                
                <div className="w-full bg-gray-700 rounded-full h-2">
                  <div
                    className="bg-blue-400 h-2 rounded-full transition-all duration-200"
                    style={{ width: `${(restoreProgress.completed / restoreProgress.total) * 100}%` }}
                  ></div>
                </div>
              </div>
            </div>
          )}

          {/* Messages */}
          {error && (
            <div className="bg-red-500/10 border border-red-500 rounded-lg p-4 flex items-start">
              <AlertCircle className="w-5 h-5 text-red-500 mr-2 flex-shrink-0 mt-0.5" />
              <div className="flex-1">
                <p className="text-red-500 text-sm">{error}</p>
              </div>
              <button onClick={() => setError(null)} className="text-red-500 hover:text-red-400">
                <X className="w-4 h-4" />
              </button>
            </div>
          )}

          {success && (
            <div className="bg-green-500/10 border border-green-500 rounded-lg p-4 flex items-start">
              <CheckCircle className="w-5 h-5 text-green-500 mr-2 flex-shrink-0 mt-0.5" />
              <div className="flex-1">
                <p className="text-green-500 text-sm font-medium">{success}</p>
                <p className="text-green-400 text-xs mt-1">
                  Photos have been restored to the selected directory
                </p>
              </div>
              <button onClick={() => setSuccess(null)} className="text-green-500 hover:text-green-400">
                <X className="w-4 h-4" />
              </button>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="border-t border-gray-700 px-6 py-4 flex justify-between items-center flex-shrink-0">
          <button
            onClick={loadAvailableBackups}
            disabled={loading || restoring}
            className="px-4 py-2 bg-gray-700 hover:bg-gray-600 disabled:bg-gray-700 disabled:opacity-50 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center space-x-2"
          >
            {loading ? (
              <>
                <Loader className="w-4 h-4 animate-spin" />
                <span>Loading...</span>
              </>
            ) : (
              <>
                <Cloud className="w-4 h-4" />
                <span>Refresh</span>
              </>
            )}
          </button>

          <div className="flex space-x-3">
            <button
              onClick={onClose}
              disabled={restoring}
              className="px-4 py-2 bg-gray-700 hover:bg-gray-600 disabled:bg-gray-700 disabled:opacity-50 disabled:cursor-not-allowed text-white rounded-lg transition-colors"
            >
              {success ? 'Close' : 'Cancel'}
            </button>
            <button
              onClick={handleRestore}
              disabled={restoring || selectedFiles.size === 0 || !restoreDir}
              className="px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center space-x-2"
            >
              {restoring ? (
                <>
                  <Loader className="w-4 h-4 animate-spin" />
                  <span>Restoring...</span>
                </>
              ) : (
                <>
                  <Download className="w-4 h-4" />
                  <span>Restore Selected</span>
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
