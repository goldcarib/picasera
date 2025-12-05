import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useExtensionStore } from '../../stores/extensionStore';
import { Package, Power, Settings as SettingsIcon, ChevronRight } from 'lucide-react';
import type { Extension } from '../../types/extensions';

export const ExtensionSettings: React.FC = () => {
  const { extensions, loading, loadExtensions, setExtensionEnabled } = useExtensionStore();
  const [selectedExtension, setSelectedExtension] = useState<Extension | null>(null);
  const [extensionSettings, setExtensionSettings] = useState<any>(null);
  const [savingSettings, setSavingSettings] = useState(false);
  
  useEffect(() => {
    loadExtensions();
  }, [loadExtensions]);
  
  useEffect(() => {
    if (selectedExtension) {
      loadExtensionSettings(selectedExtension.id);
    }
  }, [selectedExtension]);
  
  const loadExtensionSettings = async (extensionId: string) => {
    try {
      const settings = await invoke('load_extension_settings', { extensionId });
      setExtensionSettings(settings || {});
    } catch (error) {
      console.error('Failed to load extension settings:', error);
      setExtensionSettings({});
    }
  };
  
  const handleToggleEnabled = async (extension: Extension) => {
    try {
      await setExtensionEnabled(extension.id, !extension.is_enabled);
    } catch (error) {
      console.error('Failed to toggle extension:', error);
      alert(`Failed to ${extension.is_enabled ? 'disable' : 'enable'} extension`);
    }
  };
  
  const handleSaveSettings = async () => {
    if (!selectedExtension) return;
    
    setSavingSettings(true);
    try {
      await invoke('save_extension_settings', {
        extensionId: selectedExtension.id,
        settings: extensionSettings,
      });
      alert('Settings saved successfully');
    } catch (error) {
      console.error('Failed to save settings:', error);
      alert('Failed to save settings');
    } finally {
      setSavingSettings(false);
    }
  };
  
  if (loading) {
    return (
      <div className="flex h-full -m-6">
        <div className="w-1/3 border-r border-white/20 overflow-y-auto bg-black/20 p-4">
          <div className="animate-pulse space-y-4">
            <div className="h-8 bg-white/10 rounded w-3/4"></div>
            <div className="h-4 bg-white/10 rounded w-1/2"></div>
            <div className="space-y-3 mt-6">
              {[1, 2, 3].map(i => (
                <div key={i} className="h-24 bg-white/10 rounded"></div>
              ))}
            </div>
          </div>
        </div>
        <div className="flex-1 bg-black/10 flex items-center justify-center">
          <div className="text-white/70 text-lg">Loading extensions...</div>
        </div>
      </div>
    );
  }
  
  return (
    <div className="flex h-full -m-6">
      {/* Extension List */}
      <div className="w-1/3 border-r border-white/20 overflow-y-auto bg-black/20">
        <div className="p-4 border-b border-white/20">
          <div className="flex items-center justify-between mb-2">
            <h2 className="text-lg font-semibold text-white flex items-center gap-2">
              <Package className="w-5 h-5" />
              Extensions
            </h2>
            <button
              onClick={async () => {
                await useExtensionStore.getState().reloadExtensions();
              }}
              className="px-3 py-1.5 text-xs font-medium bg-white/10 hover:bg-white/20 rounded transition-colors text-white"
            >
              Scan for New
            </button>
          </div>
          <p className="text-sm text-white/70">
            {extensions.length} installed
          </p>
        </div>
        
        <div className="divide-y divide-white/10">
          {extensions.map(extension => (
            <button
              key={extension.id}
              onClick={() => setSelectedExtension(extension)}
              className={`w-full p-4 text-left transition-colors ${
                selectedExtension?.id === extension.id 
                  ? 'bg-white/20' 
                  : 'hover:bg-white/15'
              }`}
            >
              <div className="flex items-start justify-between">
                <div className="flex-1">
                  <div className="flex items-center gap-2">
                    <h3 className="font-semibold text-white">{extension.name}</h3>
                    {extension.is_builtin && (
                      <span className="text-xs px-2 py-0.5 rounded bg-blue-500/30 text-blue-200 font-medium">
                        Built-in
                      </span>
                    )}
                  </div>
                  <p className="text-sm text-white/80 mt-1 line-clamp-2">
                    {extension.description}
                  </p>
                  <p className="text-xs text-white/50 mt-1">
                    v{extension.version} by {extension.author}
                  </p>
                </div>
                <ChevronRight className="w-5 h-5 text-white/50 flex-shrink-0" />
              </div>
              
              <div className="flex items-center gap-2 mt-3">
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    handleToggleEnabled(extension);
                  }}
                  className={`flex items-center gap-2 px-3 py-1.5 rounded text-xs font-medium transition-colors ${
                    extension.is_enabled
                      ? 'bg-green-500/30 text-green-200 hover:bg-green-500/40'
                      : 'bg-white/15 text-white/70 hover:bg-white/25'
                  }`}
                >
                  <Power className="w-3 h-3" />
                  {extension.is_enabled ? 'Enabled' : 'Disabled'}
                </button>
              </div>
            </button>
          ))}
        </div>
      </div>
      
      {/* Extension Details */}
      <div className="flex-1 overflow-y-auto bg-black/10">
        {selectedExtension ? (
          <div className="p-6">
            <div className="mb-6">
              <h2 className="text-2xl font-bold text-white mb-2">
                {selectedExtension.name}
              </h2>
              <p className="text-white/80 text-base">{selectedExtension.description}</p>
              
              <div className="grid grid-cols-2 gap-4 mt-4 text-sm">
                <div>
                  <span className="text-white/70 font-medium">Version:</span>
                  <span className="ml-2 text-white">{selectedExtension.version}</span>
                </div>
                <div>
                  <span className="text-white/70 font-medium">Author:</span>
                  <span className="ml-2 text-white">{selectedExtension.author}</span>
                </div>
                <div>
                  <span className="text-white/70 font-medium">Status:</span>
                  <span className={`ml-2 font-medium ${selectedExtension.is_enabled ? 'text-green-300' : 'text-white/70'}`}>
                    {selectedExtension.is_enabled ? 'Enabled' : 'Disabled'}
                  </span>
                </div>
                <div>
                  <span className="text-white/70 font-medium">Type:</span>
                  <span className="ml-2 text-white">
                    {selectedExtension.is_builtin ? 'Built-in' : 'Third-party'}
                  </span>
                </div>
              </div>
            </div>
            
            {/* Permissions */}
            <div className="mb-6">
              <h3 className="text-lg font-bold text-white mb-3">Permissions</h3>
              <div className="space-y-2">
                {selectedExtension.permissions.map((permission, index) => {
                  let permissionDisplay = '';
                  if (typeof permission === 'string') {
                    // Handle PascalCase enum variants like "ReadPhotos"
                    permissionDisplay = permission.replace(/([A-Z])/g, ' $1').trim();
                  } else if (typeof permission === 'object' && permission.FileSystemAccess) {
                    permissionDisplay = `File System Access: ${permission.FileSystemAccess}`;
                  }
                  
                  return (
                    <div
                      key={index}
                      className="px-4 py-2.5 rounded bg-white/10 text-sm text-white font-medium"
                    >
                      {permissionDisplay}
                    </div>
                  );
                })}
              </div>
            </div>
            
            {/* UI Hooks */}
            <div className="mb-6">
              <h3 className="text-lg font-bold text-white mb-3">UI Integration</h3>
              <div className="space-y-2">
                {selectedExtension.ui_hooks.map((hook, index) => {
                  // hook_type is the correct property name
                  const hookTypeDisplay = hook.hook_type 
                    ? hook.hook_type.replace(/_/g, ' ').replace(/\b\w/g, (l: string) => l.toUpperCase())
                    : 'Unknown';
                  
                  return (
                    <div
                      key={index}
                      className="px-4 py-2.5 rounded bg-white/10 text-sm text-white"
                    >
                      <span className="font-semibold">{hookTypeDisplay}:</span>
                      <span className="ml-2">{hook.label || 'No label'}</span>
                      {hook.location && (
                        <span className="ml-2 text-white/70">({hook.location})</span>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>
            
            {/* Settings */}
            {selectedExtension.settings_schema && (
              <div>
                <h3 className="text-lg font-bold text-white mb-3 flex items-center gap-2">
                  <SettingsIcon className="w-5 h-5" />
                  Settings
                </h3>
                <div className="space-y-4">
                  <textarea
                    value={JSON.stringify(extensionSettings, null, 2)}
                    onChange={(e) => {
                      try {
                        setExtensionSettings(JSON.parse(e.target.value));
                      } catch {
                        // Invalid JSON, ignore
                      }
                    }}
                    className="w-full h-64 px-4 py-3 rounded bg-white/10 text-white font-mono text-sm border border-white/20 focus:border-white/40 focus:outline-none"
                    placeholder="Extension settings (JSON)"
                  />
                  <button
                    onClick={handleSaveSettings}
                    disabled={savingSettings}
                    className="px-4 py-2 rounded bg-white/15 hover:bg-white/25 text-white font-medium transition-colors disabled:opacity-50"
                  >
                    {savingSettings ? 'Saving...' : 'Save Settings'}
                  </button>
                </div>
              </div>
            )}
          </div>
        ) : (
          <div className="flex items-center justify-center h-full text-white/70 text-lg">
            Select an extension to view details
          </div>
        )}
      </div>
    </div>
  );
};
