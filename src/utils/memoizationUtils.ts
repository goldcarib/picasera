/**
 * Comprehensive Memoization Utilities for Large Photo Libraries
 * 
 * These utilities are optimized for handling 10,000+ photo libraries
 * with minimal re-renders and efficient memory usage.
 */

import { useMemo, useCallback, useState, useEffect, useRef } from 'react';
import { Photo } from '../types';

/**
 * Optimized photo array memoization
 * Only re-memoizes when photo count changes, not on array reference changes
 */
export const useMemoizedPhotos = (
  photos: Photo[],
  dependencies: any[] = []
): Photo[] => {
  return useMemo(() => photos, [photos.length, ...dependencies]);
};

/**
 * Optimized Set memoization for selected photos
 * Prevents unnecessary Set recreation on every render
 */
export const useMemoizedSet = <T>(
  items: T[],
  keyExtractor?: (item: T) => string
): Set<string> => {
  return useMemo(() => {
    return new Set(
      items.map(item => keyExtractor ? keyExtractor(item) : String(item))
    );
  }, [items.length, keyExtractor]);
};

/**
 * Stable callback memoization with dependency tracking
 */
export const useStableCallback = <T extends (...args: any[]) => any>(
  callback: T,
  dependencies: any[]
): T => {
  return useCallback(callback, dependencies);
};

/**
 * Optimized photo filtering with memoization
 * Handles complex filter combinations efficiently for large libraries
 */
export const useMemoizedPhotoFilter = (
  photos: Photo[],
  filters: {
    yearFilter?: number | null;
    monthFilter?: number | null;
    searchQuery?: string;
    colorFilter?: { r: number; g: number; b: number } | null;
    countryFilter?: string | null;
    ratingFilter?: number | null;
    aspectRatioFilter?: 'portrait' | 'landscape' | 'square' | null;
  }
): Photo[] => {
  const { 
    yearFilter, 
    monthFilter, 
    searchQuery, 
    colorFilter, 
    countryFilter, 
    ratingFilter,
    aspectRatioFilter 
  } = filters;

  return useMemo(() => {
    let filtered = photos;

    // Date filters (most common, apply first)
    if (yearFilter) {
      filtered = filtered.filter(photo => photo.year === yearFilter);
    }

    if (monthFilter) {
      filtered = filtered.filter(photo => photo.month === monthFilter);
    }

    // Rating filter
    if (ratingFilter !== null && ratingFilter !== undefined) {
      filtered = filtered.filter(photo => (photo.rating || 0) >= ratingFilter);
    }

    // Country filter
    if (countryFilter) {
      filtered = filtered.filter(photo => photo.country === countryFilter);
    }

    // Aspect ratio filter
    if (aspectRatioFilter) {
      filtered = filtered.filter(photo => {
        if (!photo.width || !photo.height) return false;
        const ratio = photo.width / photo.height;
        switch (aspectRatioFilter) {
          case 'portrait': return ratio < 0.95;
          case 'landscape': return ratio > 1.05;
          case 'square': return ratio >= 0.95 && ratio <= 1.05;
          default: return true;
        }
      });
    }

    // Color filter (computationally expensive, apply late)
    if (colorFilter && colorFilter.r !== undefined) {
      filtered = filtered.filter(photo => {
        if (!photo.dominant_colors || photo.dominant_colors.length === 0) {
          return false;
        }
        
        // Check if any dominant color is similar to the filter color
        return photo.dominant_colors.some(color => {
          const distance = Math.sqrt(
            Math.pow(color.r - colorFilter.r, 2) +
            Math.pow(color.g - colorFilter.g, 2) +
            Math.pow(color.b - colorFilter.b, 2)
          );
          return distance <= 70; // Default threshold
        });
      });
    }

    // Search query (most expensive, apply last)
    if (searchQuery && searchQuery.trim()) {
      const searchTerms = searchQuery.toLowerCase().trim().split(/\s+/);
      filtered = filtered.filter(photo => {
        const filename = photo.path.split(/[\\/]/).pop()?.toLowerCase() || '';
        const dateStr = photo.date_created ? new Date(photo.date_created * 1000).toLocaleDateString() : '';
        const cameraMake = photo.exif?.camera_make?.toLowerCase() || '';
        const cameraModel = photo.exif?.camera_model?.toLowerCase() || '';
        
        const searchableText = [filename, dateStr, cameraMake, cameraModel].join(' ');
        
        return searchTerms.every(term => searchableText.includes(term));
      });
    }

    return filtered;
  }, [
    photos.length, 
    yearFilter, 
    monthFilter, 
    searchQuery, 
    colorFilter?.r, 
    colorFilter?.g, 
    colorFilter?.b,
    countryFilter,
    ratingFilter,
    aspectRatioFilter
  ]);
};

/**
 * Debounced value hook with cleanup
 */
export const useDebouncedValue = <T>(value: T, delay: number): T => {
  const [debouncedValue, setDebouncedValue] = useState(value);

  useEffect(() => {
    const timeout = setTimeout(() => {
      setDebouncedValue(value);
    }, delay);

    return () => clearTimeout(timeout);
  }, [value, delay]);

  return debouncedValue;
};

/**
 * Memoized photo grouping by date for timeline views
 */
export const useMemoizedPhotoGroups = (
  photos: Photo[],
  groupBy: 'year' | 'month' | 'day' = 'month'
): Map<string, Photo[]> => {
  return useMemo(() => {
    const groups = new Map<string, Photo[]>();
    
    photos.forEach(photo => {
      if (!photo.date_created) return;
      
      const date = new Date(photo.date_created * 1000);
      let key: string;
      
      switch (groupBy) {
        case 'year':
          key = date.getFullYear().toString();
          break;
        case 'month':
          key = `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}`;
          break;
        case 'day':
          key = `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
          break;
        default:
          key = 'unknown';
      }
      
      if (!groups.has(key)) {
        groups.set(key, []);
      }
      groups.get(key)!.push(photo);
    });
    
    return groups;
  }, [photos.length, groupBy]);
};

/**
 * Memoized visible range calculation for virtual scrolling
 */
export const useMemoizedVisibleRange = (
  scrollTop: number,
  containerHeight: number,
  itemHeight: number,
  totalItems: number,
  overscan: number = 5
): { startIndex: number; endIndex: number; visibleItems: number } => {
  return useMemo(() => {
    const startIndex = Math.max(0, Math.floor(scrollTop / itemHeight) - overscan);
    const visibleItems = Math.ceil(containerHeight / itemHeight) + (overscan * 2);
    const endIndex = Math.min(totalItems, startIndex + visibleItems);
    
    return { startIndex, endIndex, visibleItems };
  }, [scrollTop, containerHeight, itemHeight, totalItems, overscan]);
};

/**
 * Throttled callback hook for performance-critical operations
 */
export const useThrottledCallback = <T extends (...args: any[]) => any>(
  callback: T,
  delay: number,
  dependencies: any[]
): T => {
  const lastRun = useRef(Date.now());
  
  return useCallback((...args: Parameters<T>) => {
    const now = Date.now();
    if (now - lastRun.current >= delay) {
      lastRun.current = now;
      return callback(...args);
    }
  }, [callback, delay, ...dependencies]) as T;
};

/**
 * Memoized photo statistics for large libraries
 */
export const useMemoizedPhotoStats = (photos: Photo[]) => {
  return useMemo(() => {
    const stats = {
      total: photos.length,
      withDates: 0,
      withGPS: 0,
      withRatings: 0,
      byYear: new Map<number, number>(),
      byFormat: new Map<string, number>(),
      totalSizeMB: 0,
    };
    
    photos.forEach(photo => {
      if (photo.date_created) stats.withDates++;
      if (photo.exif?.gps_latitude && photo.exif?.gps_longitude) stats.withGPS++;
      if (photo.rating && photo.rating > 0) stats.withRatings++;
      
      if (photo.year) {
        stats.byYear.set(photo.year, (stats.byYear.get(photo.year) || 0) + 1);
      }
      
      const extension = photo.path.split('.').pop()?.toLowerCase() || 'unknown';
      stats.byFormat.set(extension, (stats.byFormat.get(extension) || 0) + 1);
      
      if (photo.size) {
        stats.totalSizeMB += photo.size / (1024 * 1024);
      }
    });
    
    return stats;
  }, [photos.length]);
};

/**
 * Stable reference hook - prevents unnecessary re-renders when object content hasn't changed
 */
export const useStableReference = <T>(value: T, compareFn?: (a: T, b: T) => boolean): T => {
  const ref = useRef<T>(value);
  
  const hasChanged = compareFn 
    ? !compareFn(ref.current, value)
    : JSON.stringify(ref.current) !== JSON.stringify(value);
  
  if (hasChanged) {
    ref.current = value;
  }
  
  return ref.current;
};