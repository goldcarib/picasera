import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { BackupStatus } from './BackupStatus';

export const CloudBackupSettings: React.FC = () => {
  const [isConnected, setIsConnected] = useState(false);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [authUrl, setAuthUrl] = useState<string | null>(null);
  const [authCode, setAuthCode] = useState('');

  // Check connection status on mount
  useEffect(() => {
    checkConnection();
  }, []);

  const checkConnection = async () => {
    try {
      const connected = await invoke<boolean>('is_google_drive_connected');
      setIsConnected(connected);
    } catch (err) {
      console.error('Failed to check connection:', err);
      setIsConnected(false);
    }
  };

  const handleConnect = async () => {
    setIsLoading(true);
    setError(null);

    try {
      // Start OAuth flow
      const url = await invoke<string>('start_google_drive_auth');
      setAuthUrl(url);

      // Open browser for user to authorize using Tauri's opener
      try {
        await openUrl(url);
      } catch (openError) {
        console.warn('Failed to open URL automatically:', openError);
        // URL will still be shown in the UI for manual opening
      }

      console.log('OAuth URL opened:', url);
    } catch (err) {
      setError(err as string);
      console.error('Failed to start auth:', err);
    } finally {
      setIsLoading(false);
    }
  };

  const handleCompleteAuth = async () => {
    if (!authCode.trim()) {
      setError('Please enter the authorization code');
      return;
    }

    setIsLoading(true);
    setError(null);

    try {
      await invoke('complete_google_drive_auth', { code: authCode.trim() });
      setIsConnected(true);
      setAuthUrl(null);
      setAuthCode('');
      console.log('Successfully connected to Google Drive!');
    } catch (err) {
      setError(err as string);
      console.error('Failed to complete auth:', err);
    } finally {
      setIsLoading(false);
    }
  };

  const handleDisconnect = async () => {
    if (!confirm('Are you sure you want to disconnect Google Drive?')) {
      return;
    }

    setIsLoading(true);
    setError(null);

    try {
      await invoke('disconnect_google_drive');
      setIsConnected(false);
      console.log('Disconnected from Google Drive');
    } catch (err) {
      setError(err as string);
      console.error('Failed to disconnect:', err);
    } finally {
      setIsLoading(false);
    }
  };

  const handleReset = () => {
    setAuthUrl(null);
    setAuthCode('');
    setError(null);
  };

  const handleSelectPhotos = async () => {
    setIsLoading(true);
    setError(null);

    try {
      // Open file picker for multiple image files
      const files = await open({
        multiple: true,
        filters: [{
          name: 'Images',
          extensions: ['jpg', 'jpeg', 'png', 'webp', 'heic', 'avif', 'tiff', 'tif', 'bmp', 'gif']
        }]
      });

      if (files && Array.isArray(files) && files.length > 0) {
        // Add selected photos to backup queue
        const added = await invoke<number>('add_photos_to_backup_queue', { 
          photo_paths: files 
        });
        
        console.log(`Added ${added} photos to backup queue`);
      }
    } catch (err) {
      setError(err as string);
      console.error('Failed to select photos:', err);
    } finally {
      setIsLoading(false);
    }
  };

  return (
    <div className="p-6 bg-neutral-900 rounded-lg">
      <h2 className="text-2xl font-semibold text-white mb-6">Cloud Backup Settings</h2>

      {/* Connection Status */}
      <div className="mb-6">
        <div className="flex items-center gap-3 mb-4">
          <div
            className={`w-3 h-3 rounded-full ${
              isConnected ? 'bg-green-500' : 'bg-gray-500'
            }`}
          />
          <span className="text-white">
            {isConnected ? 'Connected to Google Drive' : 'Not connected'}
          </span>
        </div>

        {/* Connect Button - only show when not connected and no auth in progress */}
        {!isConnected && !authUrl && (
          <button
            onClick={handleConnect}
            disabled={isLoading}
            className="px-6 py-3 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {isLoading ? 'Connecting...' : 'Connect Google Drive'}
          </button>
        )}

        {/* Disconnect Button - only show when connected */}
        {isConnected && (
          <button
            onClick={handleDisconnect}
            disabled={isLoading}
            className="px-6 py-3 bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {isLoading ? 'Disconnecting...' : 'Disconnect'}
          </button>
        )}
      </div>

      {/* Auth Code Input - only show when auth URL is set */}
      {authUrl && !isConnected && (
        <div className="mb-6 p-4 bg-neutral-800 rounded-lg">
          <p className="text-white mb-3">
            If the browser didn't open automatically, click this link to authorize:
          </p>
          <div className="mb-4 p-3 bg-neutral-700 rounded-lg">
            <div className="flex items-center gap-3 mb-2">
              <button
                onClick={() => openUrl(authUrl)}
                className="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors"
              >
                Open in Browser
              </button>
              <span className="text-gray-400 text-sm">or copy the URL below:</span>
            </div>
            <div className="text-blue-400 text-sm break-all font-mono bg-neutral-800 p-2 rounded">
              {authUrl}
            </div>
          </div>
          <p className="text-white mb-3">
            After authorizing in your browser, paste the authorization code here:
          </p>
          <div className="flex gap-3 mb-3">
            <input
              type="text"
              value={authCode}
              onChange={(e) => setAuthCode(e.target.value)}
              placeholder="Paste authorization code"
              className="flex-1 px-4 py-2 bg-neutral-700 text-white rounded-lg border border-neutral-600 focus:border-white/50 focus:outline-none"
            />
            <button
              onClick={handleCompleteAuth}
              disabled={isLoading || !authCode.trim()}
              className="px-6 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
            >
              {isLoading ? 'Verifying...' : 'Complete'}
            </button>
          </div>
          <button
            onClick={handleReset}
            className="text-sm text-gray-400 hover:text-white transition-colors"
          >
            Cancel
          </button>
        </div>
      )}

      {/* Error Display */}
      {error && (
        <div className="mb-6 p-4 bg-red-500/20 border border-red-500/50 rounded-lg">
          <p className="text-red-400">{error}</p>
        </div>
      )}

      {/* Backup Status - only show when connected */}
      {isConnected && (
        <div className="mb-6">
          <BackupStatus />
        </div>
      )}

      {/* Photo Selection - only show when connected */}
      {isConnected && (
        <div className="mb-6 p-4 bg-neutral-800 rounded-lg">
          <h3 className="text-white font-semibold mb-4">Add Photos to Backup</h3>
          <button
            onClick={handleSelectPhotos}
            disabled={isLoading}
            className="px-4 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {isLoading ? 'Adding...' : 'Select Photos'}
          </button>
          <p className="text-gray-400 text-sm mt-2">
            Choose photos from your computer to add to the backup queue
          </p>
        </div>
      )}

      {/* Info */}
      <div className="mt-8 p-4 bg-neutral-800 rounded-lg">
        <h3 className="text-white font-semibold mb-2">About Google Drive Backup</h3>
        <ul className="text-gray-400 text-sm space-y-1">
          <li>• Photos are backed up to a "Picasero Backups" folder in your Google Drive</li>
          <li>• 15GB free storage with Google Drive</li>
          <li>• Automatic incremental backups (coming soon)</li>
          <li>• Your photos remain private and encrypted in transit</li>
        </ul>
      </div>
    </div>
  );
};