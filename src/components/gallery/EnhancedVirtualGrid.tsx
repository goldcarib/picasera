import React, { useState, useEffect, useRef, createContext, useContext, useCallback, useMemo } from 'react';
import { Photo } from '../../types';
import { PhotoThumbnail } from './PhotoThumbnail';
import { thumbnailCache } from '../../utils/thumbnailCache';
import { memoryManager } from '../../utils/memoryManager';
import { window as tauriWindow } from '@tauri-apps/api';

// Context to provide scroll container ref to child components
const ScrollContainerContext = createContext<HTMLDivElement | null>(null);
export const useScrollContainer = () => useContext(ScrollContainerContext);

interface EnhancedVirtualGridProps {
  photos: Photo[];
  onPhotoClick?: (photo: Photo, index: number) => void;
  onPhotoContextMenu?: (photo: Photo, event: React.MouseEvent) => void;
  selectedPhotoPaths?: Set<string>;
  multiSelectMode?: boolean;
  onToggleSelect?: (photoPath: string) => void;
  matchedTagsByPhoto?: Map<string, string[]>;
}

interface ScrollPerformanceStats {
  fps: number;
  averageFrameTime: number;
  droppedFrames: number;
  isSmooth: boolean;
}

interface VirtualGridConfig {
  itemSize: number;
  overscan: number;
  maxOverscan: number;
  minOverscan: number;
  preloadRows: number;
  adaptiveOverscan: boolean;
  performanceMonitoring: boolean;
}

const DEFAULT_CONFIG: VirtualGridConfig = {
  itemSize: 208, // 200px + 8px gap
  overscan: 3, // Initial overscan
  maxOverscan: 25, // Maximum overscan for smooth scrolling
  minOverscan: 3, // Minimum overscan for performance
  preloadRows: 2, // Rows to preload ahead
  adaptiveOverscan: true, // Adjust overscan based on performance
  performanceMonitoring: false, // DISABLED - Monitor scroll performance (causing issues)
};

export const EnhancedVirtualGrid: React.FC<EnhancedVirtualGridProps> = ({
  photos,
  onPhotoClick,
  onPhotoContextMenu,
  selectedPhotoPaths = new Set(),
  multiSelectMode = false,
  onToggleSelect,
  matchedTagsByPhoto = new Map(),
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [containerHeight, setContainerHeight] = useState(800);
  const [containerWidth, setContainerWidth] = useState(1200);
  const [config] = useState<VirtualGridConfig>(DEFAULT_CONFIG);
  const [performanceStats, setPerformanceStats] = useState<ScrollPerformanceStats>({
    fps: 60,
    averageFrameTime: 16.67,
    droppedFrames: 0,
    isSmooth: true,
  });

  // Performance monitoring refs
  const scrollRafRef = useRef<number | null>(null);
  const frameTimesRef = useRef<number[]>([]);
  const lastFrameTimeRef = useRef<number>(0);
  const performanceUpdateRef = useRef<number | null>(null);
  const scrollVelocityRef = useRef<number>(0);
  const lastScrollTopRef = useRef<number>(0);
  const lastScrollTimeRef = useRef<number>(0);
  // Adaptive configuration based on library size and performance
  const adaptiveConfig = useMemo(() => {
    const photoCount = photos.length;
    let adaptedConfig = { ...config };

    // Adjust overscan based on library size
    if (photoCount > 10000) {
      // Very large library - reduce overscan for memory
      adaptedConfig.overscan = Math.max(config.minOverscan, config.overscan - 5);
      adaptedConfig.preloadRows = 1;
    } else if (photoCount > 5000) {
      // Large library - moderate overscan
      adaptedConfig.overscan = config.overscan;
      adaptedConfig.preloadRows = 2;
    } else {
      // Small library - increase overscan for smoothness
      adaptedConfig.overscan = Math.min(config.maxOverscan, config.overscan + 5);
      adaptedConfig.preloadRows = 3;
    }

    // Adjust based on performance stats
    if (config.adaptiveOverscan && performanceStats.fps < 45) {
      // Poor performance - reduce overscan
      adaptedConfig.overscan = Math.max(config.minOverscan, adaptedConfig.overscan - 3);
      adaptedConfig.preloadRows = Math.max(1, adaptedConfig.preloadRows - 1);
    } else if (performanceStats.fps > 55 && performanceStats.isSmooth) {
      // Good performance - can increase overscan for smoothness
      adaptedConfig.overscan = Math.min(config.maxOverscan, adaptedConfig.overscan + 2);
    }

    return adaptedConfig;
  }, [config, photos.length, performanceStats]);

  // Update dimensions with optimized resize handling
  useEffect(() => {
    const updateDimensions = () => {
      if (containerRef.current) {
        const rect = containerRef.current.getBoundingClientRect();
        setContainerHeight(rect.height);
        setContainerWidth(rect.width);
      }
    };

    updateDimensions();
    
    // Use ResizeObserver for better performance than window resize events
    let resizeObserver: ResizeObserver | null = null;
    
    if (containerRef.current && 'ResizeObserver' in window) {
      resizeObserver = new ResizeObserver((entries) => {
        for (const entry of entries) {
          const { width, height } = entry.contentRect;
          setContainerWidth(width);
          setContainerHeight(height);
        }
      });
      resizeObserver.observe(containerRef.current);
    } else {
      // Fallback to window resize with debouncing
      let resizeTimeout: number | null = null;
      const debouncedResize = () => {
        if (resizeTimeout !== null) {
          clearTimeout(resizeTimeout);
        }
        resizeTimeout = window.setTimeout(updateDimensions, 150);
      };
      
      window.addEventListener('resize', debouncedResize);
      return () => {
        window.removeEventListener('resize', debouncedResize);
        if (resizeTimeout !== null) {
          clearTimeout(resizeTimeout);
        }
      };
    }

    return () => {
      if (resizeObserver) {
        resizeObserver.disconnect();
      }
    };
  }, []);

  // Performance monitoring
  const updatePerformanceStats = useCallback(() => {
    const frameTimes = frameTimesRef.current;
    if (frameTimes.length === 0) return;

    const averageFrameTime = frameTimes.reduce((sum, time) => sum + time, 0) / frameTimes.length;
    const fps = Math.round(1000 / averageFrameTime);
    const droppedFrames = frameTimes.filter(time => time > 20).length; // Frames > 20ms (< 50fps)
    const isSmooth = fps >= 50 && droppedFrames / frameTimes.length < 0.1; // < 10% dropped frames

    setPerformanceStats({
      fps,
      averageFrameTime,
      droppedFrames,
      isSmooth,
    });

    // Log performance issues
    if (config.performanceMonitoring) {
      if (fps < 30) {
        console.warn('🐌 [PERF] Poor scroll performance:', { fps, averageFrameTime, droppedFrames });
      } else if (fps >= 55) {
        console.log('⚡ [PERF] Smooth scrolling:', { fps, averageFrameTime });
      }
    }

    // Clear frame times for next measurement
    frameTimesRef.current = [];
  }, [config.performanceMonitoring]);

  // Enhanced scroll handling with performance monitoring
  const handleScroll = useCallback((e: React.UIEvent<HTMLDivElement>) => {
    const currentTime = performance.now();
    const newScrollTop = e.currentTarget.scrollTop;
    
    // Calculate scroll velocity
    const timeDelta = currentTime - lastScrollTimeRef.current;
    const scrollDelta = Math.abs(newScrollTop - lastScrollTopRef.current);
    scrollVelocityRef.current = timeDelta > 0 ? scrollDelta / timeDelta : 0;
    
    lastScrollTopRef.current = newScrollTop;
    lastScrollTimeRef.current = currentTime;

    // Track frame time for performance monitoring
    if (lastFrameTimeRef.current > 0) {
      const frameTime = currentTime - lastFrameTimeRef.current;
      frameTimesRef.current.push(frameTime);
      
      // Limit frame time history to last 60 frames
      if (frameTimesRef.current.length > 60) {
        frameTimesRef.current.shift();
      }
    }
    lastFrameTimeRef.current = currentTime;

    // Cancel any pending RAF
    if (scrollRafRef.current !== null) {
      cancelAnimationFrame(scrollRafRef.current);
    }
    
    // Schedule update on next animation frame
    scrollRafRef.current = requestAnimationFrame(() => {
      setScrollTop(newScrollTop);
      scrollRafRef.current = null;
    });

    // Update performance stats periodically
    if (performanceUpdateRef.current) {
      clearTimeout(performanceUpdateRef.current);
    }
    performanceUpdateRef.current = window.setTimeout(updatePerformanceStats, 1000);
  }, [updatePerformanceStats]);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (scrollRafRef.current !== null) {
        cancelAnimationFrame(scrollRafRef.current);
      }
      if (performanceUpdateRef.current !== null) {
        clearTimeout(performanceUpdateRef.current);
      }
    };
  }, []);



  // Calculate grid dimensions with dynamic sizing
  const gridDimensions = useMemo(() => {
    const columnCount = Math.max(1, Math.floor(containerWidth / adaptiveConfig.itemSize));
    const rowCount = Math.ceil(photos.length / columnCount);
    const totalHeight = rowCount * adaptiveConfig.itemSize;
    
    return { columnCount, rowCount, totalHeight };
  }, [containerWidth, adaptiveConfig.itemSize, photos.length]);

  // Calculate visible range with adaptive overscan
  const visibleRange = useMemo(() => {
    const { rowCount } = gridDimensions;
    const overscan = adaptiveConfig.overscan;
    
    const startRow = Math.max(0, Math.floor(scrollTop / adaptiveConfig.itemSize) - overscan);
    const endRow = Math.min(
      rowCount,
      Math.ceil((scrollTop + containerHeight) / adaptiveConfig.itemSize) + overscan
    );
    
    return { startRow, endRow };
  }, [scrollTop, containerHeight, adaptiveConfig.itemSize, adaptiveConfig.overscan, gridDimensions.rowCount]);

  // Get visible items with memoization
  const visibleItems = useMemo(() => {
    const { columnCount } = gridDimensions;
    const { startRow, endRow } = visibleRange;
    const items: Array<{ photo: Photo; photoIndex: number; row: number; col: number }> = [];
    
    for (let row = startRow; row < endRow; row++) {
      for (let col = 0; col < columnCount; col++) {
        const photoIndex = row * columnCount + col;
        if (photoIndex < photos.length) {
          items.push({
            photo: photos[photoIndex],
            photoIndex,
            row,
            col,
          });
        }
      }
    }
    
    return items;
  }, [photos, gridDimensions.columnCount, visibleRange.startRow, visibleRange.endRow]);


    useEffect(() => {
  console.log('📊 [GRID DEBUG]', {
    scrollTop,
    containerHeight,
    photosTotal: photos.length,
    visibleCount: visibleItems.length,
    itemSize: adaptiveConfig.itemSize
  });
}, [scrollTop, containerHeight, visibleItems.length]);
  // Intelligent preloading based on scroll velocity and direction
  useEffect(() => {
    const { columnCount, rowCount } = gridDimensions;
    const { endRow } = visibleRange;
    const visiblePaths = visibleItems.map(item => item.photo.path);
    
    // Adaptive preloading based on scroll velocity
    let preloadRows = adaptiveConfig.preloadRows;
    if (scrollVelocityRef.current > 2) preloadRows = Math.min(preloadRows + 2, 5);
    
    // Calculate preload range
    const preloadEndRow = Math.min(rowCount, endRow + preloadRows);
    const preloadPaths: string[] = [];
    
    for (let row = endRow; row < preloadEndRow; row++) {
      for (let col = 0; col < columnCount; col++) {
        const index = row * columnCount + col;
        if (index < photos.length) {
          preloadPaths.push(photos[index].path);
        }
      }
    }
    
    // Preload thumbnails if we have items to preload
    if (visiblePaths.length > 0) {
      thumbnailCache.preloadThumbnails([...visiblePaths, ...preloadPaths]);
    }

    // Register memory cleanup listener for invisible items
    const cleanupInvisibleItems = () => {
      const allVisiblePaths = new Set([...visiblePaths, ...preloadPaths]);
      
      // Mark items outside visible + preload range as invisible for memory cleanup
      /*photos.forEach((photo) => {
        if (!allVisiblePaths.has(photo.path)) {
          memoryManager.markImageInvisible(photo.path);
        }
      });*/
    };

    // Debounce cleanup to avoid excessive calls
    const cleanupTimeout = setTimeout(cleanupInvisibleItems, 500);
    
    return () => clearTimeout(cleanupTimeout);
  }, [visibleItems, gridDimensions, visibleRange, adaptiveConfig.preloadRows, photos]);

  // Performance monitoring display (development only)
  const showPerformanceStats = import.meta.env.DEV && config.performanceMonitoring;

  return (
    <ScrollContainerContext.Provider value={containerRef.current}>
      <div className="relative h-full">
        {/* Performance stats overlay (development only) */}
        {showPerformanceStats && (
          <div className="absolute top-2 left-2 z-50 bg-black/80 text-white text-xs p-2 rounded font-mono">
            <div>FPS: {performanceStats.fps}</div>
            <div>Frame: {performanceStats.averageFrameTime.toFixed(1)}ms</div>
            <div>Dropped: {performanceStats.droppedFrames}</div>
            <div>Overscan: {adaptiveConfig.overscan}</div>
            <div>Items: {visibleItems.length}</div>
            <div>Photos: {photos.length}</div>
          </div>
        )}
        
        <div
          ref={containerRef}
          onScroll={handleScroll}
          className="absolute inset-0 overflow-y-auto"
          style={{ 
            position: 'absolute',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            willChange: 'scroll-position',
            scrollBehavior: 'auto',
            overscrollBehavior: 'contain',
          }}
        >
          <div style={{ height: gridDimensions.totalHeight, position: 'relative', width: '100%' }}>
            {visibleItems.map(({ photo, photoIndex, row, col }) => (
              <div
                key={photo.path}
                style={{
                  position: 'absolute',
                  top: row * adaptiveConfig.itemSize + 4,
                  left: col * adaptiveConfig.itemSize + 4,
                  width: adaptiveConfig.itemSize - 8,
                  height: adaptiveConfig.itemSize - 8,
                  // Optimize rendering
                  willChange: 'transform',
                  contain: 'layout style paint',
                }}
              >
                <PhotoThumbnail
                  photo={photo}
                  onClick={() => onPhotoClick?.(photo, photoIndex)}
                  onContextMenu={onPhotoContextMenu}
                  isSelected={selectedPhotoPaths.has(photo.path)}
                  multiSelectMode={multiSelectMode}
                  onToggleSelect={() => onToggleSelect?.(photo.path)}
                  matchedTagIds={matchedTagsByPhoto.get(photo.path) || []}
                />
              </div>
            ))}
          </div>
        </div>
      </div>
    </ScrollContainerContext.Provider>
  );
};

// Export performance stats for external monitoring
export type { ScrollPerformanceStats, VirtualGridConfig };