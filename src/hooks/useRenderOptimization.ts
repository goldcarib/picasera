/**
 * React Rendering Performance Optimization Hook
 * 
 * Provides comprehensive memoization strategies and render monitoring
 * for optimal performance with large photo libraries (15,000+ photos).
 */

import React, { useRef, useCallback, useMemo, useEffect, useState } from 'react';

interface RenderStats {
  renderCount: number;
  lastRenderTime: number;
  averageRenderTime: number;
  renderTimes: number[];
  isRenderingFrequently: boolean;
}

interface RenderOptimizationConfig {
  enableMonitoring: boolean;
  maxRenderTimes: number;
  frequentRenderThreshold: number; // renders per second
  logSlowRenders: boolean;
  slowRenderThreshold: number; // milliseconds
}

const DEFAULT_CONFIG: RenderOptimizationConfig = {
  enableMonitoring: import.meta.env.DEV,
  maxRenderTimes: 100,
  frequentRenderThreshold: 10, // 10 renders per second
  logSlowRenders: true,
  slowRenderThreshold: 16, // 16ms (60fps threshold)
};

/**
 * Hook for monitoring and optimizing React component renders
 */
export const useRenderOptimization = (
  componentName: string,
  config: Partial<RenderOptimizationConfig> = {}
) => {
  const finalConfig = { ...DEFAULT_CONFIG, ...config };
  const renderStatsRef = useRef<RenderStats>({
    renderCount: 0,
    lastRenderTime: 0,
    averageRenderTime: 0,
    renderTimes: [],
    isRenderingFrequently: false,
  });

  // Track render performance
  useEffect(() => {
    if (!finalConfig.enableMonitoring) return;

    const now = performance.now();
    const stats = renderStatsRef.current;
    
    // Calculate render time (time since last render)
    const renderTime = stats.lastRenderTime > 0 ? now - stats.lastRenderTime : 0;
    
    if (renderTime > 0) {
      stats.renderTimes.push(renderTime);
      
      // Keep only recent render times
      if (stats.renderTimes.length > finalConfig.maxRenderTimes) {
        stats.renderTimes.shift();
      }
      
      // Calculate average
      stats.averageRenderTime = stats.renderTimes.reduce((sum, time) => sum + time, 0) / stats.renderTimes.length;
      
      // Check for frequent rendering
      const recentRenders = stats.renderTimes.filter(time => time < 1000 / finalConfig.frequentRenderThreshold);
      stats.isRenderingFrequently = recentRenders.length > finalConfig.frequentRenderThreshold;
      
      // Log slow renders
      if (finalConfig.logSlowRenders && renderTime > finalConfig.slowRenderThreshold) {
        console.warn(`🐌 [RENDER] Slow render in ${componentName}:`, {
          renderTime: `${renderTime.toFixed(2)}ms`,
          renderCount: stats.renderCount,
          averageRenderTime: `${stats.averageRenderTime.toFixed(2)}ms`,
        });
      }
      
      // Log frequent rendering
      if (stats.isRenderingFrequently) {
        console.warn(`🔄 [RENDER] Frequent rendering in ${componentName}:`, {
          rendersPerSecond: Math.round(1000 / stats.averageRenderTime),
          renderCount: stats.renderCount,
        });
      }
    }
    
    stats.renderCount++;
    stats.lastRenderTime = now;
  });

  return {
    renderStats: renderStatsRef.current,
    isOptimized: !renderStatsRef.current.isRenderingFrequently,
  };
};

/**
 * Optimized memoization for photo arrays
 */
export const useMemoizedPhotos = (photos: any[], dependencies: any[] = []) => {
  return useMemo(() => photos, [photos.length, ...dependencies]);
};

/**
 * Optimized callback memoization
 */
export const useOptimizedCallback = <T extends (...args: any[]) => any>(
  callback: T,
  dependencies: any[]
): T => {
  return useCallback(callback, dependencies);
};

/**
 * Debounced state updates for performance
 */
export const useDebouncedState = <T>(
  initialValue: T,
  delay: number = 300
): [T, (value: T) => void, T] => {
  const [value, setValue] = useState(initialValue);
  const [debouncedValue, setDebouncedValue] = useState(initialValue);
  const timeoutRef = useRef<number | null>(null);

  const setDebouncedState = useCallback((newValue: T) => {
    setValue(newValue);
    
    if (timeoutRef.current) {
      clearTimeout(timeoutRef.current);
    }
    
    timeoutRef.current = window.setTimeout(() => {
      setDebouncedValue(newValue);
    }, delay);
  }, [delay]);

  useEffect(() => {
    return () => {
      if (timeoutRef.current) {
        clearTimeout(timeoutRef.current);
      }
    };
  }, []);

  return [value, setDebouncedState, debouncedValue];
};

/**
 * Optimized intersection observer for large lists
 */
export const useOptimizedIntersectionObserver = (
  callback: (entries: IntersectionObserverEntry[]) => void,
  options: IntersectionObserverInit = {}
) => {
  const observerRef = useRef<IntersectionObserver | null>(null);
  const callbackRef = useRef(callback);
  
  // Update callback ref when callback changes
  useEffect(() => {
    callbackRef.current = callback;
  }, [callback]);

  const observe = useCallback((element: Element) => {
    if (!observerRef.current) {
      observerRef.current = new IntersectionObserver(
        (entries) => callbackRef.current(entries),
        {
          rootMargin: '100px',
          threshold: 0,
          ...options,
        }
      );
    }
    
    observerRef.current.observe(element);
  }, [options]);

  const unobserve = useCallback((element: Element) => {
    if (observerRef.current) {
      observerRef.current.unobserve(element);
    }
  }, []);

  const disconnect = useCallback(() => {
    if (observerRef.current) {
      observerRef.current.disconnect();
      observerRef.current = null;
    }
  }, []);

  useEffect(() => {
    return () => {
      disconnect();
    };
  }, [disconnect]);

  return { observe, unobserve, disconnect };
};

/**
 * Performance-optimized component wrapper
 */
export const withRenderOptimization = <P extends object>(
  Component: React.ComponentType<P>,
  componentName: string,
  customMemoCheck?: (prevProps: P, nextProps: P) => boolean
) => {
  const OptimizedComponent = React.memo<P>((props) => {
    useRenderOptimization(componentName);
    
    return React.createElement(Component, props);
  }, customMemoCheck);

  OptimizedComponent.displayName = `Optimized(${componentName})`;
  return OptimizedComponent;
};

// Export types
export type { RenderStats, RenderOptimizationConfig };