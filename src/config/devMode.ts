/**
 * Development Mode Configuration
 * 
 * Centralized configuration for development mode features and stability settings.
 * This helps prevent the memory leaks and performance issues that were occurring
 * with the advanced image loading system and performance monitoring.
 */

export interface DevModeConfig {
  // Memory Management
  enableMemoryMonitoring: boolean;
  memoryWarningThreshold: number; // MB
  memoryCleanupThreshold: number; // MB
  memoryCheckInterval: number; // ms

  // Performance Monitoring
  enablePerformanceMonitoring: boolean;
  performanceLogThreshold: number; // ms
  performanceSampleRate: number; // 1 = all renders, 5 = every 5th render

  // Feature Toggles
  enableAdvancedImageLoading: boolean;
  enableBackgroundThumbnailGeneration: boolean;
  enableFullPerformanceMonitoring: boolean;
  enableViewerPerformanceTracking: boolean;

  // Resource Limits
  maxConcurrentImageLoads: number;
  maxPreloadedImages: number;
  maxCachedThumbnails: number;

  // Debugging
  enableVerboseLogging: boolean;
  enableComponentLifecycleLogging: boolean;
  enableEventListenerTracking: boolean;
}

const DEVELOPMENT_CONFIG: DevModeConfig = {
  // Memory Management - Conservative settings for stability
  enableMemoryMonitoring: true,
  memoryWarningThreshold: 500, // 500MB warning
  memoryCleanupThreshold: 800, // 800MB cleanup
  memoryCheckInterval: 30000, // 30 seconds

  // Performance Monitoring - Lightweight only
  enablePerformanceMonitoring: true,
  performanceLogThreshold: 16, // Log renders > 16ms
  performanceSampleRate: 5, // Sample every 5th render

  // Feature Toggles - Disable problematic features
  enableAdvancedImageLoading: false, // DISABLED: Was consuming 1.6GB+ memory
  enableBackgroundThumbnailGeneration: false, // DISABLED: Competes with viewer for I/O
  enableFullPerformanceMonitoring: false, // DISABLED: Was causing slowdowns
  enableViewerPerformanceTracking: false, // DISABLED: Was causing severe slowdown

  // Resource Limits - Conservative for stability
  maxConcurrentImageLoads: 3, // Reduced from default
  maxPreloadedImages: 5, // Reduced from default
  maxCachedThumbnails: 100, // Reduced from default

  // Debugging - Minimal logging
  enableVerboseLogging: false,
  enableComponentLifecycleLogging: true,
  enableEventListenerTracking: true,
};

const PRODUCTION_CONFIG: DevModeConfig = {
  // Memory Management - Less aggressive in production
  enableMemoryMonitoring: false,
  memoryWarningThreshold: 1024, // 1GB warning
  memoryCleanupThreshold: 1536, // 1.5GB cleanup
  memoryCheckInterval: 60000, // 1 minute

  // Performance Monitoring - Disabled in production
  enablePerformanceMonitoring: false,
  performanceLogThreshold: 50,
  performanceSampleRate: 10,

  // Feature Toggles - More features enabled in production
  enableAdvancedImageLoading: false, // Still disabled until memory issues resolved
  enableBackgroundThumbnailGeneration: true,
  enableFullPerformanceMonitoring: false,
  enableViewerPerformanceTracking: false,

  // Resource Limits - Higher limits in production
  maxConcurrentImageLoads: 6,
  maxPreloadedImages: 10,
  maxCachedThumbnails: 500,

  // Debugging - Disabled in production
  enableVerboseLogging: false,
  enableComponentLifecycleLogging: false,
  enableEventListenerTracking: false,
};

/**
 * Get the appropriate configuration based on environment
 */
export const getDevModeConfig = (): DevModeConfig => {
  return import.meta.env.DEV ? DEVELOPMENT_CONFIG : PRODUCTION_CONFIG;
};

/**
 * Check if a feature is enabled in the current environment
 */
export const isFeatureEnabled = (feature: keyof DevModeConfig): boolean => {
  const config = getDevModeConfig();
  return Boolean(config[feature]);
};

/**
 * Get a configuration value for the current environment
 */
export const getConfigValue = <K extends keyof DevModeConfig>(key: K): DevModeConfig[K] => {
  const config = getDevModeConfig();
  return config[key];
};

/**
 * Log the current development mode configuration
 */
export const logDevModeConfig = (): void => {
  if (!import.meta.env.DEV) return;

  const config = getDevModeConfig();
  console.log('🔧 [DEV-CONFIG] Development mode configuration:');
  console.table(config);
  
  // Highlight disabled features
  const disabledFeatures = Object.entries(config)
    .filter(([key, value]) => key.startsWith('enable') && !value)
    .map(([key]) => key);
  
  if (disabledFeatures.length > 0) {
    console.log('⚠️ [DEV-CONFIG] Disabled features for stability:');
    disabledFeatures.forEach(feature => {
      console.log(`   • ${feature}`);
    });
  }
};

/**
 * Development mode stability recommendations
 */
export const getStabilityRecommendations = (): string[] => {
  const recommendations = [
    'Keep browser DevTools closed when not debugging to reduce memory overhead',
    'Refresh the page every 30-60 minutes during long development sessions',
    'Monitor memory usage in the browser\'s Task Manager',
    'Use the "Select" mode sparingly with large photo libraries',
    'Close other browser tabs to free up system resources',
    'Consider using a smaller test photo library during development',
  ];

  if (import.meta.env.DEV) {
    recommendations.push('Development mode has reduced memory limits for stability');
    recommendations.push('Advanced image loading is disabled to prevent memory leaks');
    recommendations.push('Background thumbnail generation is disabled to reduce I/O contention');
  }

  return recommendations;
};

// Auto-log configuration in development mode
if (import.meta.env.DEV) {
  // Delay logging to avoid interfering with app startup
  setTimeout(logDevModeConfig, 2000);
}