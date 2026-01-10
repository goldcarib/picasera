import { useRef, useCallback } from 'react';

/**
 * Lightweight performance monitoring hook with minimal overhead
 * Only tracks significant operations and logs in development mode
 */
export const useLightweightPerformance = (componentName: string) => {
  const metricsRef = useRef({
    renderCount: 0,
    lastRenderTime: 0,
    maxRenderTime: 0,
    startTime: 0,
  });

  const startTiming = useCallback(() => {
    if (import.meta.env.DEV) {
      metricsRef.current.startTime = performance.now();
    }
  }, []);

  const endTiming = useCallback((operation: string) => {
    if (!import.meta.env.DEV || !metricsRef.current.startTime) return;

    const duration = performance.now() - metricsRef.current.startTime;
    
    metricsRef.current.renderCount++;
    metricsRef.current.lastRenderTime = duration;
    metricsRef.current.maxRenderTime = Math.max(metricsRef.current.maxRenderTime, duration);

    // Only log if duration is significant (>16ms = missed frame)
    if (duration > 16) {
      console.log(`⚡ [PERF] ${componentName}.${operation}: ${duration.toFixed(2)}ms`);
    }

    metricsRef.current.startTime = 0;
  }, [componentName]);

  return {
    startTiming,
    endTiming,
    metrics: metricsRef.current,
  };
};

/**
 * Simple performance tracker for viewer operations
 * Tracks opening, navigation, and image loading times
 */
export const useViewerTiming = () => {
  const timingRef = useRef<{ [key: string]: number }>({});

  const startOperation = useCallback((operation: string) => {
    if (import.meta.env.DEV) {
      timingRef.current[operation] = performance.now();
    }
  }, []);

  const endOperation = useCallback((operation: string) => {
    if (!import.meta.env.DEV || !timingRef.current[operation]) return;

    const duration = performance.now() - timingRef.current[operation];
    
    // Only log significant operations (>10ms)
    if (duration > 10) {
      console.log(`🖼️ [VIEWER] ${operation}: ${duration.toFixed(2)}ms`);
    }

    delete timingRef.current[operation];
  }, []);

  return { startOperation, endOperation };
};

/**
 * Memory usage tracker (lightweight, Chrome only)
 */
export const useMemoryTracking = () => {
  const trackMemory = useCallback((label: string) => {
    if (!import.meta.env.DEV || !('memory' in performance)) return;

    const memory = (performance as any).memory;
    if (memory) {
      const usedMB = Math.round(memory.usedJSHeapSize / 1024 / 1024);
      const totalMB = Math.round(memory.totalJSHeapSize / 1024 / 1024);
      
      // Only log if memory usage is concerning (>200MB)
      if (usedMB > 200) {
        console.log(`🧠 [MEMORY] ${label}: ${usedMB}MB / ${totalMB}MB`);
      }
    }
  }, []);

  return { trackMemory };
};