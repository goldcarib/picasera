import { useRef, useCallback, useState, useEffect, useMemo } from 'react';

interface ScrollPerformanceMetrics {
  fps: number;
  averageFrameTime: number;
  droppedFrames: number;
  isSmooth: boolean;
  scrollVelocity: number;
  totalFrames: number;
}

interface ScrollPerformanceConfig {
  targetFPS: number;
  smoothnessThreshold: number; // Percentage of frames that must be smooth
  measurementWindow: number; // Number of frames to average over
  enableLogging: boolean;
}

const DEFAULT_CONFIG: ScrollPerformanceConfig = {
  targetFPS: 60,
  smoothnessThreshold: 0.9, // 90% of frames must be smooth
  measurementWindow: 60, // Average over 60 frames (1 second at 60fps)
  enableLogging: false,
};

export const useScrollPerformance = (config: Partial<ScrollPerformanceConfig> = {}) => {
  const finalConfig = { ...DEFAULT_CONFIG, ...config };
  
  const [metrics, setMetrics] = useState<ScrollPerformanceMetrics>({
    fps: 60,
    averageFrameTime: 16.67,
    droppedFrames: 0,
    isSmooth: true,
    scrollVelocity: 0,
    totalFrames: 0,
  });

  // Performance tracking refs
  const frameTimesRef = useRef<number[]>([]);
  const lastFrameTimeRef = useRef<number>(0);
  const lastScrollPositionRef = useRef<number>(0);
  const lastScrollTimeRef = useRef<number>(0);
  const metricsUpdateTimeoutRef = useRef<number | null>(null);
  const totalFramesRef = useRef<number>(0);

  // Calculate performance metrics
  const calculateMetrics = useCallback(() => {
    const frameTimes = frameTimesRef.current;
    if (frameTimes.length === 0) return;

    const averageFrameTime = frameTimes.reduce((sum, time) => sum + time, 0) / frameTimes.length;
    const fps = Math.round(1000 / averageFrameTime);
    const targetFrameTime = 1000 / finalConfig.targetFPS;
    const droppedFrames = frameTimes.filter(time => time > targetFrameTime * 1.5).length;
    const smoothFrames = frameTimes.length - droppedFrames;
    const isSmooth = smoothFrames / frameTimes.length >= finalConfig.smoothnessThreshold;

    const newMetrics: ScrollPerformanceMetrics = {
      fps,
      averageFrameTime,
      droppedFrames,
      isSmooth,
      scrollVelocity: 0, // Will be updated by scroll handler
      totalFrames: totalFramesRef.current,
    };

    setMetrics(prev => ({ ...prev, ...newMetrics }));

    // Log performance issues if enabled
    if (finalConfig.enableLogging) {
      if (fps < finalConfig.targetFPS * 0.75) {
        console.warn('🐌 [SCROLL-PERF] Poor performance:', {
          fps,
          target: finalConfig.targetFPS,
          droppedFrames,
          smoothness: `${Math.round(smoothFrames / frameTimes.length * 100)}%`,
        });
      } else if (isSmooth && fps >= finalConfig.targetFPS * 0.9) {
        console.log('⚡ [SCROLL-PERF] Smooth scrolling:', {
          fps,
          smoothness: `${Math.round(smoothFrames / frameTimes.length * 100)}%`,
        });
      }
    }

    // Keep only recent frame times
    if (frameTimesRef.current.length > finalConfig.measurementWindow) {
      frameTimesRef.current = frameTimesRef.current.slice(-finalConfig.measurementWindow);
    }
  }, [finalConfig]);

  // Frame time tracking
  const trackFrame = useCallback(() => {
    const currentTime = performance.now();
    
    if (lastFrameTimeRef.current > 0) {
      const frameTime = currentTime - lastFrameTimeRef.current;
      frameTimesRef.current.push(frameTime);
      totalFramesRef.current++;
    }
    
    lastFrameTimeRef.current = currentTime;

    // Schedule metrics update (debounced)
    if (metricsUpdateTimeoutRef.current) {
      clearTimeout(metricsUpdateTimeoutRef.current);
    }
    metricsUpdateTimeoutRef.current = window.setTimeout(calculateMetrics, 100);
  }, [calculateMetrics]);

  // Scroll event handler with performance tracking
  const handleScroll = useCallback((event: React.UIEvent<HTMLElement> | Event) => {
    const currentTime = performance.now();
    const element = event.target as HTMLElement;
    const scrollPosition = element.scrollTop;
    
    // Calculate scroll velocity
    const timeDelta = currentTime - lastScrollTimeRef.current;
    const positionDelta = Math.abs(scrollPosition - lastScrollPositionRef.current);
    const velocity = timeDelta > 0 ? positionDelta / timeDelta : 0;
    
    lastScrollPositionRef.current = scrollPosition;
    lastScrollTimeRef.current = currentTime;
    
    // Update velocity in metrics
    setMetrics(prev => ({ ...prev, scrollVelocity: velocity }));
    
    // Track frame performance
    trackFrame();
  }, [trackFrame]);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (metricsUpdateTimeoutRef.current) {
        clearTimeout(metricsUpdateTimeoutRef.current);
      }
    };
  }, []);

  // Performance recommendations based on metrics
  const getPerformanceRecommendations = useCallback(() => {
    const recommendations: string[] = [];
    
    if (metrics.fps < finalConfig.targetFPS * 0.8) {
      recommendations.push('Consider reducing overscan or thumbnail quality');
    }
    
    if (metrics.droppedFrames > metrics.totalFrames * 0.2) {
      recommendations.push('High frame drop rate - check for expensive operations in render');
    }
    
    if (!metrics.isSmooth) {
      recommendations.push('Scrolling is not smooth - consider optimizing component renders');
    }
    
    if (metrics.scrollVelocity > 5) {
      recommendations.push('Fast scrolling detected - consider increasing preload distance');
    }
    
    return recommendations;
  }, [metrics, finalConfig.targetFPS]);

  // Performance grade (A-F)
  const getPerformanceGrade = useCallback(() => {
    const fpsRatio = metrics.fps / finalConfig.targetFPS;
    const smoothnessRatio = metrics.isSmooth ? 1 : 0.5;
    const score = (fpsRatio + smoothnessRatio) / 2;
    
    if (score >= 0.9) return 'A';
    if (score >= 0.8) return 'B';
    if (score >= 0.7) return 'C';
    if (score >= 0.6) return 'D';
    return 'F';
  }, [metrics, finalConfig.targetFPS]);

  return {
    metrics,
    handleScroll,
    trackFrame,
    getPerformanceRecommendations,
    getPerformanceGrade,
    isPerformanceGood: metrics.isSmooth && metrics.fps >= finalConfig.targetFPS * 0.8,
  };
};

// Utility hook for adaptive configuration based on performance
export const useAdaptiveScrollConfig = (
  baseConfig: any,
  performanceMetrics: ScrollPerformanceMetrics
) => {
  return useMemo(() => {
    const adaptedConfig = { ...baseConfig };
    
    // Reduce overscan if performance is poor
    if (performanceMetrics.fps < 45) {
      adaptedConfig.overscan = Math.max(5, adaptedConfig.overscan - 5);
      adaptedConfig.preloadRows = Math.max(1, adaptedConfig.preloadRows - 1);
    }
    
    // Increase overscan if performance is excellent
    if (performanceMetrics.fps > 55 && performanceMetrics.isSmooth) {
      adaptedConfig.overscan = Math.min(25, adaptedConfig.overscan + 2);
    }
    
    // Adjust based on scroll velocity
    if (performanceMetrics.scrollVelocity > 3) {
      adaptedConfig.preloadRows = Math.min(5, adaptedConfig.preloadRows + 1);
    }
    
    return adaptedConfig;
  }, [baseConfig, performanceMetrics]);
};

export type { ScrollPerformanceMetrics, ScrollPerformanceConfig };