/**
 * Debug utilities for the advanced image loading system
 * Provides logging and diagnostic functions for development
 */

import { invoke } from '@tauri-apps/api/core';
import { CacheStatistics, PreloadStatus, ImageCacheConfig } from '../types';

/**
 * Log the current status of the advanced image loading system
 */
export const logAdvancedImageLoadingStatus = async (): Promise<void> => {
  if (!import.meta.env.DEV) return;

  try {
    console.group('🚀 [AIL-DEBUG] Advanced Image Loading System Status');
    
    // Check availability
    const isAvailable = await invoke<boolean>('is_advanced_image_loading_available');
    console.log('📊 System Available:', isAvailable);
    
    if (!isAvailable) {
      console.log('❌ System not available - check backend initialization');
      console.groupEnd();
      return;
    }
    
    // Get cache statistics
    try {
      const cacheStats = await invoke<CacheStatistics>('get_advanced_cache_statistics');
      console.log('💾 Cache Statistics:', {
        memoryUsage: `${cacheStats.memory_usage_mb.toFixed(1)}MB`,
        diskUsage: `${cacheStats.disk_usage_mb.toFixed(1)}MB`,
        totalItems: cacheStats.total_items,
        hitRate: `${(cacheStats.hit_rate * 100).toFixed(1)}%`,
        preloadQueue: cacheStats.preload_queue_size,
        activePreloads: cacheStats.active_preloads,
      });
    } catch (error) {
      console.warn('⚠️ Failed to get cache statistics:', error);
    }
    
    // Get preload status
    try {
      const preloadStatus = await invoke<PreloadStatus>('get_preload_status');
      console.log('🔄 Preload Status:', {
        activeTasks: preloadStatus.active_tasks,
        queuedTasks: preloadStatus.queued_tasks,
        completedTasks: preloadStatus.completed_tasks,
        failedTasks: preloadStatus.failed_tasks,
      });
    } catch (error) {
      console.warn('⚠️ Failed to get preload status:', error);
    }
    
    // Get configuration
    try {
      const config = await invoke<ImageCacheConfig>('get_default_advanced_image_config');
      console.log('⚙️ Configuration:', {
        memoryLimit: `${config.memory_limit_mb}MB`,
        diskLimit: `${config.disk_limit_mb}MB`,
        preloadRange: config.preload_range,
        maxConcurrentPreloads: config.max_concurrent_preloads,
        useTurboJpeg: (config as any).use_turbojpeg || false,
        decodeThreads: (config as any).decode_thread_count || 4,
      });
    } catch (error) {
      console.warn('⚠️ Failed to get configuration:', error);
    }
    
    console.groupEnd();
  } catch (error) {
    console.error('❌ [AIL-DEBUG] Failed to get system status:', error);
  }
};

/**
 * Test the advanced image loading system with a sample image
 */
export const testAdvancedImageLoading = async (imagePath: string): Promise<void> => {
  if (!import.meta.env.DEV) return;

  try {
    console.group(`🧪 [AIL-DEBUG] Testing Advanced Image Loading: ${imagePath.split(/[\\/]/).pop()}`);
    
    const startTime = performance.now();
    
    // Test availability
    const isAvailable = await invoke<boolean>('is_advanced_image_loading_available');
    if (!isAvailable) {
      console.log('❌ System not available');
      console.groupEnd();
      return;
    }
    
    // Test thumbnail loading
    try {
      const thumbnailStart = performance.now();
      const thumbnailData = await invoke('load_image_size', { 
        path: imagePath, 
        size: 'Thumbnail' 
      });
      const thumbnailTime = performance.now() - thumbnailStart;
      
      console.log('🖼️ Thumbnail Load:', {
        time: `${thumbnailTime.toFixed(2)}ms`,
        format: (thumbnailData as any).format || 'unknown',
        size: `${(thumbnailData as any).width || 0}x${(thumbnailData as any).height || 0}`,
        fileSize: `${((thumbnailData as any).file_size / 1024).toFixed(1)}KB`,
      });
    } catch (error) {
      console.error('❌ Thumbnail load failed:', error);
    }
    
    // Test progressive loading
    try {
      const progressiveStart = performance.now();
      const progressiveData = await invoke('load_image_progressive', { 
        path: imagePath, 
        priority: 2 // High priority
      });
      const progressiveTime = performance.now() - progressiveStart;
      
      console.log('📈 Progressive Load:', {
        time: `${progressiveTime.toFixed(2)}ms`,
        stages: (progressiveData as any[]).length || 0,
        sizes: (progressiveData as any[]).map((d: any) => `${d.width || 0}x${d.height || 0}`) || [],
      });
    } catch (error) {
      console.error('❌ Progressive load failed:', error);
    }
    
    const totalTime = performance.now() - startTime;
    console.log(`⏱️ Total test time: ${totalTime.toFixed(2)}ms`);
    
    console.groupEnd();
  } catch (error) {
    console.error('❌ [AIL-DEBUG] Test failed:', error);
  }
};

/**
 * Monitor advanced image loading performance over time
 */
export const startAdvancedImageLoadingMonitoring = (): (() => void) => {
  if (!import.meta.env.DEV) return () => {};

  console.log('📊 [AIL-DEBUG] Starting performance monitoring...');
  
  const interval = setInterval(async () => {
    try {
      const isAvailable = await invoke<boolean>('is_advanced_image_loading_available');
      if (!isAvailable) return;
      
      const cacheStats = await invoke<CacheStatistics>('get_advanced_cache_statistics');
      const preloadStatus = await invoke<PreloadStatus>('get_preload_status');
      
      // Only log if there's activity or high usage
      const hasActivity = preloadStatus.active_tasks > 0 || preloadStatus.queued_tasks > 0;
      const highUsage = cacheStats.memory_usage_mb > 100 || cacheStats.disk_usage_mb > 100;
      
      if (hasActivity || highUsage) {
        console.log('📊 [AIL-MONITOR]', {
          memory: `${cacheStats.memory_usage_mb.toFixed(1)}MB`,
          disk: `${cacheStats.disk_usage_mb.toFixed(1)}MB`,
          hitRate: `${(cacheStats.hit_rate * 100).toFixed(1)}%`,
          preloads: `${preloadStatus.active_tasks}/${preloadStatus.queued_tasks}`,
        });
      }
    } catch (error) {
      // Silently ignore errors to avoid spam
    }
  }, 10000); // Every 10 seconds
  
  return () => {
    clearInterval(interval);
    console.log('📊 [AIL-DEBUG] Stopped performance monitoring');
  };
};

/**
 * Add global debug functions to window for manual testing
 */
export const addAdvancedImageLoadingDebugToWindow = (): void => {
  if (!import.meta.env.DEV) return;

  (window as any).ailDebug = {
    status: logAdvancedImageLoadingStatus,
    test: testAdvancedImageLoading,
    startMonitoring: startAdvancedImageLoadingMonitoring,
  };
  
  console.log('🔧 [AIL-DEBUG] Debug functions added to window.ailDebug');
  console.log('  - window.ailDebug.status() - Show system status');
  console.log('  - window.ailDebug.test(imagePath) - Test with specific image');
  console.log('  - window.ailDebug.startMonitoring() - Start performance monitoring');
};