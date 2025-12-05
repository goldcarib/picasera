import React from 'react';
import { CloudBackupSettings } from './backup/CloudBackupSettings';

/**
 * Dedicated backup window component
 * This renders in a separate Tauri window for better UX
 */
export const BackupWindow: React.FC = () => {
  return (
    <div className="min-h-screen bg-gray-900 p-6">
      <CloudBackupSettings />
    </div>
  );
};
