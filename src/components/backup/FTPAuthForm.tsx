import React, { useState } from 'react';
import { Server, Lock, Shield, AlertCircle, CheckCircle, Loader } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

interface FTPAuthFormProps {
  onSuccess: () => void;
  onError: (error: string) => void;
}

interface FTPCredentials {
  hostname: string;
  port: number;
  username: string;
  password: string;
  mode: 'Plain' | 'Ftps';
  passive: boolean;
}

export const FTPAuthForm: React.FC<FTPAuthFormProps> = ({ onSuccess, onError }) => {
  const [hostname, setHostname] = useState('');
  const [port, setPort] = useState(21);
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [remotePath, setRemotePath] = useState('/backup');
  const [useTls, setUseTls] = useState(false);
  const [passiveMode, setPassiveMode] = useState(true);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<'success' | 'error' | null>(null);

  const handleTestConnection = async () => {
    if (!hostname || !username || !password) {
      onError('Please fill in all required fields');
      return;
    }

    setTesting(true);
    setTestResult(null);

    try {
      // Build credentials object matching Rust FtpCredentials struct
      const credentials: FTPCredentials = {
        hostname,
        port,
        username,
        password,
        mode: useTls ? 'Ftps' : 'Plain',
        passive: passiveMode,
      };

      // Test connection - providerType should be just the enum variant name
      await invoke('connect_cloud_provider', {
        providerType: 'Ftp',
        credentialsJson: JSON.stringify(credentials),
      });

      setTestResult('success');
      setTimeout(() => {
        onSuccess();
      }, 1000);
    } catch (err) {
      setTestResult('error');
      onError(`Connection test failed: ${err}`);
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center space-x-2 text-gray-300 mb-4">
        <Server className="w-5 h-5" />
        <h3 className="text-lg font-medium">FTP/FTPS Configuration</h3>
      </div>

      {/* Hostname */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Hostname <span className="text-red-400">*</span>
        </label>
        <input
          type="text"
          value={hostname}
          onChange={(e) => setHostname(e.target.value)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="ftp.example.com or 192.168.1.100"
        />
      </div>

      {/* Port */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Port <span className="text-red-400">*</span>
        </label>
        <input
          type="number"
          value={port}
          onChange={(e) => setPort(parseInt(e.target.value) || 21)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="21"
          min="1"
          max="65535"
        />
        <p className="text-xs text-gray-400 mt-1">
          Standard FTP: 21, FTPS: 990
        </p>
      </div>

      {/* Username */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Username <span className="text-red-400">*</span>
        </label>
        <input
          type="text"
          value={username}
          onChange={(e) => setUsername(e.target.value)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="username"
        />
      </div>

      {/* Password */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Password <span className="text-red-400">*</span>
        </label>
        <input
          type="password"
          value={password}
          onChange={(e) => setPassword(e.target.value)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="Enter password"
        />
      </div>

      {/* Remote Path */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Remote Path
        </label>
        <input
          type="text"
          value={remotePath}
          onChange={(e) => setRemotePath(e.target.value)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="/backup"
        />
        <p className="text-xs text-gray-400 mt-1">
          Directory on the FTP server where backups will be stored
        </p>
      </div>

      {/* Connection Options */}
      <div className="space-y-3 bg-gray-800 rounded-lg p-4 border border-gray-700">
        <h4 className="text-sm font-medium text-gray-300 mb-2">Connection Options</h4>
        
        {/* FTPS Toggle */}
        <div className="flex items-center justify-between">
          <div className="flex items-center space-x-2">
            <Shield className="w-4 h-4 text-gray-400" />
            <div>
              <label className="text-sm text-white">Use FTPS (TLS)</label>
              <p className="text-xs text-gray-400">Encrypt connection with TLS/SSL</p>
            </div>
          </div>
          <label className="relative inline-flex items-center cursor-pointer">
            <input
              type="checkbox"
              checked={useTls}
              onChange={(e) => {
                setUseTls(e.target.checked);
                // Suggest port change when toggling FTPS
                if (e.target.checked && port === 21) {
                  setPort(990);
                } else if (!e.target.checked && port === 990) {
                  setPort(21);
                }
              }}
              className="sr-only peer"
            />
            <div className="w-11 h-6 bg-gray-600 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-blue-500 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-blue-600"></div>
          </label>
        </div>

        {/* Passive Mode Toggle */}
        <div className="flex items-center justify-between">
          <div className="flex items-center space-x-2">
            <Lock className="w-4 h-4 text-gray-400" />
            <div>
              <label className="text-sm text-white">Passive Mode</label>
              <p className="text-xs text-gray-400">Recommended for firewalls/NAT</p>
            </div>
          </div>
          <label className="relative inline-flex items-center cursor-pointer">
            <input
              type="checkbox"
              checked={passiveMode}
              onChange={(e) => setPassiveMode(e.target.checked)}
              className="sr-only peer"
            />
            <div className="w-11 h-6 bg-gray-600 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-blue-500 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-blue-600"></div>
          </label>
        </div>
      </div>

      {/* Security Warning for non-TLS */}
      {!useTls && (
        <div className="bg-yellow-500/10 border border-yellow-500/30 rounded-lg p-3 flex items-start">
          <AlertCircle className="w-5 h-5 text-yellow-500 mr-2 flex-shrink-0 mt-0.5" />
          <div>
            <p className="text-yellow-500 text-sm font-medium">Unencrypted Connection</p>
            <p className="text-yellow-400 text-xs mt-1">
              Without FTPS, your credentials and data will be transmitted in plain text. Consider enabling FTPS for better security.
            </p>
          </div>
        </div>
      )}

      {/* Test Connection Button */}
      <button
        onClick={handleTestConnection}
        disabled={testing || !hostname || !username || !password}
        className="w-full px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-600 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center justify-center space-x-2"
      >
        {testing ? (
          <>
            <Loader className="w-4 h-4 animate-spin" />
            <span>Testing Connection...</span>
          </>
        ) : testResult === 'success' ? (
          <>
            <CheckCircle className="w-4 h-4" />
            <span>Connection Successful!</span>
          </>
        ) : testResult === 'error' ? (
          <>
            <AlertCircle className="w-4 h-4" />
            <span>Connection Failed - Retry</span>
          </>
        ) : (
          <span>Test Connection</span>
        )}
      </button>

      {testResult === 'success' && (
        <div className="bg-green-500/10 border border-green-500 rounded-lg p-3 flex items-start">
          <CheckCircle className="w-5 h-5 text-green-500 mr-2 flex-shrink-0 mt-0.5" />
          <div>
            <p className="text-green-500 text-sm font-medium">Connection Successful</p>
            <p className="text-green-400 text-xs mt-1">
              FTP{useTls ? 'S' : ''} connection established successfully. Your credentials have been saved securely.
            </p>
          </div>
        </div>
      )}
    </div>
  );
};
