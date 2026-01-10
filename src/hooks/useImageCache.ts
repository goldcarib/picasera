import { useState, useEffect, useCallback } from 'react';
import { useTauri } from './useTauri';
import { CacheStatistics, ImageCacheConfig } from '../types';

/**
 * Hook for managing the advanced image cache
 * Provides cache statistics, configuration, and management operations
 */
export const useImageCache = () => {
  const [cacheStats, setCacheStats] = useState<CacheStatistics>({
    memory_usage_mb: 0,
    disk_usage_mb: 0,
    total_items: 0,
    hit_rate: 0,
    preload_queue_size: 0,
    active_preloads: 0,
  });
  const [config, setConfig] = useState<ImageCacheConfig | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [isAvailable, setIsAvailable] = useState(false);

  const {
    getAdvancedCacheStatistics,
    clearAdvancedCache,
    updateAdvancedCacheConfig,
    getDefaultAdvancedImageConfig,
    initAdvancedImageLoading,
  } = useTauri();

  /**
   * Update cache statistics from backend
   */
  const updateCacheStats = useCallback(async () => {
    try {
      const stats = await getAdvancedCacheStatistics();
      setCacheStats(stats);
    } catch (error) {
      console.warn('Failed to get cache statistics:', error);
    }
  }, [getAdvancedCacheStatistics]);

  // DISABLED: Load current configuration (advanced loading disabled)
  // const loadConfig = useCallback(async () => { ... }, []);

  /**
   * Update cache configuration
   * @param newConfig New configuration to apply
   */
  const updateConfig = useCallback(async (newConfig: ImageCacheConfig) => {
    try {
      setIsLoading(true);
      await updateAdvancedCacheConfig(newConfig);
      setConfig(newConfig);
      await updateCacheStats();
    } catch (error) {
      console.error('Failed to update cache config:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  }, [updateAdvancedCacheConfig, updateCacheStats]);

  /**
   * Clear all cache data
   */
  const clearCache = useCallback(async () => {
    try {
      setIsLoading(true);
      await clearAdvancedCache();
      await updateCacheStats();
    } catch (error) {
      console.error('Failed to clear cache:', error);
      throw error;
    } finally {
      setIsLoading(false);
    }
  }, [clearAdvancedCache, updateCacheStats]);

  /**
   * Initialize the advanced image loading system
   * @param initialConfig Optional initial configuration
   */
  const initializeSystem = useCallback(async (initialConfig?: ImageCacheConfig) => {
    try {
      setIsLoading(true);
      
      // Initialize the system first
      await initAdvancedImageLoading();
      
      // Then configure it if a config is provided
      if (initialConfig) {
        await updateAdvancedCacheConfig(initialConfig);
        setConfig(initialConfig);
      } else {
        const defaultConfig = await getDefaultAdvancedImageConfig();
        setConfig(defaultConfig);
      }
      
      setIsAvailable(true);
      await updateCacheStats();
    } catch (error) {
      console.error('Failed to initialize advanced image loading:', error);
      setIsAvailable(false);
      throw error;
    } finally {
      setIsLoading(false);
    }
  }, [initAdvancedImageLoading, getDefaultAdvancedImageConfig, updateCacheStats]);

  /**
   * Check system availability and load initial data
   */
  const checkAvailability = useCallback(async () => {
    // DISABLED: Advanced image loading system permanently disabled due to memory issues
    // Always set as unavailable to prevent usage
    setIsAvailable(false);
  }, []);

  /**
   * Get cache usage percentage
   */
  const getCacheUsagePercentage = useCallback(() => {
    if (!config) return { memory: 0, disk: 0 };
    
    return {
      memory: Math.min((cacheStats.memory_usage_mb / config.memory_limit_mb) * 100, 100),
      disk: Math.min((cacheStats.disk_usage_mb / config.disk_limit_mb) * 100, 100),
    };
  }, [cacheStats, config]);

  /**
   * Format cache size for display
   */
  const formatCacheSize = useCallback((sizeInMb: number) => {
    if (sizeInMb < 1) {
      return `${Math.round(sizeInMb * 1024)}KB`;
    } else if (sizeInMb < 1024) {
      return `${Math.round(sizeInMb)}MB`;
    } else {
      return `${(sizeInMb / 1024).toFixed(1)}GB`;
    }
  }, []);

  // Check availability on mount
  useEffect(() => {
    checkAvailability();
  }, [checkAvailability]);

  // DISABLED: Periodic stats updates disabled to prevent memory issues
  // The advanced image loading system is permanently disabled
  useEffect(() => {
    // No-op - advanced image loading disabled
  }, [isAvailable, updateCacheStats]);

  return {
    // State
    cacheStats,
    config,
    isLoading,
    isAvailable,
    
    // Actions
    updateCacheStats,
    updateConfig,
    clearCache,
    initializeSystem,
    checkAvailability,
    
    // Utilities
    getCacheUsagePercentage,
    formatCacheSize,
  };
};