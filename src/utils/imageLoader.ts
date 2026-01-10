
import { debug, timing } from './debug';

// Cache for loaded images to prevent duplicate requests
const imageCache = new Map<string, Promise<string>>();
const MAX_CACHE_SIZE = 100; // Limit cache size to prevent memory issues

/**
 * Loads an image using the fastest available method with caching
 * Returns a data URL that can be used directly in img src
 */
export async function loadImageWithFsPlugin(path: string, isThumbnail: boolean = false): Promise<string> {
  // Check cache first
  if (imageCache.has(path)) {
    debug.cache('Cache hit for:', path);
    return imageCache.get(path)!;
  }
  
  // Create promise for this image load
  const loadPromise = loadImageInternal(path, isThumbnail);
  
  // Add to cache (with size limit)
  if (imageCache.size >= MAX_CACHE_SIZE) {
    // Remove oldest entry
    const firstKey = imageCache.keys().next().value;
    if (firstKey) {
      imageCache.delete(firstKey);
    }
  }
  imageCache.set(path, loadPromise);
  
  return loadPromise;
}

/**
 * Internal image loading function
 */
async function loadImageInternal(path: string, isThumbnail: boolean): Promise<string> {
  const startTime = timing.start('Image load');
  
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    
    // Use appropriate command based on whether it's a thumbnail
    const command = isThumbnail ? 'read_thumbnail_as_data_url' : 'read_image_as_data_url';
    const params = isThumbnail ? { path, maxSizeMb: 5.0 } : { path };
    
    const dataUrl = await invoke<string>(command, params);
    timing.end('Image load', startTime);
    debug.cache('Fast load success:', path);
    return dataUrl;
  } catch (rustError) {
    debug.warn('Rust command failed, using convertFileSrc as fallback:', rustError);
    
    // Fallback: convertFileSrc (slower but should work)
    const { convertFileSrc } = await import('@tauri-apps/api/core');
    const fallbackUrl = convertFileSrc(path);
    timing.end('Image load (fallback)', startTime);
    return fallbackUrl;
  }
}

/**
 * Loads a thumbnail with size optimization
 */
export async function loadThumbnailWithFsPlugin(path: string): Promise<string> {
  return loadImageWithFsPlugin(path, true);
}

/**
 * Preloads an image in the background with priority control
 */
export async function preloadImage(path: string, priority: 'high' | 'low' = 'low'): Promise<void> {
  try {
    if (priority === 'high') {
      // High priority: load immediately
      await loadImageWithFsPlugin(path);
    } else {
      // Low priority: defer to next tick to not block UI
      await new Promise(resolve => setTimeout(resolve, 0));
      await loadImageWithFsPlugin(path);
    }
    debug.cache('Preloaded:', path);
  } catch (err) {
    debug.warn('Failed to preload:', path, err);
  }
}

/**
 * Clears the image cache to free memory
 */
export function clearImageCache(): void {
  imageCache.clear();
  debug.cache('Image cache cleared');
}

/**
 * Gets cache statistics
 */
export function getCacheStats() {
  return {
    size: imageCache.size,
    maxSize: MAX_CACHE_SIZE,
    keys: Array.from(imageCache.keys())
  };
}
