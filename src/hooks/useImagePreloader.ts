import { useState, useEffect, useCallback } from 'react';
import { useTauri } from './useTauri';
import { PreloadStatus } from '../types';

/**
 * Hook for managing intelligent image preloading
 * Handles adjacent image preloading for smooth navigation
 */
export const useImagePreloader = () => {
  const [preloadStatus, setPreloadStatus] = useState<PreloadStatus>({
    active_tasks: 0,
    queued_tasks: 0,
    completed_tasks: 0,
    failed_tasks: 0,
  });
  const [isPreloading, setIsPreloading] = useState(false);
  
  const { 
    cancelPreloads, 
    getPreloadStatus
  } = useTauri();

  /**
   * Update preload status from backend
   */
  const updatePreloadStatus = useCallback(async () => {
    try {
      const status = await getPreloadStatus();
      setPreloadStatus(status);
      setIsPreloading(status.active_tasks > 0 || status.queued_tasks > 0);
    } catch (error) {
      console.warn('Failed to get preload status:', error);
    }
  }, [getPreloadStatus]);

  /**
   * Preload images around the current index
   * @param _paths Array of all image paths (unused - advanced loading disabled)
   * @param _currentIndex Current image index (unused - advanced loading disabled)
   * @param _range Number of adjacent images to preload (unused - advanced loading disabled)
   */
  const preloadAround = useCallback(async (
    _paths: string[], 
    _currentIndex: number, 
    _range: number = 2
  ) => {
    // DISABLED: Advanced image loading system permanently disabled due to memory issues
    // The system was consuming 1.6GB+ memory and causing app freezes
    console.log('ℹ️ [PERF] Advanced preloading disabled for stability');
    return;
  }, []);

  /**
   * Cancel all active preload operations
   */
  const cancelAllPreloads = useCallback(async () => {
    try {
      await cancelPreloads();
      await updatePreloadStatus();
    } catch (error) {
      console.error('Failed to cancel preloads:', error);
    }
  }, [cancelPreloads, updatePreloadStatus]);

  /**
   * Start preloading with automatic status updates
   */
  const startPreloading = useCallback(async (
    paths: string[], 
    currentIndex: number, 
    range: number = 2
  ) => {
    await preloadAround(paths, currentIndex, range);
    
    // Set up periodic status updates while preloading
    const interval = setInterval(async () => {
      await updatePreloadStatus();
      
      // Stop updating when no active tasks
      if (preloadStatus.active_tasks === 0 && preloadStatus.queued_tasks === 0) {
        clearInterval(interval);
      }
    }, 1000);

    // Clean up interval after 30 seconds max
    setTimeout(() => clearInterval(interval), 30000);
  }, [preloadAround, updatePreloadStatus, preloadStatus]);

  // Update status on mount
  useEffect(() => {
    updatePreloadStatus();
  }, [updatePreloadStatus]);

  return {
    // Status
    preloadStatus,
    isPreloading,
    
    // Actions
    preloadAround,
    startPreloading,
    cancelAllPreloads,
    updatePreloadStatus,
  };
};