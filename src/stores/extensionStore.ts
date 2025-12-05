import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';
import type { Extension, ExtensionInput, ExtensionOutput, ExtensionExecution, SettingsSchema } from '../types/extensions';

interface ExtensionStore {
  // State
  extensions: Extension[];
  loading: boolean;
  error: string | null;
  runningExtensions: Map<string, ExtensionExecution>;
  settingsSchemaCache: Map<string, SettingsSchema | null>;
  
  // Actions
  loadExtensions: () => Promise<void>;
  executeExtension: (extensionId: string, input: ExtensionInput) => Promise<ExtensionOutput>;
  invokeExtension: (extensionId: string, action: string, photos: string[]) => Promise<void>;
  loadSettingsSchema: (extensionId: string) => Promise<SettingsSchema | null>;
  setExtensionEnabled: (extensionId: string, enabled: boolean) => Promise<void>;
  reloadExtensions: () => Promise<void>;
  refreshExtensions: () => Promise<void>;
  getExtensionsByHookType: (hookType: string) => Extension[];
  getExtensionsByContext: (context: 'gallery' | 'viewer') => Extension[];
  getEnabledExtensions: () => Extension[];
  
  // Internal
  setExtensions: (extensions: Extension[]) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;
  addRunningExtension: (extensionId: string, execution: ExtensionExecution) => void;
  removeRunningExtension: (extensionId: string) => void;
  updateExtensionProgress: (extensionId: string, progress: number, status: string) => void;
}

export const useExtensionStore = create<ExtensionStore>((set, get) => ({
  // Initial state
  extensions: [],
  loading: false,
  error: null,
  runningExtensions: new Map(),
  settingsSchemaCache: new Map(),
  
  // Load all extensions
  loadExtensions: async () => {
    console.log('🔍 Starting loadExtensions...');
    set({ loading: true, error: null });
    
    try {
      // Initialize extension manager if not already done
      console.log('🔍 Initializing extension manager...');
      try {
        await invoke('init_extension_manager');
        console.log('✅ Extension manager initialized');
      } catch (e) {
        // Manager might already be initialized, ignore error
        console.log('ℹ️ Extension manager already initialized:', e);
      }
      
      console.log('🔍 Fetching extensions...');
      const extensions = await invoke<Extension[]>('get_extensions');
      console.log('✅ Loaded extensions:', extensions);
      console.log('📊 Extension count:', extensions.length);
      
      // Log each extension's details
      extensions.forEach((ext, i) => {
        console.log(`📦 Extension ${i + 1}:`, {
          id: ext.id,
          name: ext.name,
          enabled: ext.is_enabled,
          hooks: ext.ui_hooks.map(h => ({
            type: h.hook_type,
            label: h.label,
            selection: h.selection
          }))
        });
      });
      
      set({ extensions, loading: false });
    } catch (error) {
      console.error('❌ Failed to load extensions:', error);
      set({ 
        error: error instanceof Error ? error.message : 'Failed to load extensions',
        loading: false 
      });
    }
  },
  
  // Execute an extension
  executeExtension: async (extensionId: string, input: ExtensionInput) => {
    const execution: ExtensionExecution = {
      extensionId,
      progress: 0,
      status: 'Starting...',
      startTime: Date.now(),
    };
    
    get().addRunningExtension(extensionId, execution);
    
    try {
      const output = await invoke<ExtensionOutput>('execute_extension', {
        extensionId,
        input,
      });
      
      get().removeRunningExtension(extensionId);
      return output;
    } catch (error) {
      get().removeRunningExtension(extensionId);
      throw error;
    }
  },
  
  // Enable or disable an extension
  setExtensionEnabled: async (extensionId: string, enabled: boolean) => {
    try {
      await invoke('set_extension_enabled', { extensionId, enabled });
      
      // Update local state
      set(state => ({
        extensions: state.extensions.map(ext =>
          ext.id === extensionId ? { ...ext, is_enabled: enabled } : ext
        ),
      }));
    } catch (error) {
      console.error('Failed to set extension enabled:', error);
      throw error;
    }
  },
  
  // Reload extensions from disk
  reloadExtensions: async () => {
    set({ loading: true, error: null });
    
    try {
      await invoke('reload_extensions');
      await get().loadExtensions();
    } catch (error) {
      console.error('Failed to reload extensions:', error);
      set({ 
        error: error instanceof Error ? error.message : 'Failed to reload extensions',
        loading: false 
      });
    }
  },
  
  // Invoke extension with simplified API (for toolbar)
  invokeExtension: async (extensionId: string, action: string, photos: string[]) => {
    const input: ExtensionInput = {
      photos: photos.map(path => ({ 
        path,
        metadata: {
          width: 0,
          height: 0,
          date_created: 0,
        }
      })),
      action,
      settings: {}, // Required field - empty object for default settings
    };
    
    try {
      await get().executeExtension(extensionId, input);
      console.log(`✅ Extension ${extensionId} completed successfully`);
    } catch (error) {
      console.error(`❌ Extension ${extensionId} failed:`, error);
      throw error;
    }
  },
  
  // Load settings schema for an extension
  loadSettingsSchema: async (extensionId: string) => {
    // Check cache first
    const cached = get().settingsSchemaCache.get(extensionId);
    if (cached !== undefined) {
      return cached;
    }
    
    try {
      const schemaJson = await invoke<string | null>('get_extension_settings_schema', {
        extensionId,
      });
      
      if (schemaJson) {
        const schema: SettingsSchema = JSON.parse(schemaJson);
        
        // Cache the schema
        set(state => {
          const newCache = new Map(state.settingsSchemaCache);
          newCache.set(extensionId, schema);
          return { settingsSchemaCache: newCache };
        });
        
        return schema;
      } else {
        // Cache null to avoid repeated lookups
        set(state => {
          const newCache = new Map(state.settingsSchemaCache);
          newCache.set(extensionId, null);
          return { settingsSchemaCache: newCache };
        });
        
        return null;
      }
    } catch (error) {
      console.error(`Failed to load settings schema for ${extensionId}:`, error);
      return null;
    }
  },
  
  // Refresh extensions (alias for reloadExtensions)
  refreshExtensions: async () => {
    await get().reloadExtensions();
  },
  
  // Get extensions by UI hook type
  getExtensionsByHookType: (hookType: string) => {
    const { extensions } = get();
    console.log(`🔍 Filtering extensions by hook type: "${hookType}"`);
    console.log(`📊 Total extensions: ${extensions.length}`);
    
    const filtered = extensions.filter(ext => {
      const hasHook = ext.ui_hooks.some(hook => hook.hook_type === hookType);
      console.log(`  - ${ext.name}: enabled=${ext.is_enabled}, hasHook=${hasHook}, hooks=${ext.ui_hooks.map(h => h.hook_type).join(', ')}`);
      return ext.is_enabled && hasHook;
    });
    
    console.log(`✅ Filtered extensions: ${filtered.length}`);
    return filtered;
  },
  
  // Get extensions by context (gallery or viewer)
  getExtensionsByContext: (context: 'gallery' | 'viewer') => {
    const { extensions } = get();
    return extensions.filter(ext => {
      if (!ext.is_enabled) return false;
      
      const hooks = ext.ui_hooks || [];
      if (context === 'gallery') {
        return hooks.some(h => 
          h.hook_type === 'gallery_view' || 
          h.hook_type === 'gallery_toolbar'
        );
      }
      return hooks.some(h => h.hook_type === 'viewer_toolbar');
    });
  },
  
  // Get only enabled extensions
  getEnabledExtensions: () => {
    return get().extensions.filter(ext => ext.is_enabled);
  },
  
  // Internal setters
  setExtensions: (extensions) => set({ extensions }),
  setLoading: (loading) => set({ loading }),
  setError: (error) => set({ error }),
  
  addRunningExtension: (extensionId, execution) => {
    set(state => {
      const newMap = new Map(state.runningExtensions);
      newMap.set(extensionId, execution);
      return { runningExtensions: newMap };
    });
  },
  
  removeRunningExtension: (extensionId) => {
    set(state => {
      const newMap = new Map(state.runningExtensions);
      newMap.delete(extensionId);
      return { runningExtensions: newMap };
    });
  },
  
  updateExtensionProgress: (extensionId, progress, status) => {
    set(state => {
      const newMap = new Map(state.runningExtensions);
      const execution = newMap.get(extensionId);
      if (execution) {
        newMap.set(extensionId, { ...execution, progress, status });
      }
      return { runningExtensions: newMap };
    });
  },
}));
