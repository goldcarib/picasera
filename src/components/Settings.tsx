import React, { useState } from 'react';
import { X, HardDrive, Settings as SettingsIcon, Image, Database, Package } from 'lucide-react';
import { Toast, ToastType } from './Toast';
import { GeneralTab } from './settings/GeneralTab';
import { DisplayTab } from './settings/DisplayTab';
import { PerformanceTab } from './settings/PerformanceTab';
import { IndexingTab } from './settings/IndexingTab';
// import { AIFeaturesTab } from './settings/AIFeaturesTab'; // Disabled - features not ready
import { AboutTab } from './settings/AboutTab';
import { ExtensionSettings } from './extensions/ExtensionSettings';
// import { CloudBackupSettings } from './backup/CloudBackupSettings'; // Temporarily disabled

interface SettingsProps {
  onClose: () => void;
}

type TabId = 'general' | 'display' | 'performance' | 'indexing' | 'ai' | /* 'backup' | */ 'extensions' | 'about';

interface Tab {
  id: TabId;
  label: string;
  icon: React.ReactNode;
}

const tabs: Tab[] = [
  { id: 'general', label: 'General', icon: <SettingsIcon className="w-4 h-4" /> },
  { id: 'display', label: 'Display', icon: <Image className="w-4 h-4" /> },
  { id: 'performance', label: 'Performance', icon: <HardDrive className="w-4 h-4" /> },
  { id: 'indexing', label: 'Indexing', icon: <Database className="w-4 h-4" /> },
  // { id: 'backup', label: 'Cloud Backup', icon: <Cloud className="w-4 h-4" /> }, // Temporarily disabled
  // { id: 'ai', label: 'AI Features', icon: <Palette className="w-4 h-4" /> }, // Disabled - features not ready
  { id: 'extensions', label: 'Extensions', icon: <Package className="w-4 h-4" /> },
  { id: 'about', label: 'About', icon: null },
];

export const Settings: React.FC<SettingsProps> = ({ onClose }) => {
  const [activeTab, setActiveTab] = useState<TabId>('general');
  const [toast, setToast] = useState<{ message: string; type: ToastType } | null>(null);
  
  return (
    <div className="fixed inset-0 bg-black/50 backdrop-blur-sm flex items-center justify-center z-50">
      <div className="bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl w-full max-w-6xl max-h-[85vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-gray-800">
          <h2 className="text-2xl font-semibold text-white">Settings</h2>
          <button
            onClick={onClose}
            className="p-2 hover:bg-gray-800 rounded-lg transition-colors text-gray-400 hover:text-white"
            aria-label="Close settings"
          >
            <X className="w-6 h-6" />
          </button>
        </div>

        {/* Tab Navigation */}
        <div className="flex border-b border-gray-800 px-6">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`flex items-center gap-2 px-4 py-3 border-b-2 transition-colors ${
                activeTab === tab.id
                  ? 'border-white text-white'
                  : 'border-transparent text-gray-400 hover:text-gray-300'
              }`}
            >
              {tab.icon}
              <span className="font-medium">{tab.label}</span>
            </button>
          ))}
        </div>

        {/* Tab Content - Only render active tab to avoid loading all data at once */}
        <div className="flex-1 overflow-auto p-6">
          {activeTab === 'general' ? (
            <GeneralTab onToast={(msg, type) => setToast({ message: msg, type })} />
          ) : activeTab === 'display' ? (
            <DisplayTab onToast={(msg, type) => setToast({ message: msg, type })} />
          ) : activeTab === 'performance' ? (
            <PerformanceTab onToast={(msg, type) => setToast({ message: msg, type })} />
          ) : activeTab === 'indexing' ? (
            <IndexingTab onToast={(msg, type) => setToast({ message: msg, type })} />
          ) : /* activeTab === 'backup' ? (
            <CloudBackupSettings />
          ) : */ /* activeTab === 'ai' ? (
            <AIFeaturesTab onToast={(msg, type) => setToast({ message: msg, type })} />
          ) : */ activeTab === 'extensions' ? (
            <ExtensionSettings />
          ) : activeTab === 'about' ? (
            <AboutTab />
          ) : null}
        </div>

        {/* Footer */}
        <div className="p-6 border-t border-gray-800 flex gap-3">
          <button
            onClick={onClose}
            className="flex-1 bg-white/90 hover:bg-white text-black px-4 py-2 rounded-lg transition-colors font-medium"
          >
            Close
          </button>
        </div>
      </div>

      {/* Toast notification */}
      {toast && (
        <Toast
          message={toast.message}
          type={toast.type}
          onClose={() => setToast(null)}
        />
      )}
    </div>
  );
};
