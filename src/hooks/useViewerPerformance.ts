/**
 * Viewer Performance Optimization Hook
 * 
 * Optimizes FullscreenViewer opening and navigation performance
 * for large photo libraries (15,000+ photos) with sub-2-second targets.
 */

import { useRef, useCallback, useEffect, useState } from 'react';
import { Photo } from '../types';

interface ViewerPerformanceMetrics {
  openingTime: number;
  navigationTime: number;
  imageLoadTime: number;
  totalPhotos: number;
  isOptimal: boolean;
  lastOpenTime: number;
  averageOpenTime: number;
  openCount: number;
}

interface ViewerPerformanceConfig {
  targetOpeningTime: number; // 2000ms target
  targetNavigationTime: number; // 1000ms target
  enablePreloading: boolean;
  preloadDistance: number; // Number of photos to preload ahead/behind
  enableThumbnailFirst: boolean;
  enableProgressiveLoading: boolean;
  monitoringEnabled: boolean;
}

const DEFAULT_CONFIG: ViewerPerformanceConfig = {
  targetOpeningTime: 2000, // 2 seconds
  targetNavigationTime: 1000, // 1 second
  enablePreloading: true,
  preloadDistance: 2, // Preload 2 photos ahead and behind
  enableThumbnailFirst: true,
  enableProgressiveLoading: true,
  monitoringEnabled: import.meta.env.DEV,
};

/**
 * Hook for optimizing viewer performance
 */
export const useViewerPerformance = (
  photos: Photo[],
  currentIndex: number,
  config: Partial<ViewerPerformanceConfig> = {}
) => {
  const finalConfig = { ...DEFAULT_CONFIG, ...config };
  
  const [metrics, setMetrics] = useState<ViewerPerformanceMetrics>({
    openingTime: 0,
    navigationTime: 0,
    imageLoadTime: 0,
    totalPhotos: photos.length,
    isOptimal: true,
    lastOpenTime: 0,
    averageOpenTime: 0,
    openCount: 0,
  });

  // Performance tracking refs
  const openStartTimeRef = useRef<number>(0);
  const navigationStartTimeRef = useRef<number>(0);
  // const imageLoadStartTimeRef = useRef<number>(0); // Reserved for future image load time tracking
  const openTimesRef = useRef<number[]>([]);
  const preloadCacheRef = useRef<Map<string, string>>(new Map());
  const isInitialOpenRef = useRef(true);

  /**
   * Start tracking viewer opening performance
   */
  const startOpeningTracking = useCallback(() => {
    openStartTimeRef.current = performance.now();
    
    // Use global click time if available for more accurate measurement
    const clickTime = (window as any).__photoClickTime;
    if (clickTime && clickTime > openStartTimeRef.current - 5000) {
      openStartTimeRef.current = clickTime;
    }
    
    if (finalConfig.monitoringEnabled) {
      console.log('🎬 [VIEWER-PERF] Starting opening tracking');
    }
  }, [finalConfig.monitoringEnabled]);

  /**
   * Complete opening tracking and record metrics
   */
  const completeOpeningTracking = useCallback(() => {
    if (openStartTimeRef.current === 0) return;
    
    const openingTime = performance.now() - openStartTimeRef.current;
    openTimesRef.current.push(openingTime);
    
    // Keep only last 10 opening times for average calculation
    if (openTimesRef.current.length > 10) {
      openTimesRef.current.shift();
    }
    
    const averageOpenTime = openTimesRef.current.reduce((sum, time) => sum + time, 0) / openTimesRef.current.length;
    const isOptimal = openingTime <= finalConfig.targetOpeningTime;
    
    setMetrics(prev => ({
      ...prev,
      openingTime,
      lastOpenTime: openingTime,
      averageOpenTime,
      openCount: prev.openCount + 1,
      isOptimal: isOptimal && prev.isOptimal,
    }));
    
    if (finalConfig.monitoringEnabled) {
      const status = isOptimal ? '✅' : '⚠️';
      console.log(`${status} [VIEWER-PERF] Opening completed:`, {
        time: `${openingTime.toFixed(2)}ms`,
        target: `${finalConfig.targetOpeningTime}ms`,
        average: `${averageOpenTime.toFixed(2)}ms`,
        optimal: isOptimal,
      });
      
      if (!isOptimal) {
        console.warn('🐌 [VIEWER-PERF] Slow viewer opening detected:', {
          time: openingTime,
          target: finalConfig.targetOpeningTime,
          suggestions: [
            'Check thumbnail cache performance',
            'Verify image loading optimization',
            'Consider reducing preload distance',
          ],
        });
      }
    }
    
    openStartTimeRef.current = 0;
  }, [finalConfig.targetOpeningTime, finalConfig.monitoringEnabled]);

  /**
   * Start tracking navigation performance
   */
  const startNavigationTracking = useCallback(() => {
    navigationStartTimeRef.current = performance.now();
    
    if (finalConfig.monitoringEnabled) {
      console.log('🔄 [VIEWER-PERF] Starting navigation tracking');
    }
  }, [finalConfig.monitoringEnabled]);

  /**
   * Complete navigation tracking
   */
  const completeNavigationTracking = useCallback(() => {
    if (navigationStartTimeRef.current === 0) return;
    
    const navigationTime = performance.now() - navigationStartTimeRef.current;
    const isOptimal = navigationTime <= finalConfig.targetNavigationTime;
    
    setMetrics(prev => ({
      ...prev,
      navigationTime,
      isOptimal: isOptimal && prev.isOptimal,
    }));
    
    if (finalConfig.monitoringEnabled) {
      const status = isOptimal ? '✅' : '⚠️';
      console.log(`${status} [VIEWER-PERF] Navigation completed:`, {
        time: `${navigationTime.toFixed(2)}ms`,
        target: `${finalConfig.targetNavigationTime}ms`,
        optimal: isOptimal,
      });
    }
    
    navigationStartTimeRef.current = 0;
  }, [finalConfig.targetNavigationTime, finalConfig.monitoringEnabled]);

  /**
   * Get preload candidates based on current position
   */
  const getPreloadCandidates = useCallback(() => {
    const candidates: Photo[] = [];
    const { preloadDistance } = finalConfig;
    
    // Preload photos ahead
    for (let i = 1; i <= preloadDistance; i++) {
      const nextIndex = currentIndex + i;
      if (nextIndex < photos.length) {
        candidates.push(photos[nextIndex]);
      }
    }
    
    // Preload photos behind
    for (let i = 1; i <= preloadDistance; i++) {
      const prevIndex = currentIndex - i;
      if (prevIndex >= 0) {
        candidates.push(photos[prevIndex]);
      }
    }
    
    return candidates;
  }, [photos, currentIndex, finalConfig.preloadDistance]);

  /**
   * Preload images for smooth navigation
   */
  const preloadImages = useCallback(async () => {
    if (!finalConfig.enablePreloading) return;
    
    const candidates = getPreloadCandidates();
    const { loadImageWithFsPlugin } = await import('../utils/imageLoader');
    
    // Preload in background without blocking
    candidates.forEach(async (photo) => {
      if (preloadCacheRef.current.has(photo.path)) return;
      
      try {
        // Use fast loading method for preloading
        const url = await loadImageWithFsPlugin(photo.path);
        preloadCacheRef.current.set(photo.path, url);
        
        if (finalConfig.monitoringEnabled) {
          console.log('🔄 [VIEWER-PERF] Preloaded:', photo.path.split(/[\\/]/).pop());
        }
      } catch (error) {
        if (finalConfig.monitoringEnabled) {
          console.warn('⚠️ [VIEWER-PERF] Preload failed:', photo.path.split(/[\\/]/).pop());
        }
      }
    });
  }, [getPreloadCandidates, finalConfig.enablePreloading, finalConfig.monitoringEnabled]);

  /**
   * Get preloaded image URL if available
   */
  const getPreloadedImage = useCallback((photoPath: string): string | null => {
    return preloadCacheRef.current.get(photoPath) || null;
  }, []);

  /**
   * Clear preload cache to free memory
   */
  const clearPreloadCache = useCallback(() => {
    // Revoke blob URLs to free memory
    preloadCacheRef.current.forEach((url) => {
      if (url.startsWith('blob:')) {
        URL.revokeObjectURL(url);
      }
    });
    
    preloadCacheRef.current.clear();
    
    if (finalConfig.monitoringEnabled) {
      console.log('🧹 [VIEWER-PERF] Preload cache cleared');
    }
  }, [finalConfig.monitoringEnabled]);

  /**
   * Optimize viewer configuration based on performance
   */
  const getOptimizedConfig = useCallback(() => {
    const { averageOpenTime, openCount } = metrics;
    
    // Don't optimize until we have some data
    if (openCount < 3) {
      return finalConfig;
    }
    
    const optimizedConfig = { ...finalConfig };
    
    // If opening is consistently slow, reduce preload distance
    if (averageOpenTime > finalConfig.targetOpeningTime * 1.5) {
      optimizedConfig.preloadDistance = Math.max(1, finalConfig.preloadDistance - 1);
      
      if (finalConfig.monitoringEnabled) {
        console.log('🔧 [VIEWER-PERF] Reducing preload distance for better performance');
      }
    }
    
    // If opening is consistently fast, we can increase preload distance
    if (averageOpenTime < finalConfig.targetOpeningTime * 0.5 && photos.length > 100) {
      optimizedConfig.preloadDistance = Math.min(5, finalConfig.preloadDistance + 1);
      
      if (finalConfig.monitoringEnabled) {
        console.log('🚀 [VIEWER-PERF] Increasing preload distance for smoother navigation');
      }
    }
    
    return optimizedConfig;
  }, [metrics, finalConfig, photos.length]);

  // Start preloading when current index changes
  useEffect(() => {
    if (!isInitialOpenRef.current) {
      startNavigationTracking();
    }
    
    // Preload adjacent images
    const preloadTimer = setTimeout(() => {
      preloadImages();
    }, 100); // Small delay to not interfere with current image loading
    
    return () => clearTimeout(preloadTimer);
  }, [currentIndex, preloadImages, startNavigationTracking]);

  // Mark initial open as complete
  useEffect(() => {
    if (isInitialOpenRef.current) {
      isInitialOpenRef.current = false;
    }
  }, []);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      clearPreloadCache();
    };
  }, [clearPreloadCache]);

  return {
    metrics,
    startOpeningTracking,
    completeOpeningTracking,
    startNavigationTracking,
    completeNavigationTracking,
    getPreloadedImage,
    clearPreloadCache,
    getOptimizedConfig: getOptimizedConfig(),
    isPerformanceOptimal: metrics.isOptimal,
  };
};

// Export types
export type { ViewerPerformanceMetrics, ViewerPerformanceConfig };