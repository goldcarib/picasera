import React from 'react';
import { ViewerPerformanceMetrics } from '../hooks/useViewerPerformance';
import { Clock, Zap, AlertTriangle, TrendingUp } from 'lucide-react';

interface ViewerPerformanceMonitorProps {
  metrics: ViewerPerformanceMetrics;
  className?: string;
  showDetails?: boolean;
}

export const ViewerPerformanceMonitor: React.FC<ViewerPerformanceMonitorProps> = ({
  metrics,
  className = '',
  showDetails = false,
}) => {
  const getPerformanceColor = (time: number, target: number) => {
    if (time <= target * 0.5) return 'text-green-500';
    if (time <= target) return 'text-yellow-500';
    return 'text-red-500';
  };

  const getPerformanceIcon = (time: number, target: number) => {
    if (time <= target * 0.5) return <Zap className="w-4 h-4 text-green-500" />;
    if (time <= target) return <Clock className="w-4 h-4 text-yellow-500" />;
    return <AlertTriangle className="w-4 h-4 text-red-500" />;
  };

  const getPerformanceGrade = (openTime: number, navTime: number) => {
    const openScore = openTime <= 1000 ? 1 : openTime <= 2000 ? 0.8 : openTime <= 3000 ? 0.6 : 0.4;
    const navScore = navTime <= 500 ? 1 : navTime <= 1000 ? 0.8 : navTime <= 1500 ? 0.6 : 0.4;
    const avgScore = (openScore + navScore) / 2;
    
    if (avgScore >= 0.9) return 'A';
    if (avgScore >= 0.8) return 'B';
    if (avgScore >= 0.7) return 'C';
    if (avgScore >= 0.6) return 'D';
    return 'F';
  };

  const grade = getPerformanceGrade(metrics.averageOpenTime, metrics.navigationTime);

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      {/* Performance icon and opening time */}
      <div className="flex items-center gap-1">
        {getPerformanceIcon(metrics.averageOpenTime, 2000)}
        <span className={`text-sm font-medium ${getPerformanceColor(metrics.averageOpenTime, 2000)}`}>
          {metrics.averageOpenTime > 0 ? `${Math.round(metrics.averageOpenTime)}ms` : '--'}
        </span>
      </div>

      {/* Performance grade */}
      <div className={`text-xs px-1.5 py-0.5 rounded font-medium ${
        grade === 'A' ? 'bg-green-500/20 text-green-400' :
        grade === 'B' ? 'bg-blue-500/20 text-blue-400' :
        grade === 'C' ? 'bg-yellow-500/20 text-yellow-400' :
        'bg-red-500/20 text-red-400'
      }`}>
        {grade}
      </div>

      {/* Detailed stats (when expanded) */}
      {showDetails && (
        <div className="text-xs text-gray-500 ml-2 space-y-1">
          <div>Open: {Math.round(metrics.averageOpenTime)}ms</div>
          <div>Nav: {Math.round(metrics.navigationTime)}ms</div>
          <div>Count: {metrics.openCount}</div>
          <div>Photos: {metrics.totalPhotos}</div>
        </div>
      )}
    </div>
  );
};

/**
 * Viewer Performance Tips Component
 */
interface ViewerPerformanceTipsProps {
  metrics: ViewerPerformanceMetrics;
  onClose: () => void;
}

export const ViewerPerformanceTips: React.FC<ViewerPerformanceTipsProps> = ({
  metrics,
  onClose,
}) => {
  const getTips = () => {
    const tips: string[] = [];
    
    if (metrics.averageOpenTime > 3000) {
      tips.push('Viewer opening is slow - check thumbnail cache performance');
      tips.push('Consider reducing image preloading distance');
    }
    
    if (metrics.navigationTime > 1500) {
      tips.push('Photo navigation is slow - verify fast image loading is working');
      tips.push('Check if images are being preloaded properly');
    }
    
    if (metrics.totalPhotos > 10000 && metrics.averageOpenTime > 2000) {
      tips.push('Large library detected - consider optimizing thumbnail generation');
    }
    
    if (!metrics.isOptimal) {
      tips.push('Performance is below target - check system resources');
    }

    if (tips.length === 0) {
      tips.push('Viewer performance is optimal!');
      tips.push('Opening and navigation times are within targets');
    }
    
    return tips;
  };

  const tips = getTips();

  return (
    <div className="fixed top-4 right-4 z-50 bg-gray-900/95 backdrop-blur-sm border border-gray-700 rounded-lg p-4 max-w-sm">
      <div className="flex items-start gap-3">
        <TrendingUp className="w-5 h-5 text-blue-500 flex-shrink-0 mt-0.5" />
        <div className="flex-1">
          <h3 className="text-sm font-medium text-white mb-2">Viewer Performance</h3>
          <div className="space-y-2">
            <div className="text-xs text-gray-400">
              Open: {Math.round(metrics.averageOpenTime)}ms • Nav: {Math.round(metrics.navigationTime)}ms
            </div>
            <ul className="text-xs text-gray-300 space-y-1">
              {tips.map((tip, index) => (
                <li key={index} className="flex items-start gap-1">
                  <span className="text-blue-400 mt-0.5">•</span>
                  <span>{tip}</span>
                </li>
              ))}
            </ul>
          </div>
          <button
            onClick={onClose}
            className="mt-3 px-3 py-1 bg-gray-700 hover:bg-gray-600 text-white text-xs rounded transition-colors"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
};