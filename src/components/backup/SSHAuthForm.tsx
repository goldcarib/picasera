import React, { useState } from 'react';
import { Server, Key, Lock, AlertCircle, CheckCircle, Loader } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

interface SSHAuthFormProps {
  onSuccess: () => void;
  onError: (error: string) => void;
}

// @ts-ignore - Interface defined for future use
interface SSHCredentials {
  hostname: string;
  port: number;
  username: string;
  password?: string;
  private_key_path?: string;
  use_agent?: boolean;
}

export const SSHAuthForm: React.FC<SSHAuthFormProps> = ({ onSuccess, onError }) => {
  const [hostname, setHostname] = useState('');
  const [port, setPort] = useState(22);
  const [username, setUsername] = useState('');
  const [authMethod, setAuthMethod] = useState<'password' | 'key' | 'agent'>('password');
  const [password, setPassword] = useState('');
  const [privateKeyPath, setPrivateKeyPath] = useState('');
  const [remotePath, setRemotePath] = useState('/backup');
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<'success' | 'error' | null>(null);

  const handleSelectPrivateKey = async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        title: 'Select SSH Private Key',
      });

      if (selected && typeof selected === 'string') {
        setPrivateKeyPath(selected);
      }
    } catch (err) {
      onError(`Failed to select private key: ${err}`);
    }
  };

  const handleTestConnection = async () => {
    if (!hostname || !username) {
      onError('Please fill in hostname and username');
      return;
    }

    if (authMethod === 'password' && !password) {
      onError('Please enter a password');
      return;
    }

    if (authMethod === 'key' && !privateKeyPath) {
      onError('Please select a private key file');
      return;
    }

    setTesting(true);
    setTestResult(null);

    try {
      // Build credentials object matching Rust SshCredentials struct
      let auth_method;
      
      if (authMethod === 'password') {
        auth_method = {
          type: 'Password',
          password: password,
        };
      } else if (authMethod === 'key') {
        auth_method = {
          type: 'PrivateKey',
          key_path: privateKeyPath,
          passphrase: null,
        };
      } else if (authMethod === 'agent') {
        auth_method = {
          type: 'Agent',
        };
      }

      const credentials = {
        hostname,
        port,
        username,
        auth_method,
      };

      // Test connection - providerType should be just the enum variant name
      await invoke('connect_cloud_provider', {
        providerType: 'Ssh',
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
        <h3 className="text-lg font-medium">SSH/SFTP Configuration</h3>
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
          placeholder="example.com or 192.168.1.100"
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
          onChange={(e) => setPort(parseInt(e.target.value) || 22)}
          className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
          placeholder="22"
          min="1"
          max="65535"
        />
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
          Directory on the remote server where backups will be stored
        </p>
      </div>

      {/* Authentication Method */}
      <div>
        <label className="block text-sm font-medium text-gray-300 mb-2">
          Authentication Method
        </label>
        <div className="grid grid-cols-3 gap-2">
          <button
            onClick={() => setAuthMethod('password')}
            className={`px-3 py-2 rounded-lg border transition-all ${
              authMethod === 'password'
                ? 'border-blue-500 bg-blue-500/10 text-blue-400'
                : 'border-gray-600 bg-gray-700 text-gray-300 hover:border-gray-500'
            }`}
          >
            <Lock className="w-4 h-4 mx-auto mb-1" />
            <span className="text-xs">Password</span>
          </button>
          <button
            onClick={() => setAuthMethod('key')}
            className={`px-3 py-2 rounded-lg border transition-all ${
              authMethod === 'key'
                ? 'border-blue-500 bg-blue-500/10 text-blue-400'
                : 'border-gray-600 bg-gray-700 text-gray-300 hover:border-gray-500'
            }`}
          >
            <Key className="w-4 h-4 mx-auto mb-1" />
            <span className="text-xs">Private Key</span>
          </button>
          <button
            onClick={() => setAuthMethod('agent')}
            className={`px-3 py-2 rounded-lg border transition-all ${
              authMethod === 'agent'
                ? 'border-blue-500 bg-blue-500/10 text-blue-400'
                : 'border-gray-600 bg-gray-700 text-gray-300 hover:border-gray-500'
            }`}
          >
            <Server className="w-4 h-4 mx-auto mb-1" />
            <span className="text-xs">SSH Agent</span>
          </button>
        </div>
      </div>

      {/* Password Field */}
      {authMethod === 'password' && (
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
      )}

      {/* Private Key Field */}
      {authMethod === 'key' && (
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-2">
            Private Key File <span className="text-red-400">*</span>
          </label>
          <div className="flex space-x-2">
            <input
              type="text"
              value={privateKeyPath}
              readOnly
              className="flex-1 px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:ring-2 focus:ring-blue-500"
              placeholder="Select private key file"
            />
            <button
              onClick={handleSelectPrivateKey}
              className="px-4 py-2 bg-gray-600 hover:bg-gray-500 text-white rounded-lg transition-colors"
            >
              Browse
            </button>
          </div>
          <p className="text-xs text-gray-400 mt-1">
            Select your SSH private key file (e.g., ~/.ssh/id_rsa)
          </p>
        </div>
      )}

      {/* SSH Agent Info */}
      {authMethod === 'agent' && (
        <div className="bg-blue-500/10 border border-blue-500/30 rounded-lg p-3">
          <p className="text-sm text-blue-300">
            Using SSH Agent authentication. Make sure your SSH agent is running and has your key loaded.
          </p>
        </div>
      )}

      {/* Test Connection Button */}
      <button
        onClick={handleTestConnection}
        disabled={testing || !hostname || !username}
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
              SSH/SFTP connection established successfully. Your credentials have been saved securely.
            </p>
          </div>
        </div>
      )}
    </div>
  );
};
