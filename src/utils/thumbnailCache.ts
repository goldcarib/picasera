import { invoke } from '@tauri-apps/api/core';
import { convertFileSrc } from '@tauri-apps/api/core';
import { loadImageWithFsPlugin } from './imageLoader';

/**
 * Frontend thumbnail cache manager
 * Handles batching and throttling of thumbnail requests to avoid IPC overload
 */
class ThumbnailCacheManager {
  private cache: Map<string, string | null> = new Map();
  private pendingRequests: Set<string> = new Set();
  private requestQueue: string[] = [];
  private isProcessing = false;
  private readonly BATCH_SIZE = 20; // Check 20 thumbnails at a time (reduced to prevent overload)
  private readonly BATCH_DELAY = 50; // 50ms between batches (increased for stability)

  /**
   * Get thumbnail URL for a photo (with caching and batching)
   */
  async getThumbnailUrl(photoPath: string): Promise<string> {
    // Check memory cache first
    if (this.cache.has(photoPath)) {
      const cachedPath = this.cache.get(photoPath);
      if (cachedPath) {
        try {
          return await loadImageWithFsPlugin(cachedPath);
        } catch (error) {
          console.warn('Fast thumbnail loading failed, using convertFileSrc fallback:', error);
          return convertFileSrc(cachedPath);
        }
      } else {
        // No thumbnail, use original with fast loading
        try {
          return await loadImageWithFsPlugin(photoPath);
        } catch (error) {
          console.warn('Fast original loading failed, using convertFileSrc fallback:', error);
          return convertFileSrc(photoPath);
        }
      }
    }

    // Check if already pending
    if (this.pendingRequests.has(photoPath)) {
      // Wait for the pending request to complete
      return this.waitForThumbnail(photoPath);
    }

    // Add to queue
    this.requestQueue.push(photoPath);
    this.pendingRequests.add(photoPath);

    // Start processing if not already running
    if (!this.isProcessing) {
      this.processBatch();
    }

    // Wait for result
    return this.waitForThumbnail(photoPath);
  }

  /**
   * Wait for a thumbnail to be loaded
   */
  private async waitForThumbnail(photoPath: string): Promise<string> {
    // Poll until the cache has the result
    while (!this.cache.has(photoPath)) {
      await new Promise(resolve => setTimeout(resolve, 10));
    }

    const cachedPath = this.cache.get(photoPath);
    if (cachedPath) {
      try {
        return await loadImageWithFsPlugin(cachedPath);
      } catch (error) {
        console.warn('Fast thumbnail loading failed in waitForThumbnail, using convertFileSrc fallback:', error);
        return convertFileSrc(cachedPath);
      }
    } else {
      try {
        return await loadImageWithFsPlugin(photoPath);
      } catch (error) {
        console.warn('Fast original loading failed in waitForThumbnail, using convertFileSrc fallback:', error);
        return convertFileSrc(photoPath);
      }
    }
  }

  /**
   * Process queued requests in batches
   */
  private async processBatch() {
    this.isProcessing = true;

    while (this.requestQueue.length > 0) {
      // Take next batch
      const batch = this.requestQueue.splice(0, this.BATCH_SIZE);

      try {
        // Batch check thumbnails
        const results = await invoke<Record<string, string | null>>(
          'batch_check_thumbnails_command',
          { photoPaths: batch }
        );

        // Update cache
        for (const [path, thumbnailPath] of Object.entries(results)) {
          this.cache.set(path, thumbnailPath);
          this.pendingRequests.delete(path);
        }
      } catch (error) {
        console.error('Batch thumbnail check failed:', error);
        // Mark all as failed (use original)
        for (const path of batch) {
          this.cache.set(path, null);
          this.pendingRequests.delete(path);
        }
      }

      // Delay between batches to avoid overwhelming IPC
      if (this.requestQueue.length > 0) {
        await new Promise(resolve => setTimeout(resolve, this.BATCH_DELAY));
      }
    }

    this.isProcessing = false;
  }

  /**
   * Preload thumbnails for a list of photos (non-blocking)
   */
  preloadThumbnails(photoPaths: string[]) {
    // Filter out already cached/pending
    const toLoad = photoPaths.filter(
      path => !this.cache.has(path) && !this.pendingRequests.has(path)
    );

    if (toLoad.length === 0) return;

    // Add to queue
    this.requestQueue.push(...toLoad);
    toLoad.forEach(path => this.pendingRequests.add(path));

    // Start processing if not already running
    if (!this.isProcessing) {
      this.processBatch();
    }
  }

  /**
   * Clear the cache
   */
  clear() {
    this.cache.clear();
    this.pendingRequests.clear();
    this.requestQueue = [];
  }

  /**
   * Get cache size
   */
  getCacheSize(): number {
    return this.cache.size;
  }
}

// Singleton instance
export const thumbnailCache = new ThumbnailCacheManager();
