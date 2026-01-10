/**
 * Database Performance Monitoring Utilities
 * 
 * Provides development-mode monitoring for database operations
 * to ensure the connection pooling is working optimally.
 */

interface DatabaseMetrics {
  operationCount: number;
  totalTime: number;
  averageTime: number;
  slowQueries: Array<{ query: string; time: number; timestamp: number }>;
}

class DatabasePerformanceMonitor {
  private metrics: Map<string, DatabaseMetrics> = new Map();
  private readonly SLOW_QUERY_THRESHOLD = 10; // ms

  /**
   * Track a database operation for performance monitoring
   */
  trackOperation<T>(operationName: string, operation: () => Promise<T>): Promise<T> {
    if (!import.meta.env.DEV) {
      return operation();
    }

    const startTime = performance.now();
    
    return operation().then(
      (result) => {
        const duration = performance.now() - startTime;
        this.recordMetric(operationName, duration);
        
        if (duration > this.SLOW_QUERY_THRESHOLD) {
          console.warn(`🐌 [DB-PERF] Slow database operation: ${operationName} took ${duration.toFixed(2)}ms`);
        }
        
        return result;
      },
      (error) => {
        const duration = performance.now() - startTime;
        this.recordMetric(operationName, duration);
        console.error(`❌ [DB-PERF] Database operation failed: ${operationName} (${duration.toFixed(2)}ms)`, error);
        throw error;
      }
    );
  }

  private recordMetric(operationName: string, duration: number) {
    const existing = this.metrics.get(operationName) || {
      operationCount: 0,
      totalTime: 0,
      averageTime: 0,
      slowQueries: [],
    };

    existing.operationCount++;
    existing.totalTime += duration;
    existing.averageTime = existing.totalTime / existing.operationCount;

    if (duration > this.SLOW_QUERY_THRESHOLD) {
      existing.slowQueries.push({
        query: operationName,
        time: duration,
        timestamp: Date.now(),
      });
      
      // Keep only last 10 slow queries
      if (existing.slowQueries.length > 10) {
        existing.slowQueries.shift();
      }
    }

    this.metrics.set(operationName, existing);
  }

  /**
   * Get performance summary for all database operations
   */
  getSummary(): Record<string, DatabaseMetrics> {
    const summary: Record<string, DatabaseMetrics> = {};
    this.metrics.forEach((metrics, operationName) => {
      summary[operationName] = { ...metrics };
    });
    return summary;
  }

  /**
   * Log performance summary to console
   */
  logSummary() {
    if (!import.meta.env.DEV) return;

    console.group('📊 [DB-PERF] Database Performance Summary');
    
    this.metrics.forEach((metrics, operationName) => {
      const status = metrics.averageTime < 1 ? '✅' : metrics.averageTime < 5 ? '⚠️' : '❌';
      console.log(`${status} ${operationName}:`, {
        operations: metrics.operationCount,
        avgTime: `${metrics.averageTime.toFixed(2)}ms`,
        totalTime: `${metrics.totalTime.toFixed(2)}ms`,
        slowQueries: metrics.slowQueries.length,
      });
    });
    
    console.groupEnd();
  }

  /**
   * Clear all metrics (useful for testing)
   */
  clear() {
    this.metrics.clear();
  }
}

export const dbPerformanceMonitor = new DatabasePerformanceMonitor();

/**
 * Hook for monitoring database operations in React components
 */
export const useDbPerformanceMonitor = () => {
  return {
    trackOperation: dbPerformanceMonitor.trackOperation.bind(dbPerformanceMonitor),
    getSummary: dbPerformanceMonitor.getSummary.bind(dbPerformanceMonitor),
    logSummary: dbPerformanceMonitor.logSummary.bind(dbPerformanceMonitor),
  };
};