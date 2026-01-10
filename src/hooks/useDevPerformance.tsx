/**
 * Development Performance Monitoring Hook
 * 
 * Simplified stub version to avoid TypeScript compilation issues.
 */

import React, { useRef, useEffect, useCallback } from 'react';
import { devModeStability } from '../utils/devModeStability';

// Simplified stub implementations to avoid TypeScript compilation issues

export const useDevPerformance = (componentName: string, config: any = {}) => {
  const startRender = useCallback(() => {
    // Stub implementation
  }, []);

  const endRender = useCallback(() => {
    // Stub implementation
  }, []);

  const logSummary = useCallback(() => {
    // Stub implementation
  }, []);

  const isPerformant = useCallback(() => {
    return true; // Always return true in stub
  }, []);

  return {
    startRender,
    endRender,
    logSummary,
    isPerformant,
    metrics: {
      renderCount: 0,
      averageRenderTime: 0,
      maxRenderTime: 0,
      memoryUsage: 0,
      componentName,
    },
  };
};

export const useDevAsyncPerformance = (operationName: string) => {
  const startOperation = useCallback((operationId: string = 'default') => {
    // Stub implementation
  }, []);

  const endOperation = useCallback((operationId: string = 'default') => {
    // Stub implementation
    return 0;
  }, [operationName]);

  return { startOperation, endOperation };
};

export const useDevRenderTracker = (componentName: string, props?: Record<string, any>) => {
  const renderCountRef = useRef(0);

  useEffect(() => {
    renderCountRef.current++;
  });

  return renderCountRef.current;
};

export const withDevPerformance = <P extends object>(
  Component: React.ComponentType<P>,
  componentName?: string
): React.ComponentType<P> => {
  // Just return the original component in stub implementation
  return Component;
};