import React, { useState, useEffect } from 'react';
import { AlertTriangle, Activity, CheckCircle, XCircle } from 'lucide-react';
import { getDevModeConfig, getStabilityRecommendations } from '../config/devMode';

interface StabilityMetrics {
  memoryUsage: number;
  renderCount: number;
  errorCount: number;
  lastError: string | null;
  uptime: number;
}

export const DevModeStabilityMonitor: React.FC = () => {
  const [metrics, setMetrics] = useState<StabilityMetrics>({
    memoryUsage: 0,
    renderCount: 0,
    errorCount: 0,
    lastError: null,
    uptime: 0,
  });
  const [showRecommendations, setShowRecommendations] = useState(false);
  const [isExpanded, setIsExpanded] = useState(false);

  const devConfig = getDevModeConfig();
  const startTime = React.useRef(Date.now());

  useEffect(() => {
    if (!import.meta.env.DEV || !devConfig.enableMemoryMonitoring) return;

    const updateMetrics = () => {
      const memory = (performance as any).memory;
      const memoryUsage = memory ? Math.round(memory.usedJSHeapSize / 1024 / 1024) : 0;
      const uptime = Math.round((Date.now() - startTime.current) / 1000);

      setMetrics(prev => ({
        ...prev,
        memoryUsage,
        uptime,
        renderCount: prev.renderCount + 1,
      }));

      // Check for memory warnings
      if (memoryUsage > devConfig.memoryWarningThreshold) {
        console.warn(`⚠️ [DEV-STABILITY] High memory usage: ${memoryUsage}MB`);
        if (memoryUsage > devConfig.memoryCleanupThreshold) {
          console.error(`🚨 [DEV-STABILITY] Critical memory usage: ${memoryUsage}MB - Consider refreshing`);
        }
      }
    };

    const interval = setInterval(updateMetrics, devConfig.memoryCheckInterval);
    updateMetrics(); // Initial update

    return () => clearInterval(interval);
  }, [devConfig]);

  // Error boundary integration
  useEffect(() => {
    const handleError = (event: ErrorEvent) => {
      setMetrics(prev => ({
        ...prev,
        errorCount: prev.errorCount + 1,
        lastError: event.message,
      }));
    };

    window.addEventListener('error', handleError);
    return () => window.removeEventListener('error', handleError);
  }, []);

  if (!import.meta.env.DEV) return null;

  const getMemoryStatus = () => {
    if (metrics.memoryUsage > devConfig.memoryCleanupThreshold) return 'critical';
    if (metrics.memoryUsage > devConfig.memoryWarningThreshold) return 'warning';
    return 'good';
  };

  const memoryStatus = getMemoryStatus();
  const recommendations = getStabilityRecommendations();

  return (
    <div className="fixed bottom-4 right-4 z-50">
      {/* Compact indicator */}
      <div 
        className={`flex items-center gap-2 px-3 py-2 rounded-lg cursor-pointer transition-all ${
          memoryStatus === 'critical' ? 'bg-red-900/90 text-red-200' :
          memoryStatus === 'warning' ? 'bg-yellow-900/90 text-yellow-200' :
          'bg-green-900/90 text-green-200'
        } backdrop-blur-sm border ${
          memoryStatus === 'critical' ? 'border-red-600' :
          memoryStatus === 'warning' ? 'border-yellow-600' :
          'border-green-600'
        }`}
        onClick={() => setIsExpanded(!isExpanded)}
      >
        {memoryStatus === 'critical' ? <XCircle className="w-4 h-4" /> :
         memoryStatus === 'warning' ? <AlertTriangle className="w-4 h-4" /> :
         <CheckCircle className="w-4 h-4" />}
        <span className="text-sm font-medium">{metrics.memoryUsage}MB</span>
        <Activity className="w-3 h-3" />
      </div>

      {/* Expanded panel */}
      {isExpanded && (
        <div className="absolute bottom-full right-0 mb-2 bg-gray-900/95 backdrop-blur-sm border border-gray-700 rounded-lg p-4 min-w-[320px] max-w-[400px]">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Dev Mode Stability</h3>
            <button
              onClick={() => setIsExpanded(false)}
              className="text-gray-400 hover:text-white"
            >
              ×
            </button>
          </div>

          {/* Metrics */}
          <div className="space-y-2 mb-4">
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">Memory Usage:</span>
              <span className={
                memoryStatus === 'critical' ? 'text-red-400' :
                memoryStatus === 'warning' ? 'text-yellow-400' :
                'text-green-400'
              }>
                {metrics.memoryUsage}MB / {devConfig.memoryWarningThreshold}MB
              </span>
            </div>
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">Uptime:</span>
              <span className="text-gray-300">{Math.floor(metrics.uptime / 60)}m {metrics.uptime % 60}s</span>
            </div>
            <div className="flex justify-between text-xs">
              <span className="text-gray-400">Errors:</span>
              <span className={metrics.errorCount > 0 ? 'text-red-400' : 'text-green-400'}>
                {metrics.errorCount}
              </span>
            </div>
          </div>

          {/* Memory bar */}
          <div className="mb-4">
            <div className="w-full bg-gray-700 rounded-full h-2">
              <div 
                className={`h-2 rounded-full transition-all duration-300 ${
                  memoryStatus === 'critical' ? 'bg-red-500' :
                  memoryStatus === 'warning' ? 'bg-yellow-500' :
                  'bg-green-500'
                }`}
                style={{ 
                  width: `${Math.min(100, (metrics.memoryUsage / devConfig.memoryWarningThreshold) * 100)}%` 
                }}
              />
            </div>
          </div>

          {/* Last error */}
          {metrics.lastError && (
            <div className="mb-4 p-2 bg-red-900/50 border border-red-600 rounded text-xs">
              <div className="text-red-400 font-medium mb-1">Last Error:</div>
              <div className="text-red-300 truncate">{metrics.lastError}</div>
            </div>
          )}

          {/* Actions */}
          <div className="flex gap-2 mb-3">
            <button
              onClick={() => window.location.reload()}
              className="px-3 py-1 bg-blue-600 hover:bg-blue-700 text-white text-xs rounded transition-colors"
            >
              Refresh App
            </button>
            <button
              onClick={() => setShowRecommendations(!showRecommendations)}
              className="px-3 py-1 bg-gray-600 hover:bg-gray-700 text-white text-xs rounded transition-colors"
            >
              Tips
            </button>
          </div>

          {/* Recommendations */}
          {showRecommendations && (
            <div className="border-t border-gray-700 pt-3">
              <div className="text-xs text-yellow-400 mb-2">Stability Tips:</div>
              <ul className="text-xs text-gray-400 space-y-1 max-h-32 overflow-y-auto">
                {recommendations.map((tip, index) => (
                  <li key={index} className="flex items-start gap-1">
                    <span className="text-yellow-400 mt-0.5">•</span>
                    <span>{tip}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
};