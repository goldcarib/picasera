import React, { useState, useEffect } from 'react';
import { Activity, Eye, EyeOff } from 'lucide-react';

interface SimplePerfMonitorProps {
  label: string;
  showDetails?: boolean;
}

/**
 * Lightweight performance monitor that shows basic metrics
 * without causing performance overhead
 */
export const SimplePerfMonitor: React.FC<SimplePerfMonitorProps> = ({ 
  label, 
  showDetails = false 
}) => {
  const [isVisible, setIsVisible] = useState(showDetails);
  const [memoryUsage, setMemoryUsage] = useState<number | null>(null);

  useEffect(() => {
    if (!import.meta.env.DEV || !isVisible) return;

    const updateMemory = () => {
      if ('memory' in performance) {
        const memory = (performance as any).memory;
        if (memory) {
          setMemoryUsage(Math.round(memory.usedJSHeapSize / 1024 / 1024));
        }
      }
    };

    updateMemory();
    const interval = setInterval(updateMemory, 2000); // Update every 2 seconds

    return () => clearInterval(interval);
  }, [isVisible]);

  if (!import.meta.env.DEV) return null;

  return (
    <div className="flex items-center gap-2 text-xs text-gray-400">
      <button
        onClick={() => setIsVisible(!isVisible)}
        className="p-1 hover:bg-gray-700 rounded transition-colors"
        title={`${isVisible ? 'Hide' : 'Show'} ${label} metrics`}
      >
        {isVisible ? <EyeOff className="w-3 h-3" /> : <Eye className="w-3 h-3" />}
      </button>
      
      {isVisible && (
        <div className="flex items-center gap-2">
          <Activity className="w-3 h-3" />
          <span>{label}</span>
          {memoryUsage && (
            <span className={memoryUsage > 200 ? 'text-yellow-400' : 'text-green-400'}>
              {memoryUsage}MB
            </span>
          )}
        </div>
      )}
    </div>
  );
};