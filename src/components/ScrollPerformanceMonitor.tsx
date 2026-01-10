import React from 'react';
import { ScrollPerformanceMetrics } from '../hooks/useScrollPerformance';
import { Activity, Zap, AlertTriangle } from 'lucide-react';

interface ScrollPerformanceMonitorProps {
  metrics: ScrollPerformanceMetrics;
  className?: string;
  showDetails?: boolean;
}

export const ScrollPerformanceMonitor: React.FC<ScrollPerformanceMonitorProps> = ({
  metrics,
  className = '',
  showDetails = false,
}) => {
  const getPerformanceColor = (fps: number) => {
    if (fps >= 55) return 'text-green-500';
    if (fps >= 45) return 'text-yellow-500';
    return 'text-red-500';
  };

  const getPerformanceIcon = (fps: number, isSmooth: boolean) => {
    if (fps >= 55 && isSmooth) return <Zap className="w-4 h-4 text-green-500" />;
    if (fps >= 45) return <Activity className="w-4 h-4 text-yellow-500" />;
    return <AlertTriangle className="w-4 h-4 text-red-500" />;
  };

  const getPerformanceGrade = () => {
    const fpsRatio = metrics.fps / 60;
    const smoothnessRatio = metrics.isSmooth ? 1 : 0.5;
    const score = (fpsRatio + smoothnessRatio) / 2;
    
    if (score >= 0.9) return 'A';
    if (score >= 0.8) return 'B';
    if (score >= 0.7) return 'C';
    if (score >= 0.6) return 'D';
    return 'F';
  };

  return (
    <div className={`flex items-center gap-2 ${className}`}>
      {/* Performance icon and FPS */}
      <div className="flex items-center gap-1">
        {getPerformanceIcon(metrics.fps, metrics.isSmooth)}
        <span className={`text-sm font-medium ${getPerformanceColor(metrics.fps)}`}>
          {metrics.fps}fps
        </span>
      </div>

      {/* Performance grade */}
      <div className={`text-xs px-1.5 py-0.5 rounded font-medium ${
        getPerformanceGrade() === 'A' ? 'bg-green-500/20 text-green-400' :
        getPerformanceGrade() === 'B' ? 'bg-blue-500/20 text-blue-400' :
        getPerformanceGrade() === 'C' ? 'bg-yellow-500/20 text-yellow-400' :
        'bg-red-500/20 text-red-400'
      }`}>
        {getPerformanceGrade()}
      </div>

      {/* Detailed stats (when expanded) */}
      {showDetails && (
        <div className="text-xs text-gray-500 ml-2 space-y-1">
          <div>Frame: {metrics.averageFrameTime.toFixed(1)}ms</div>
          <div>Dropped: {metrics.droppedFrames}</div>
          <div>Velocity: {metrics.scrollVelocity.toFixed(1)}</div>
          <div>Total: {metrics.totalFrames}</div>
        </div>
      )}
    </div>
  );
};

/**
 * Performance Recommendations Component
 */
interface PerformanceRecommendationsProps {
  metrics: ScrollPerformanceMetrics;
  onClose: () => void;
}

export const PerformanceRecommendations: React.FC<PerformanceRecommendationsProps> = ({
  metrics,
  onClose,
}) => {
  const getPerformanceGrade = () => {
    const fpsRatio = metrics.fps / 60;
    const smoothnessRatio = metrics.isSmooth ? 1 : 0.5;
    const score = (fpsRatio + smoothnessRatio) / 2;
    
    if (score >= 0.9) return 'A';
    if (score >= 0.8) return 'B';
    if (score >= 0.7) return 'C';
    if (score >= 0.6) return 'D';
    return 'F';
  };

  const getRecommendations = () => {
    const recommendations: string[] = [];
    
    if (metrics.fps < 48) {
      recommendations.push('Consider reducing thumbnail quality or size');
      recommendations.push('Try closing other browser tabs to free up resources');
    }
    
    if (metrics.droppedFrames > metrics.totalFrames * 0.2) {
      recommendations.push('High frame drop rate detected - check system resources');
    }
    
    if (!metrics.isSmooth) {
      recommendations.push('Scrolling is not smooth - try reducing browser zoom level');
    }
    
    if (metrics.scrollVelocity > 5) {
      recommendations.push('Fast scrolling detected - thumbnails may load with delay');
    }

    if (recommendations.length === 0) {
      recommendations.push('Scroll performance is good!');
    }
    
    return recommendations;
  };

  const recommendations = getRecommendations();

  return (
    <div className="fixed top-4 right-4 z-50 bg-gray-900/95 backdrop-blur-sm border border-gray-700 rounded-lg p-4 max-w-sm">
      <div className="flex items-start gap-3">
        <Activity className="w-5 h-5 text-blue-500 flex-shrink-0 mt-0.5" />
        <div className="flex-1">
          <h3 className="text-sm font-medium text-white mb-2">Scroll Performance</h3>
          <div className="space-y-2">
            <div className="text-xs text-gray-400">
              {metrics.fps}fps • {metrics.isSmooth ? 'Smooth' : 'Choppy'} • Grade: {getPerformanceGrade()}
            </div>
            <ul className="text-xs text-gray-300 space-y-1">
              {recommendations.map((rec, index) => (
                <li key={index} className="flex items-start gap-1">
                  <span className="text-blue-400 mt-0.5">•</span>
                  <span>{rec}</span>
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