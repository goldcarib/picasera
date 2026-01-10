import React from 'react';
import { Loader2 } from 'lucide-react';

interface LoadingScreenProps {
  message?: string;
  subMessage?: string;
  progress?: {
    current: number;
    total: number;
  };
}

export const LoadingScreen: React.FC<LoadingScreenProps> = ({
  message = 'Loading...',
  subMessage,
  progress
}) => {
  return (
    <div className="flex items-center justify-center min-h-screen bg-gray-900 text-white">
      <div className="text-center max-w-md">
        <Loader2 className="h-12 w-12 animate-spin mx-auto mb-4 text-blue-400" />
        
        <h2 className="text-xl font-medium mb-2">{message}</h2>
        
        {subMessage && (
          <p className="text-sm text-gray-400 mb-4">{subMessage}</p>
        )}
        
        {progress && (
          <div className="w-full bg-gray-700 rounded-full h-2 mb-4">
            <div 
              className="bg-blue-500 h-2 rounded-full transition-all duration-300"
              style={{ 
                width: `${Math.min(100, (progress.current / progress.total) * 100)}%` 
              }}
            />
          </div>
        )}
        
        {progress && (
          <p className="text-xs text-gray-500">
            {progress.current} of {progress.total}
          </p>
        )}
      </div>
    </div>
  );
};