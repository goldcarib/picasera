/**
 * Debug utility for conditional logging
 * Only logs in development mode and provides consistent formatting
 */

const isDev = import.meta.env.DEV;

export const debug = {
  /**
   * Performance-related logs
   */
  perf: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`⚡ [PERF] ${message}`, ...args);
    }
  },

  /**
   * General information logs
   */
  info: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`ℹ️ [INFO] ${message}`, ...args);
    }
  },

  /**
   * Success/completion logs
   */
  success: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`✅ [SUCCESS] ${message}`, ...args);
    }
  },

  /**
   * Warning logs (shown in both dev and prod)
   */
  warn: (message: string, ...args: any[]) => {
    console.warn(`⚠️ [WARN] ${message}`, ...args);
  },

  /**
   * Error logs (shown in both dev and prod)
   */
  error: (message: string, ...args: any[]) => {
    console.error(`❌ [ERROR] ${message}`, ...args);
  },

  /**
   * Feature-specific debug logs
   */
  gallery: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`🖼️ [GALLERY] ${message}`, ...args);
    }
  },

  viewer: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`🎬 [VIEWER] ${message}`, ...args);
    }
  },

  cache: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`💾 [CACHE] ${message}`, ...args);
    }
  },

  tags: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`🏷️ [TAGS] ${message}`, ...args);
    }
  },

  fs: (message: string, ...args: any[]) => {
    if (isDev) {
      console.log(`📁 [FS] ${message}`, ...args);
    }
  },

  /**
   * Conditional logging based on feature flags
   */
  feature: (feature: string, message: string, ...args: any[]) => {
    if (isDev) {
      const enabledFeatures = localStorage.getItem('debug-features')?.split(',') || [];
      if (enabledFeatures.includes(feature) || enabledFeatures.includes('all')) {
        console.log(`🔧 [${feature.toUpperCase()}] ${message}`, ...args);
      }
    }
  },
};

/**
 * Performance timing utility
 */
export const timing = {
  start: (label: string): number => {
    if (isDev) {
      const startTime = performance.now();
      console.time(`⏱️ [TIMING] ${label}`);
      return startTime;
    }
    return 0;
  },

  end: (label: string, startTime?: number): void => {
    if (isDev) {
      console.timeEnd(`⏱️ [TIMING] ${label}`);
      if (startTime) {
        const duration = performance.now() - startTime;
        console.log(`⏱️ [TIMING] ${label}: ${duration.toFixed(2)}ms`);
      }
    }
  },
};

/**
 * Memory usage tracking
 */
export const memory = {
  log: (label: string) => {
    if (isDev && 'memory' in performance) {
      const mem = (performance as any).memory;
      const usedMB = Math.round(mem.usedJSHeapSize / 1024 / 1024);
      const totalMB = Math.round(mem.totalJSHeapSize / 1024 / 1024);
      console.log(`🧠 [MEMORY] ${label}: ${usedMB}MB / ${totalMB}MB`);
    }
  },
};