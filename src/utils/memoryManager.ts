/**
 * Memory Management System for Large Photo Libraries
 * 
 * Monitors memory usage and implements automatic cleanup to prevent
 * memory pressure when handling 15,000+ photos.
 */

interface MemoryStats {
  usedJSHeapSize: number;
  totalJSHeapSize: number;
  jsHeapSizeLimit: number;
  usedMB: number;
  totalMB: number;
  limitMB: number;
  usagePercent: number;
}

interface MemoryConfig {
  maxMemoryMB: number;        // 2GB limit
  warningThresholdPercent: number;  // 75% warning
  cleanupThresholdPercent: number;  // 85% cleanup
  monitoringIntervalMs: number;     // 5 seconds
}

interface ImageCacheEntry {
  url: string;
  size: number;
  lastAccessed: number;
  isVisible: boolean;
}

class MemoryManager {
  private config: MemoryConfig = {
    maxMemoryMB: 2048,        // 2GB limit
    warningThresholdPercent: 75,
    cleanupThresholdPercent: 85,
    monitoringIntervalMs: 5000,
  };

  private imageCache = new Map<string, ImageCacheEntry>();
  private monitoringInterval: number | null = null;
  private listeners: Array<(stats: MemoryStats) => void> = [];
  private warningListeners: Array<(stats: MemoryStats) => void> = [];
  private cleanupListeners: Array<() => void> = [];
  private lastCleanupTime = 0;
  private isCleanupInProgress = false;

  constructor(config?: Partial<MemoryConfig>) {
    if (config) {
      this.config = { ...this.config, ...config };
    }
    
    // Development mode: More aggressive monitoring and lower thresholds
    if (import.meta.env.DEV) {
      this.config.maxMemoryMB = Math.min(this.config.maxMemoryMB, 1024); // 1GB limit in dev
      this.config.warningThresholdPercent = 60; // Earlier warning in dev
      this.config.cleanupThresholdPercent = 75; // Earlier cleanup in dev
      this.config.monitoringIntervalMs = 3000; // More frequent monitoring in dev
      console.log('🧠 [DEV] Memory manager configured for development mode:', this.config);
    }
  }

  /**
   * Start memory monitoring
   */
  startMonitoring(): void {
    if (this.monitoringInterval) return;

    const mode = import.meta.env.DEV ? 'DEVELOPMENT' : 'PRODUCTION';
    console.log(`🧠 [MEMORY] Starting memory monitoring (${mode} mode)`);
    console.log('🧠 [MEMORY] Config:', this.config);

    this.monitoringInterval = window.setInterval(() => {
      const stats = this.getMemoryStats();
      
      // Notify listeners
      this.listeners.forEach(listener => listener(stats));

      // Check thresholds
      if (stats.usagePercent >= this.config.cleanupThresholdPercent) {
        this.triggerCleanup(stats);
      } else if (stats.usagePercent >= this.config.warningThresholdPercent) {
        this.triggerWarning(stats);
      }
    }, this.config.monitoringIntervalMs);
  }

  /**
   * Stop memory monitoring
   */
  stopMonitoring(): void {
    if (this.monitoringInterval) {
      clearInterval(this.monitoringInterval);
      this.monitoringInterval = null;
      console.log('🧠 [MEMORY] Stopped memory monitoring');
    }
  }

  /**
   * Get current memory statistics
   */
  getMemoryStats(): MemoryStats {
    const memory = (performance as any).memory;
    
    if (!memory) {
      // Fallback for browsers without memory API
      return {
        usedJSHeapSize: 0,
        totalJSHeapSize: 0,
        jsHeapSizeLimit: this.config.maxMemoryMB * 1024 * 1024,
        usedMB: 0,
        totalMB: 0,
        limitMB: this.config.maxMemoryMB,
        usagePercent: 0,
      };
    }

    const usedMB = Math.round(memory.usedJSHeapSize / 1024 / 1024);
    const totalMB = Math.round(memory.totalJSHeapSize / 1024 / 1024);
    const limitMB = Math.round(memory.jsHeapSizeLimit / 1024 / 1024);
    
    // Use our configured limit if it's lower than browser limit
    const effectiveLimitMB = Math.min(limitMB, this.config.maxMemoryMB);
    const usagePercent = Math.round((usedMB / effectiveLimitMB) * 100);

    return {
      usedJSHeapSize: memory.usedJSHeapSize,
      totalJSHeapSize: memory.totalJSHeapSize,
      jsHeapSizeLimit: memory.jsHeapSizeLimit,
      usedMB,
      totalMB,
      limitMB: effectiveLimitMB,
      usagePercent,
    };
  }

  /**
   * Register an image in the cache
   */
  registerImage(photoPath: string, url: string, estimatedSizeMB: number = 1): void {
    this.imageCache.set(photoPath, {
      url,
      size: estimatedSizeMB * 1024 * 1024, // Convert to bytes
      lastAccessed: Date.now(),
      isVisible: true,
    });
  }

  /**
   * Mark an image as accessed (for LRU tracking)
   */
  accessImage(photoPath: string): void {
    const entry = this.imageCache.get(photoPath);
    if (entry) {
      entry.lastAccessed = Date.now();
      entry.isVisible = true;
    }
  }

  /**
   * Mark an image as no longer visible
   */
  markImageInvisible(photoPath: string): void {
    const entry = this.imageCache.get(photoPath);
    if (entry) {
      entry.isVisible = false;
    }
  }

  /**
   * Remove an image from cache
   */
  removeImage(photoPath: string): void {
    const entry = this.imageCache.get(photoPath);
    if (entry) {
      // Revoke blob URL to free memory
      if (entry.url.startsWith('blob:')) {
        URL.revokeObjectURL(entry.url);
      }
      this.imageCache.delete(photoPath);
      console.log('🧠 [MEMORY] Removed image from cache:', photoPath);
    }
  }

  /**
   * Get cache statistics
   */
  getCacheStats(): { count: number; estimatedSizeMB: number } {
    let totalSize = 0;
    for (const entry of this.imageCache.values()) {
      totalSize += entry.size;
    }
    
    return {
      count: this.imageCache.size,
      estimatedSizeMB: Math.round(totalSize / 1024 / 1024),
    };
  }

  /**
   * Trigger memory warning
   */
  private triggerWarning(stats: MemoryStats): void {
    console.warn('⚠️ [MEMORY] Memory usage warning:', `${stats.usedMB}MB (${stats.usagePercent}%)`);
    this.warningListeners.forEach(listener => listener(stats));
  }

  /**
   * Trigger memory cleanup
   */
  private triggerCleanup(stats: MemoryStats): void {
    if (this.isCleanupInProgress) return;
    
    const now = Date.now();
    const timeSinceLastCleanup = now - this.lastCleanupTime;
    
    // Don't cleanup too frequently (minimum 30 seconds between cleanups)
    if (timeSinceLastCleanup < 30000) return;

    console.warn('🧹 [MEMORY] Memory cleanup triggered:', `${stats.usedMB}MB (${stats.usagePercent}%)`);
    this.performCleanup();
    this.lastCleanupTime = now;
  }

  /**
   * Perform memory cleanup
   */
  private async performCleanup(): Promise<void> {
    if (this.isCleanupInProgress) return;
    
    this.isCleanupInProgress = true;
    const startTime = performance.now();
    
    try {
      // 1. Remove invisible images (LRU order)
      const invisibleImages = Array.from(this.imageCache.entries())
        .filter(([_, entry]) => !entry.isVisible)
        .sort((a, b) => a[1].lastAccessed - b[1].lastAccessed); // Oldest first

      let removedCount = 0;
      let freedMB = 0;

      // Remove up to 50% of invisible images
      const maxToRemove = Math.ceil(invisibleImages.length * 0.5);
      for (let i = 0; i < Math.min(maxToRemove, invisibleImages.length); i++) {
        const [photoPath, entry] = invisibleImages[i];
        freedMB += entry.size / 1024 / 1024;
        this.removeImage(photoPath);
        removedCount++;
      }

      // 2. Notify cleanup listeners (for additional cleanup)
      this.cleanupListeners.forEach(listener => listener());

      // 3. Force garbage collection if available
      if ((window as any).gc) {
        (window as any).gc();
      }

      const endTime = performance.now();
      console.log('🧹 [MEMORY] Cleanup completed:', {
        removedImages: removedCount,
        freedMB: Math.round(freedMB),
        durationMs: Math.round(endTime - startTime),
      });

    } catch (error) {
      console.error('❌ [MEMORY] Cleanup failed:', error);
    } finally {
      this.isCleanupInProgress = false;
    }
  }

  /**
   * Add memory stats listener
   */
  onMemoryStats(listener: (stats: MemoryStats) => void): () => void {
    this.listeners.push(listener);
    return () => {
      const index = this.listeners.indexOf(listener);
      if (index > -1) {
        this.listeners.splice(index, 1);
      }
    };
  }

  /**
   * Add memory warning listener
   */
  onMemoryWarning(listener: (stats: MemoryStats) => void): () => void {
    this.warningListeners.push(listener);
    return () => {
      const index = this.warningListeners.indexOf(listener);
      if (index > -1) {
        this.warningListeners.splice(index, 1);
      }
    };
  }

  /**
   * Add cleanup listener
   */
  onCleanup(listener: () => void): () => void {
    this.cleanupListeners.push(listener);
    return () => {
      const index = this.cleanupListeners.indexOf(listener);
      if (index > -1) {
        this.cleanupListeners.splice(index, 1);
      }
    };
  }

  /**
   * Force immediate cleanup
   */
  async forceCleanup(): Promise<void> {
    console.log('🧹 [MEMORY] Force cleanup requested');
    await this.performCleanup();
  }

  /**
   * Clear all cached images
   */
  clearAllImages(): void {
    console.log('🧹 [MEMORY] Clearing all cached images');
    for (const [photoPath] of this.imageCache) {
      this.removeImage(photoPath);
    }
  }
}

// Singleton instance
export const memoryManager = new MemoryManager();

// Auto-start monitoring when module loads
memoryManager.startMonitoring();

// Export types
export type { MemoryStats, MemoryConfig };