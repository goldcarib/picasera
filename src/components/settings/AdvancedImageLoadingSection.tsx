import React, { useState, useEffect } from 'react';
import { Activity, Database, Zap, AlertTriangle, RefreshCw, Trash2 } from 'lucide-react';
import { useImageCache, useImagePreloader } from '../../hooks';
import { ToastType } from '../Toast';

interface AdvancedImageLoadingSectionProps {
  onToast: (message: string, type: ToastType) => void;
}

export const AdvancedImageLoadingSection: React.FC<AdvancedImageLoadingSectionProps> = ({ onToast }) => {
  const { cacheStats, isAvailable, isLoading, formatCacheSize, getCacheUsagePercentage, clearCache, updateCacheStats } = useImageCache();
  const { preloadStatus } = useImagePreloader();
  const [clearing, setClearing] = useState(false);

  useEffect(() => {
    // Update stats every 5 seconds when component is visible
    const interval = setInterval(() => {
      if (isAvailable) {
        updateCacheStats();
      }
    }, 5000);

    return () => clearInterval(interval);
  }, [isAvailable, updateCacheStats]);

  const handleClearAdvancedCache = async () => {
    if (clearing) return;

    try {
      setClearing(true);
      await clearCache();
      onToast('Advanced image cache cleared successfully!', 'success');
    } catch (error) {
      console.error('Failed to clear advanced cache:', error);
      onToast(`Failed to clear advanced cache: ${error instanceof Error ? error.message : 'Unknown error'}`, 'error');
    } finally {
      setClearing(false);
    }
  };

  const handleRefreshStats = async () => {
    try {
      await updateCacheStats();
      onToast('Cache statistics refreshed', 'success');
    } catch (error) {
      console.error('Failed to refresh stats:', error);
      onToast('Failed to refresh statistics', 'error');
    }
  };

  if (!isAvailable) {
    return (
      <div className="text-center py-8">
        <AlertTriangle className="w-12 h-12 text-yellow-500 mx-auto mb-4" />
        <h4 className="text-lg font-medium text-white mb-2">Advanced Image Loading Not Available</h4>
        <p className="text-sm text-gray-400 mb-4">
          The advanced image loading system is not initialized or not supported.
        </p>
        <p className="text-xs text-gray-500">
          This feature provides faster image loading, progressive loading, and intelligent caching.
        </p>
      </div>
    );
  }

  const cacheUsage = getCacheUsagePercentage();
  const isHealthy = cacheUsage.memory < 90 && cacheUsage.disk < 90;

  return (
    <div className="space-y-6">
      {/* System Status */}
      <div>
        <div className="flex items-center justify-between mb-4">
          <h4 className="text-white font-medium flex items-center gap-2">
            {isHealthy ? (
              <Zap className="w-4 h-4 text-green-500" />
            ) : (
              <AlertTriangle className="w-4 h-4 text-yellow-500" />
            )}
            System Status
          </h4>
          <button
            onClick={handleRefreshStats}
            disabled={isLoading}
            className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white disabled:opacity-50"
            title="Refresh statistics"
          >
            <RefreshCw className={`w-4 h-4 ${isLoading ? 'animate-spin' : ''}`} />
          </button>
        </div>
        
        <div className={`p-3 rounded-lg border ${
          isHealthy 
            ? 'bg-green-900/20 border-green-500/30 text-green-400' 
            : 'bg-yellow-900/20 border-yellow-500/30 text-yellow-400'
        }`}>
          <div className="flex items-center gap-2 mb-2">
            {isHealthy ? (
              <Zap className="w-4 h-4" />
            ) : (
              <AlertTriangle className="w-4 h-4" />
            )}
            <span className="font-medium">
              {isHealthy ? 'System Healthy' : 'High Cache Usage'}
            </span>
          </div>
          <p className="text-sm opacity-90">
            {isHealthy 
              ? 'Advanced image loading is operating normally with good performance.'
              : 'Cache usage is high. Consider clearing cache or increasing limits for optimal performance.'
            }
          </p>
        </div>
      </div>

      {/* Cache Statistics */}
      <div>
        <h4 className="text-white font-medium mb-4 flex items-center gap-2">
          <Database className="w-4 h-4" />
          Cache Statistics
        </h4>
        
        <div className="grid grid-cols-2 gap-4 mb-4">
          <div className="bg-gray-700 rounded-lg p-3">
            <div className="text-sm text-gray-400 mb-1">Memory Usage</div>
            <div className="text-lg font-medium text-white">
              {formatCacheSize(cacheStats.memory_usage_mb)}
            </div>
            <div className="text-xs text-gray-500">
              {cacheUsage.memory.toFixed(1)}% of limit
            </div>
            <div className="w-full bg-gray-600 rounded-full h-1.5 mt-2">
              <div 
                className={`h-1.5 rounded-full transition-all ${
                  cacheUsage.memory > 90 ? 'bg-red-500' : 
                  cacheUsage.memory > 75 ? 'bg-yellow-500' : 'bg-green-500'
                }`}
                style={{ width: `${Math.min(cacheUsage.memory, 100)}%` }}
              />
            </div>
          </div>
          
          <div className="bg-gray-700 rounded-lg p-3">
            <div className="text-sm text-gray-400 mb-1">Disk Usage</div>
            <div className="text-lg font-medium text-white">
              {formatCacheSize(cacheStats.disk_usage_mb)}
            </div>
            <div className="text-xs text-gray-500">
              {cacheUsage.disk.toFixed(1)}% of limit
            </div>
            <div className="w-full bg-gray-600 rounded-full h-1.5 mt-2">
              <div 
                className={`h-1.5 rounded-full transition-all ${
                  cacheUsage.disk > 90 ? 'bg-red-500' : 
                  cacheUsage.disk > 75 ? 'bg-yellow-500' : 'bg-green-500'
                }`}
                style={{ width: `${Math.min(cacheUsage.disk, 100)}%` }}
              />
            </div>
          </div>
        </div>

        <div className="grid grid-cols-3 gap-4 text-sm">
          <div className="text-center">
            <div className="text-gray-400">Hit Rate</div>
            <div className="text-white font-medium">
              {(cacheStats.hit_rate * 100).toFixed(1)}%
            </div>
          </div>
          <div className="text-center">
            <div className="text-gray-400">Total Items</div>
            <div className="text-white font-medium">
              {cacheStats.total_items.toLocaleString()}
            </div>
          </div>
          <div className="text-center">
            <div className="text-gray-400">Preload Queue</div>
            <div className="text-white font-medium">
              {cacheStats.preload_queue_size}
            </div>
          </div>
        </div>
      </div>

      {/* Preload Activity */}
      {(preloadStatus.active_tasks > 0 || preloadStatus.queued_tasks > 0) && (
        <div>
          <h4 className="text-white font-medium mb-4 flex items-center gap-2">
            <Activity className="w-4 h-4 text-blue-500 animate-pulse" />
            Preload Activity
          </h4>
          
          <div className="bg-blue-900/20 border border-blue-500/30 rounded-lg p-3">
            <div className="grid grid-cols-2 gap-4 text-sm">
              <div>
                <div className="text-blue-400 mb-1">Active Tasks</div>
                <div className="text-white font-medium">{preloadStatus.active_tasks}</div>
              </div>
              <div>
                <div className="text-blue-400 mb-1">Queued Tasks</div>
                <div className="text-white font-medium">{preloadStatus.queued_tasks}</div>
              </div>
            </div>
            
            {preloadStatus.completed_tasks > 0 && (
              <div className="mt-3 pt-3 border-t border-blue-500/20">
                <div className="flex justify-between text-xs text-blue-300">
                  <span>Completed: {preloadStatus.completed_tasks}</span>
                  <span>Failed: {preloadStatus.failed_tasks}</span>
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Cache Management */}
      <div>
        <h4 className="text-white font-medium mb-4">Cache Management</h4>
        
        <div className="space-y-3">
          <p className="text-sm text-gray-400">
            The advanced image loading system uses intelligent caching to provide faster image loading 
            and smoother navigation. Clear the cache if you're experiencing issues or need to free up disk space.
          </p>
          
          <button
            onClick={handleClearAdvancedCache}
            disabled={clearing}
            className="w-full flex items-center justify-center gap-2 bg-red-600 hover:bg-red-700 disabled:bg-gray-700 disabled:cursor-not-allowed text-white px-4 py-2 rounded-lg transition-colors"
          >
            <Trash2 className="w-4 h-4" />
            {clearing ? 'Clearing Advanced Cache...' : 'Clear Advanced Cache'}
          </button>
          
          <p className="text-xs text-gray-500">
            This will clear the advanced image cache but preserve the regular thumbnail cache. 
            Images will be re-cached as needed during normal usage.
          </p>
        </div>
      </div>
    </div>
  );
};