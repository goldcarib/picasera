import React, { useState } from 'react';
import { Activity, Eye, EyeOff } from 'lucide-react';
import { RenderStats } from '../hooks/useRenderOptimization';

interface RenderPerformanceMonitorProps {
  renderStats?: RenderStats;
  className?: string;
  showDetails?: boolean;
}

export const RenderPerformanceMonitor: React.FC<RenderPerformanceMonitorProps> = ({
  renderStats,
  className = '',
  showDetails = false,
}) => {
  const [isExpanded, setIsExpanded] = useState(false);

  // Use real render stats if provided, otherwise simulate for demo
  const totalRenders = renderStats?.renderCount || 0;
  const renderRate = renderStats?.averageRenderTime 
    ? Math.round(1000 / renderStats.averageRenderTime) 
    : 0;
  const isRenderingFrequently = renderStats?.isRenderingFrequently || false;

  const getPerformanceColor = (rate: number) => {
    if (rate > 15) return 'text-red-500';
    if (rate > 10) return 'text-yellow-500';
    return 'text-green-500';
  };

  const getPerformanceIcon = (rate: number) => {
    if (rate > 15) return '🐌';
    if (rate > 10) return '⚠️';
    return '⚡';
  };

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      {/* Compact display */}
      <div className="flex items-center gap-1">
        <Activity className="w-4 h-4 text-gray-400" />
        <span className={`text-sm font-medium ${getPerformanceColor(renderRate)}`}>
          {totalRenders}r
        </span>
        <span className="text-xs text-gray-500">
          {getPerformanceIcon(renderRate)}
        </span>
      </div>

      {/* Toggle details button */}
      {showDetails && (
        <button
          onClick={() => setIsExpanded(!isExpanded)}
          className="p-1 hover:bg-gray-700 rounded transition-colors text-gray-400 hover:text-white"
          title={isExpanded ? 'Hide render details' : 'Show render details'}
        >
          {isExpanded ? <EyeOff className="w-4 h-4" /> : <Eye className="w-4 h-4" />}
        </button>
      )}

      {/* Expanded details */}
      {isExpanded && (
        <div className="absolute top-full right-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl p-4 min-w-[280px] z-50">
          <div className="flex items-center justify-between mb-3">
            <h3 className="text-sm font-semibold text-white">Render Performance</h3>
            <button
              onClick={() => setIsExpanded(false)}
              className="text-gray-400 hover:text-white"
            >
              ×
            </button>
          </div>

          <div className="space-y-3">
            <div className="text-xs text-gray-400">
              <div>Total Renders: {totalRenders}</div>
              <div>Render Rate: {renderRate}/s</div>
              <div>Avg Render Time: {renderStats?.averageRenderTime?.toFixed(2) || 0}ms</div>
              <div>Status: {isRenderingFrequently ? 'High' : renderRate > 10 ? 'Medium' : 'Optimal'}</div>
            </div>

            {(isRenderingFrequently || renderRate > 15) && (
              <div className="border-t border-gray-700 pt-2">
                <div className="text-xs text-yellow-400 mb-1">Performance Tips:</div>
                <ul className="text-xs text-gray-400 space-y-1">
                  <li>• Check for unnecessary re-renders</li>
                  <li>• Use React.memo() for expensive components</li>
                  <li>• Optimize useCallback dependencies</li>
                </ul>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};