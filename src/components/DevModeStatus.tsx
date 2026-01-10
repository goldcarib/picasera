/**
 * Development Mode Status Component
 * 
 * Shows development mode status and stability metrics in the UI.
 * Only visible in development mode.
 */

import React, { useState, useEffect } from 'react';
import { Activity, AlertTriangle, CheckCircle, Settings } from 'lucide-react';
import { devModeStability } from '../utils/devModeStability';
import { getDevModeConfig, getStabilityRecommendations } from '../config/devMode';

interface DevModeStatusProps {
  className?: string;
}

export const DevModeStatus: React.FC<DevModeStatusProps> = ({ className = '' }) => {
  const [isExpanded, setIsExpanded] = useState(false);
  const [metrics, setMetrics] = useState(devModeStability.getMetrics());
  const [showRecommendations, setShowRecommendations] = useState(false);

  // Update metrics periodically
  useEffect(() => {
    if (!import.meta.env.DEV) return;

    const interval = setInterval(() => {
      setMetrics(devModeStability.getMetrics());
    }, 5000);

    return () => clearInterval(interval);
  }, []);

  // Don't render in production
  if (!import.meta.env.DEV) return null;

  const config = getDevModeConfig();
  const recommendations = getStabilityRecommendations();

  // Determine status color based on metrics
  const getStatusColor = () => {
    if (metrics.lastMemoryUsage > config.memoryWarningThreshold) return 'text-red-500';
    if (metrics.componentCount > 50 || metrics.eventListenerCount > 30) return 'text-yellow-500';
    return 'text-green-500';
  };

  const getStatusIcon = () => {
    const color = getStatusColor();
    if (color === 'text-red-500') return <AlertTriangle className="w-4 h-4" />;
    if (color === 'text-yellow-500') return <Activity className="w-4 h-4" />;
    return <CheckCircle className="w-4 h-4" />;
  };

  return (
    <div className={`${className}`}>
      {/* Compact status indicator */}
      <div className="flex items-center gap-2">
        <button
          onClick={() => setIsExpanded(!isExpanded)}
          className={`flex items-center gap-2 px-2 py-1 rounded text-xs font-medium transition-colors ${getStatusColor()} hover:bg-gray-700`}
          title="Development mode status"
        >
          {getStatusIcon()}
          <span>DEV</span>
          <span className="text-gray-400">
            {metrics.lastMemoryUsage}MB
          </span>
        </button>

        <button
          onClick={() => setShowRecommendations(!showRecommendations)}
          className="p-1 text-gray-400 hover:text-white hover:bg-gray-700 rounded transition-colors"
          title="Stability recommendations"
        >
          <Settings className="w-3 h-3" />
        </button>
      </div>

      {/* Expanded metrics panel */}
      {isExpanded && (
        <div className="absolute top-full right-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 min-w-[300px] z-50">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Development Status</h3>
            <button
              onClick={() => setIsExpanded(false)}
              className="text-gray-400 hover:text-white"
            >
              ×
            </button>
          </div>

          <div className="space-y-3">
            {/* Memory Status */}
            <div>
              <div className="flex items-center justify-between text-xs">
                <span className="text-gray-400">Memory Usage</span>
                <span className={getStatusColor()}>
                  {metrics.lastMemoryUsage}MB
                </span>
              </div>
              <div className="w-full bg-gray-700 rounded-full h-1.5 mt-1">
                <div 
                  className={`h-1.5 rounded-full transition-all ${
                    metrics.lastMemoryUsage > config.memoryWarningThreshold 
                      ? 'bg-red-500' 
                      : metrics.lastMemoryUsage > config.memoryWarningThreshold * 0.8
                      ? 'bg-yellow-500'
                      : 'bg-green-500'
                  }`}
                  style={{ 
                    width: `${Math.min(100, (metrics.lastMemoryUsage / config.memoryCleanupThreshold) * 100)}%` 
                  }}
                />
              </div>
            </div>

            {/* Component & Listener Counts */}
            <div className="grid grid-cols-2 gap-3 text-xs">
              <div>
                <span className="text-gray-400 block">Components</span>
                <span className={metrics.componentCount > 50 ? 'text-yellow-500' : 'text-white'}>
                  {metrics.componentCount}
                </span>
              </div>
              <div>
                <span className="text-gray-400 block">Listeners</span>
                <span className={metrics.eventListenerCount > 30 ? 'text-yellow-500' : 'text-white'}>
                  {metrics.eventListenerCount}
                </span>
              </div>
            </div>

            {/* Memory Trend */}
            {metrics.memoryTrend.length > 1 && (
              <div>
                <span className="text-gray-400 text-xs block mb-1">Memory Trend</span>
                <div className="flex items-end gap-1 h-8">
                  {metrics.memoryTrend.map((usage, index) => (
                    <div
                      key={index}
                      className="bg-blue-500 rounded-sm flex-1 min-w-[2px]"
                      style={{ 
                        height: `${Math.max(2, (usage / Math.max(...metrics.memoryTrend)) * 100)}%` 
                      }}
                    />
                  ))}
                </div>
              </div>
            )}

            {/* Configuration Status */}
            <div className="border-t border-gray-700 pt-2">
              <div className="text-xs text-gray-400 mb-1">Configuration</div>
              <div className="text-xs space-y-1">
                <div className="flex justify-between">
                  <span>Advanced Loading</span>
                  <span className="text-red-400">Disabled</span>
                </div>
                <div className="flex justify-between">
                  <span>Background Thumbnails</span>
                  <span className="text-red-400">Disabled</span>
                </div>
                <div className="flex justify-between">
                  <span>Memory Monitoring</span>
                  <span className="text-green-400">Enabled</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Recommendations panel */}
      {showRecommendations && (
        <div className="absolute top-full right-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 max-w-sm z-50">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Stability Tips</h3>
            <button
              onClick={() => setShowRecommendations(false)}
              className="text-gray-400 hover:text-white"
            >
              ×
            </button>
          </div>

          <div className="space-y-2">
            {recommendations.map((tip, index) => (
              <div key={index} className="text-xs text-gray-300 flex items-start gap-2">
                <span className="text-blue-400 mt-0.5 flex-shrink-0">•</span>
                <span>{tip}</span>
              </div>
            ))}
          </div>

          <div className="mt-3 pt-2 border-t border-gray-700">
            <button
              onClick={() => {
                if (confirm('Refresh the page to clear memory and reset the application state?')) {
                  window.location.reload();
                }
              }}
              className="w-full px-3 py-1.5 bg-blue-600 hover:bg-blue-700 text-white text-xs rounded transition-colors"
            >
              Refresh Page
            </button>
          </div>
        </div>
      )}
    </div>
  );
};

/**
 * Development mode warning banner
 */
export const DevModeWarning: React.FC = () => {
  const [isDismissed, setIsDismissed] = useState(() => {
    return localStorage.getItem('dev-mode-warning-dismissed') === 'true';
  });

  const handleDismiss = () => {
    setIsDismissed(true);
    localStorage.setItem('dev-mode-warning-dismissed', 'true');
  };

  if (!import.meta.env.DEV || isDismissed) return null;

  return (
    <div className="bg-yellow-900/50 border-b border-yellow-600/50 px-4 py-2">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2 text-yellow-200">
          <AlertTriangle className="w-4 h-4" />
          <span className="text-sm">
            Development Mode: Advanced features disabled for stability
          </span>
        </div>
        <button
          onClick={handleDismiss}
          className="text-yellow-200 hover:text-white text-sm"
        >
          Dismiss
        </button>
      </div>
    </div>
  );
};