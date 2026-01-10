import React, { useState, useEffect } from 'react';
import { useImageCache, useImagePreloader } from '../hooks';
import { Activity, Database, Zap, AlertTriangle } from 'lucide-react';

interface AdvancedImageLoadingMonitorProps {
  className?: string;
  showDetails?: boolean;
}

/**
 * Monitor component for the advanced image loading system
 * Shows cache statistics, preload status, and system health
 */
export const AdvancedImageLoadingMonitor: React.FC<AdvancedImageLoadingMonitorProps> = ({
  className = '',
  showDetails = false,
}) => {
  const [isExpanded, setIsExpanded] = useState(false);
  const { cacheStats, isAvailable, formatCacheSize, getCacheUsagePercentage } = useImageCache();
  const { preloadStatus, isPreloading } = useImagePreloader();

  if (!import.meta.env.DEV || !isAvailable) return null;

  const cacheUsage = getCacheUsagePercentage();
  const isHealthy = cacheUsage.memory < 90 && cacheUsage.disk < 90;

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      {/* System status indicator */}
      <div className="flex items-center gap-1">
        {isHealthy ? (
          <Zap className="w-4 h-4 text-green-500" />
        ) : (
          <AlertTriangle className="w-4 h-4 text-yellow-500" />
        )}
        <span className={`text-sm font-medium ${isHealthy ? 'text-green-500' : 'text-yellow-500'}`}>
          AIL
        </span>
      </div>

      {/* Cache usage indicator */}
      <div className="flex items-center gap-1">
        <Database className="w-4 h-4 text-gray-400" />
        <span className="text-xs text-gray-500">
          {formatCacheSize(cacheStats.memory_usage_mb)}
        </span>
      </div>

      {/* Preload activity indicator */}
      {isPreloading && (
        <div className="flex items-center gap-1">
          <Activity className="w-4 h-4 text-blue-500 animate-pulse" />
          <span className="text-xs text-blue-500">
            {preloadStatus.active_tasks}
          </span>
        </div>
      )}

      {/* Toggle details button */}
      {showDetails && (
        <button
          onClick={() => setIsExpanded(!isExpanded)}
          className="p-1 hover:bg-gray-700 rounded transition-colors text-gray-400 hover:text-white"
          title={isExpanded ? 'Hide details' : 'Show details'}
        >
          {isExpanded ? '−' : '+'}
        </button>
      )}

      {/* Expanded details */}
      {isExpanded && (
        <div className="absolute top-full right-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 min-w-[320px] z-50">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Advanced Image Loading</h3>
            <button
              onClick={() => setIsExpanded(false)}
              className="text-gray-400 hover:text-white"
            >
              ×
            </button>
          </div>

          <div className="space-y-3">
            {/* Cache Statistics */}
            <div>
              <h4 className="text-xs font-medium text-gray-300 mb-2">Cache Statistics</h4>
              <div className="text-xs text-gray-400 space-y-1">
                <div className="flex justify-between">
                  <span>Memory:</span>
                  <span>{formatCacheSize(cacheStats.memory_usage_mb)} ({cacheUsage.memory.toFixed(1)}%)</span>
                </div>
                <div className="flex justify-between">
                  <span>Disk:</span>
                  <span>{formatCacheSize(cacheStats.disk_usage_mb)} ({cacheUsage.disk.toFixed(1)}%)</span>
                </div>
                <div className="flex justify-between">
                  <span>Hit Rate:</span>
                  <span>{(cacheStats.hit_rate * 100).toFixed(1)}%</span>
                </div>
                <div className="flex justify-between">
                  <span>Total Items:</span>
                  <span>{cacheStats.total_items}</span>
                </div>
              </div>
            </div>

            {/* Preload Status */}
            <div>
              <h4 className="text-xs font-medium text-gray-300 mb-2">Preload Status</h4>
              <div className="text-xs text-gray-400 space-y-1">
                <div className="flex justify-between">
                  <span>Active:</span>
                  <span>{preloadStatus.active_tasks}</span>
                </div>
                <div className="flex justify-between">
                  <span>Queued:</span>
                  <span>{preloadStatus.queued_tasks}</span>
                </div>
                <div className="flex justify-between">
                  <span>Completed:</span>
                  <span>{preloadStatus.completed_tasks}</span>
                </div>
                <div className="flex justify-between">
                  <span>Failed:</span>
                  <span>{preloadStatus.failed_tasks}</span>
                </div>
              </div>
            </div>

            {/* System Health */}
            <div>
              <h4 className="text-xs font-medium text-gray-300 mb-2">System Health</h4>
              <div className="text-xs space-y-1">
                <div className={`flex items-center gap-2 ${isHealthy ? 'text-green-400' : 'text-yellow-400'}`}>
                  {isHealthy ? (
                    <Zap className="w-3 h-3" />
                  ) : (
                    <AlertTriangle className="w-3 h-3" />
                  )}
                  <span>{isHealthy ? 'System Healthy' : 'High Cache Usage'}</span>
                </div>
                {!isHealthy && (
                  <div className="text-xs text-gray-500 ml-5">
                    Consider clearing cache or increasing limits
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};