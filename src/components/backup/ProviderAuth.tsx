import React, { useState } from 'react';
import { Cloud, HardDrive, Server, X, AlertCircle, CheckCircle, Loader } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';
import { SSHAuthForm } from './SSHAuthForm';
import { FTPAuthForm } from './FTPAuthForm';

type ProviderType = 'S3' | 'GoogleDrive' | 'Dropbox' | 'SSH' | 'FTP';

// Supported providers for initial release
// Note: FTP disabled - not fully implemented. Use SSH/SFTP for secure encrypted backups.
const SUPPORTED_PROVIDERS: ProviderType[] = ['SSH', 'GoogleDrive'];

interface ProviderAuthProps {
  onSuccess: () => void;
  onCancel: () => void;
}

interface S3Credentials {
  access_key: string;
  secret_key: string;
  session_token?: string;
}

export const ProviderAuth: React.FC<ProviderAuthProps> = ({ onSuccess, onCancel }) => {
  const [selectedProvider, setSelectedProvider] = useState<ProviderType>('SSH');
  const [error, setError] = useState<string | null>(null);
  const [success, setSuccess] = useState<string | null>(null);

  // S3 specific fields
  const [s3Bucket, setS3Bucket] = useState('');
  const [s3Region, setS3Region] = useState('us-east-1');
  const [s3AccessKey, setS3AccessKey] = useState('');
  const [s3SecretKey, setS3SecretKey] = useState('');
  const [s3SessionToken, setS3SessionToken] = useState('');
  const [s3Testing, setS3Testing] = useState(false);
  const [s3TestResult, setS3TestResult] = useState<'success' | 'error' | null>(null);

  const handleS3TestConnection = async () => {
    if (!s3Bucket || !s3Region || !s3AccessKey || !s3SecretKey) {
      setError('Please fill in all required S3 fields');
      return;
    }

    setS3Testing(true);
    setS3TestResult(null);
    setError(null);

    try {
      const credentials: S3Credentials = {
        access_key: s3AccessKey,
        secret_key: s3SecretKey,
      };

      if (s3SessionToken) {
        credentials.session_token = s3SessionToken;
      }

      // Test connection - providerType should be just the enum variant name
      await invoke('connect_cloud_provider', {
        providerType: 'AwsS3',
        credentialsJson: JSON.stringify(credentials),
      });

      setS3TestResult('success');
      setSuccess('Successfully connected to AWS S3!');
      setTimeout(() => {
        onSuccess();
      }, 1000);
    } catch (err) {
      setS3TestResult('error');
      setError(`S3 connection failed: ${err}`);
    } finally {
      setS3Testing(false);
    }
  };

  const handleOAuthProvider = async () => {
    setError('OAuth authentication for Google Drive and Dropbox will be implemented in a future update.');
  };

  const renderProviderForm = () => {
    switch (selectedProvider) {
      case 'S3':
        return (
          <div className="space-y-4">
            <div className="flex items-center space-x-2 text-gray-300 mb-4">
              <Cloud className="w-5 h-5" />
              <h3 className="text-lg font-medium">AWS S3 Configuration</h3>
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-300 mb-2">
                Bucket Name <span className="text-red-400">*</span>
              </label>
              <input
                type="text"
                value={s3Bucket}
                onChange={(e) => setS3Bucket(e.target.value)}
                className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="my-photo-backup"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-300 mb-2">
                Region <span className="text-red-400">*</span>
              </label>
              <select
                value={s3Region}
                onChange={(e) => setS3Region(e.target.value)}
                className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
              >
                <option value="us-east-1">US East (N. Virginia)</option>
                <option value="us-east-2">US East (Ohio)</option>
                <option value="us-west-1">US West (N. California)</option>
                <option value="us-west-2">US West (Oregon)</option>
                <option value="eu-west-1">EU (Ireland)</option>
                <option value="eu-central-1">EU (Frankfurt)</option>
                <option value="ap-southeast-1">Asia Pacific (Singapore)</option>
                <option value="ap-southeast-2">Asia Pacific (Sydney)</option>
                <option value="ap-northeast-1">Asia Pacific (Tokyo)</option>
              </select>
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-300 mb-2">
                Access Key ID <span className="text-red-400">*</span>
              </label>
              <input
                type="text"
                value={s3AccessKey}
                onChange={(e) => setS3AccessKey(e.target.value)}
                className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="AKIAIOSFODNN7EXAMPLE"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-300 mb-2">
                Secret Access Key <span className="text-red-400">*</span>
              </label>
              <input
                type="password"
                value={s3SecretKey}
                onChange={(e) => setS3SecretKey(e.target.value)}
                className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-300 mb-2">
                Session Token (Optional)
              </label>
              <input
                type="password"
                value={s3SessionToken}
                onChange={(e) => setS3SessionToken(e.target.value)}
                className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="For temporary credentials"
              />
              <p className="text-xs text-gray-400 mt-1">
                Only required if using temporary AWS credentials
              </p>
            </div>

            <button
              onClick={handleS3TestConnection}
              disabled={s3Testing || !s3Bucket || !s3Region || !s3AccessKey || !s3SecretKey}
              className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center justify-center space-x-2"
            >
              {s3Testing ? (
                <>
                  <Loader className="w-4 h-4 animate-spin" />
                  <span>Testing Connection...</span>
                </>
              ) : s3TestResult === 'success' ? (
                <>
                  <CheckCircle className="w-4 h-4" />
                  <span>Connection Successful!</span>
                </>
              ) : s3TestResult === 'error' ? (
                <>
                  <AlertCircle className="w-4 h-4" />
                  <span>Connection Failed - Retry</span>
                </>
              ) : (
                <span>Test Connection</span>
              )}
            </button>

            {s3TestResult === 'success' && (
              <div className="bg-green-500/10 border border-green-500 rounded-lg p-3 flex items-start">
                <CheckCircle className="w-5 h-5 text-green-500 mr-2 flex-shrink-0 mt-0.5" />
                <div>
                  <p className="text-green-500 text-sm font-medium">Connection Successful</p>
                  <p className="text-green-400 text-xs mt-1">
                    AWS S3 connection established successfully. Your credentials have been saved securely.
                  </p>
                </div>
              </div>
            )}
          </div>
        );

      case 'SSH':
        return (
          <SSHAuthForm
            onSuccess={() => {
              setSuccess('Successfully connected to SSH/SFTP server!');
              onSuccess();
            }}
            onError={setError}
          />
        );

      case 'FTP':
        return (
          <FTPAuthForm
            onSuccess={() => {
              setSuccess('Successfully connected to FTP server!');
              onSuccess();
            }}
            onError={setError}
          />
        );

      case 'GoogleDrive':
      case 'Dropbox':
        return (
          <div className="space-y-4">
            <div className="flex items-center space-x-2 text-gray-300 mb-4">
              <HardDrive className="w-5 h-5" />
              <h3 className="text-lg font-medium">{selectedProvider} Configuration</h3>
            </div>

            <div className="bg-blue-500/10 border border-blue-500/30 rounded-lg p-4 text-center">
              <p className="text-blue-300 mb-4">
                OAuth authentication for {selectedProvider} will be implemented in a future update.
              </p>
              <button
                onClick={handleOAuthProvider}
                disabled
                className="px-4 py-2 bg-gray-600 text-gray-400 rounded-lg cursor-not-allowed"
              >
                Connect with {selectedProvider}
              </button>
            </div>
          </div>
        );
    }
  };

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50 p-4">
      <div className="bg-gray-900 rounded-lg border border-gray-700 max-w-2xl w-full max-h-[90vh] overflow-y-auto">
        {/* Header */}
        <div className="sticky top-0 bg-gray-900 border-b border-gray-700 px-6 py-4 flex items-center justify-between">
          <h2 className="text-xl font-semibold text-white">Connect Backup Provider</h2>
          <button
            onClick={onCancel}
            className="text-gray-400 hover:text-white transition-colors"
          >
            <X className="w-5 h-5" />
          </button>
        </div>

        {/* Content */}
        <div className="p-6">
          {/* Provider Selection */}
          <div className="mb-6">
            <label className="block text-sm font-medium text-gray-300 mb-3">
              Select Backup Provider
            </label>
            <div className="grid grid-cols-2 md:grid-cols-3 gap-3">
              {SUPPORTED_PROVIDERS.map((provider) => (
                <button
                  key={provider}
                  onClick={() => setSelectedProvider(provider)}
                  className={`p-3 rounded-lg border-2 transition-all ${
                    selectedProvider === provider
                      ? 'border-blue-500 bg-blue-500/10'
                      : 'border-gray-600 bg-gray-800 hover:border-gray-500'
                  }`}
                >
                  <div className="flex flex-col items-center space-y-2">
                    {provider === 'S3' && <Cloud className="w-6 h-6 text-white" />}
                    {provider === 'GoogleDrive' && <HardDrive className="w-6 h-6 text-white" />}
                    {provider === 'Dropbox' && <Cloud className="w-6 h-6 text-white" />}
                    {provider === 'SSH' && <Server className="w-6 h-6 text-white" />}
                    {provider === 'FTP' && <Server className="w-6 h-6 text-white" />}
                    <span className="text-xs text-white">{provider}</span>
                  </div>
                </button>
              ))}
            </div>
          </div>

          {/* Provider Form */}
          <div className="bg-gray-800 rounded-lg p-6 border border-gray-700">
            {renderProviderForm()}
          </div>

          {/* Messages */}
          {error && (
            <div className="mt-4 bg-red-500/10 border border-red-500 rounded-lg p-4 flex items-start">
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
            <div className="mt-4 bg-green-500/10 border border-green-500 rounded-lg p-4 flex items-start">
              <CheckCircle className="w-5 h-5 text-green-500 mr-2 flex-shrink-0 mt-0.5" />
              <div className="flex-1">
                <p className="text-green-500 text-sm">{success}</p>
              </div>
              <button onClick={() => setSuccess(null)} className="text-green-500 hover:text-green-400">
                <X className="w-4 h-4" />
              </button>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="sticky bottom-0 bg-gray-900 border-t border-gray-700 px-6 py-4 flex justify-end space-x-3">
          <button
            onClick={onCancel}
            className="px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg transition-colors"
          >
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
};
