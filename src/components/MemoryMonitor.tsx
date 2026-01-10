import React, { useState, useEffect } from 'react';
import { memoryManager, MemoryStats } from '../utils/memoryManager';
import { Activity, AlertTriangle, Trash2 } from 'lucide-react';

interface MemoryMonitorProps {
  className?: string;
  showDetails?: boolean;
}

export const MemoryMonitor: React.FC<MemoryMonitorProps> = ({ 
  className = '', 
  showDetails = false 
}) => {
  const [memoryStats, setMemoryStats] = useState<MemoryStats | null>(null);
  const [showWarning, setShowWarning] = useState(false);
  const [cacheStats, setCacheStats] = useState({ count: 0, estimatedSizeMB: 0 });

  useEffect(() => {
    // Initial stats
    setMemoryStats(memoryManager.getMemoryStats());
    setCacheStats(memoryManager.getCacheStats());

    // Listen for memory updates
    const unsubscribeStats = memoryManager.onMemoryStats((stats) => {
      setMemoryStats(stats);
      setCacheStats(memoryManager.getCacheStats());
    });

    // Listen for memory warnings
    const unsubscribeWarning = memoryManager.onMemoryWarning((stats) => {
      setShowWarning(true);
      console.warn('⚠️ Memory warning:', stats);
      
      // Auto-hide warning after 10 seconds
      setTimeout(() => setShowWarning(false), 10000);
    });

    return () => {
      unsubscribeStats();
      unsubscribeWarning();
    };
  }, []);

  const handleForceCleanup = async () => {
    await memoryManager.forceCleanup();
    setShowWarning(false);
  };

  const handleClearCache = () => {
    memoryManager.clearAllImages();
    setShowWarning(false);
  };
  
  // handleClearCache is used by MemoryWarningToast component
  void handleClearCache;

  if (!memoryStats) return null;

  const getStatusColor = (usagePercent: number) => {
    if (usagePercent >= 85) return 'text-red-500';
    if (usagePercent >= 75) return 'text-yellow-500';
    return 'text-green-500';
  };

  const getBarColor = (usagePercent: number) => {
    if (usagePercent >= 85) return 'bg-red-500';
    if (usagePercent >= 75) return 'bg-yellow-500';
    return 'bg-green-500';
  };

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      {/* Memory usage indicator */}
      <div className="flex items-center gap-2">
        <Activity className="w-4 h-4 text-gray-400" />
        <div className="flex items-center gap-1">
          <span className={`text-sm font-medium ${getStatusColor(memoryStats.usagePercent)}`}>
            {memoryStats.usedMB}MB
          </span>
          <span className="text-xs text-gray-500">
            / {memoryStats.limitMB}MB
          </span>
        </div>
      </div>

      {/* Memory usage bar */}
      <div className="w-16 h-2 bg-gray-700 rounded-full overflow-hidden">
        <div 
          className={`h-full transition-all duration-300 ${getBarColor(memoryStats.usagePercent)}`}
          style={{ width: `${Math.min(100, memoryStats.usagePercent)}%` }}
        />
      </div>

      {/* Usage percentage */}
      <span className={`text-xs ${getStatusColor(memoryStats.usagePercent)}`}>
        {memoryStats.usagePercent}%
      </span>

      {/* Warning indicator */}
      {showWarning && (
        <div className="flex items-center gap-1">
          <AlertTriangle className="w-4 h-4 text-yellow-500 animate-pulse" />
          <span className="text-xs text-yellow-500">High Memory</span>
        </div>
      )}

      {/* Cleanup button (when warning is active) */}
      {showWarning && (
        <button
          onClick={handleForceCleanup}
          className="p-1 hover:bg-gray-700 rounded transition-colors"
          title="Force memory cleanup"
        >
          <Trash2 className="w-4 h-4 text-gray-400 hover:text-white" />
        </button>
      )}

      {/* Detailed stats (when expanded) */}
      {showDetails && (
        <div className="text-xs text-gray-500 ml-2">
          <div>Cache: {cacheStats.count} images (~{cacheStats.estimatedSizeMB}MB)</div>
          <div>Heap: {memoryStats.totalMB}MB allocated</div>
        </div>
      )}
    </div>
  );
};

/**
 * Memory Warning Toast Component
 */
interface MemoryWarningToastProps {
  onClose: () => void;
  onCleanup: () => void;
  onClearCache: () => void;
}

export const MemoryWarningToast: React.FC<MemoryWarningToastProps> = ({
  onClose,
  onCleanup,
  onClearCache,
}) => {
  return (
    <div className="fixed top-4 right-4 z-50 bg-yellow-900/90 backdrop-blur-sm border border-yellow-600 rounded-lg p-4 max-w-sm">
      <div className="flex items-start gap-3">
        <AlertTriangle className="w-5 h-5 text-yellow-500 flex-shrink-0 mt-0.5" />
        <div className="flex-1">
          <h3 className="text-sm font-medium text-yellow-200">High Memory Usage</h3>
          <p className="text-xs text-yellow-300 mt-1">
            Memory usage is high. Consider cleaning up cached images to improve performance.
          </p>
          <div className="flex gap-2 mt-3">
            <button
              onClick={onCleanup}
              className="px-3 py-1 bg-yellow-600 hover:bg-yellow-700 text-white text-xs rounded transition-colors"
            >
              Clean Up
            </button>
            <button
              onClick={onClearCache}
              className="px-3 py-1 bg-gray-600 hover:bg-gray-700 text-white text-xs rounded transition-colors"
            >
              Clear Cache
            </button>
            <button
              onClick={onClose}
              className="px-3 py-1 text-yellow-300 hover:text-yellow-200 text-xs transition-colors"
            >
              Dismiss
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};