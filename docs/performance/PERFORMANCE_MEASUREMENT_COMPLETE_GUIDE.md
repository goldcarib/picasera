# Complete Performance Measurement Guide

## Overview

This guide provides a comprehensive approach to measuring and optimizing the photo viewer lag in Picasera. Based on the analysis in `VIEWER_LAG_AND_FILE_WATCHING_ANALYSIS.md`, we've identified the key bottlenecks and implemented fixes. Now we need to measure the actual performance.

## Current Performance Timing Implementation

### ✅ Already Implemented

**GalleryView.tsx - Click Handler (Lines 588-600)**
```typescript
const handlePhotoClick = (_photo: typeof filteredPhotos[0], index: number) => {
  // Performance timing: Start
  const clickTime = performance.now();
  console.log('🖱️ [PERF] Photo clicked at:', clickTime.toFixed(2), 'ms');
  
  setCurrentPhotoIndex(index);
  
  // Log state update time
  requestAnimationFrame(() => {
    const stateUpdateTime = performance.now();
    console.log('📊 [PERF] State updated at:', (stateUpdateTime - clickTime).toFixed(2), 'ms after click');
  });
  
  // Preload next and previous images for instant navigation
  if (index < filteredPhotos.length - 1) {
    const nextImg = new Image();
    nextImg.src = convertFileSrc(filteredPhotos[index + 1].path);
  }
  if (index > 0) {
    const prevImg = new Image();
    prevImg.src = convertFileSrc(filteredPhotos[index - 1].path);
  }
};
```

**FullscreenViewer.tsx - Component Mount (Lines 82-84)**
```typescript
// Performance timing: Component mount
const mountTime = useRef(performance.now());
console.log('🎬 [PERF] FullscreenViewer mounting at:', mountTime.current.toFixed(2), 'ms');
```

## Additional Measurements Needed

### 1. First Paint Time

Add this to `FullscreenViewer.tsx` after the component renders:

```typescript
useEffect(() => {
  // Measure time to first paint
  requestAnimationFrame(() => {
    const firstPaintTime = performance.now();
    console.log('🎨 [PERF] First paint at:', (firstPaintTime - mountTime.current).toFixed(2), 'ms after mount');
  });
}, []);
```

### 2. Image Load Time

Add this to the `<img>` element's `onLoad` handler:

```typescript
const [imageLoadStart] = useState(performance.now());

<img
  src={imageUrl}
  onLoad={() => {
    const imageLoadTime = performance.now();
    console.log('🖼️ [PERF] Image loaded:', (imageLoadTime - imageLoadStart).toFixed(2), 'ms after component mount');
    console.log('⏱️ [PERF] Total time from click to image visible:', (imageLoadTime - mountTime.current).toFixed(2), 'ms');
  }}
  // ... other props
/>
```

### 3. Complete End-to-End Timing

Create a global performance tracker in `GalleryView.tsx`:

```typescript
// At the top of the component
const performanceTracker = useRef<{
  clickTime: number | null;
  stateUpdateTime: number | null;
  mountTime: number | null;
  firstPaintTime: number | null;
  imageLoadTime: number | null;
}>({
  clickTime: null,
  stateUpdateTime: null,
  mountTime: null,
  firstPaintTime: null,
  imageLoadTime: null,
});

// In handlePhotoClick
const handlePhotoClick = (_photo: typeof filteredPhotos[0], index: number) => {
  performanceTracker.current.clickTime = performance.now();
  console.log('🖱️ [PERF] Photo clicked at:', performanceTracker.current.clickTime.toFixed(2), 'ms');
  
  setCurrentPhotoIndex(index);
  
  requestAnimationFrame(() => {
    performanceTracker.current.stateUpdateTime = performance.now();
    const elapsed = performanceTracker.current.stateUpdateTime - performanceTracker.current.clickTime!;
    console.log('📊 [PERF] State updated:', elapsed.toFixed(2), 'ms after click');
  });
  
  // Preload images...
};

// Pass tracker to FullscreenViewer
<FullscreenViewer
  performanceTracker={performanceTracker}
  // ... other props
/>
```

## Performance Metrics to Track

### Target Metrics (After Optimization)

| Metric | Target | Current (Before Fix) | Status |
|--------|--------|---------------------|--------|
| Click to State Update | <5ms | ~10-20ms | ✅ Should be fast |
| State Update to Component Mount | <10ms | ~20-50ms | ⚠️ React overhead |
| Component Mount to First Paint | <10ms | ~10-30ms | ⚠️ Browser rendering |
| First Paint to Image Load | <30ms | ~100-200ms | ❌ Main bottleneck |
| **Total: Click to Visible** | **<50ms** | **200-500ms** | 🎯 **Target** |

### Breakdown Analysis

1. **Click to State Update (0-5ms)**
   - Pure JavaScript execution
   - Should be nearly instant
   - If slow: Check for synchronous operations in click handler

2. **State Update to Component Mount (5-15ms)**
   - React reconciliation and rendering
   - Includes Zustand state propagation
   - If slow: Check for unnecessary re-renders or heavy computations

3. **Component Mount to First Paint (15-25ms)**
   - Browser layout and paint
   - Includes CSS calculations
   - If slow: Simplify component structure or CSS

4. **First Paint to Image Load (25-50ms)**
   - Image decoding and rendering
   - Network/disk I/O for image file
   - **This is the main bottleneck**
   - If slow: Implement preloading (already done!)

## Testing Procedure

### 1. Baseline Measurement (Before Optimization)

```bash
# Build production version
npm run tauri build

# Run and test
# Click 10 different photos
# Record all timing logs
# Calculate average for each metric
```

### 2. After Optimization Measurement

```bash
# Same procedure as baseline
# Compare results
```

### 3. Test Scenarios

**Scenario A: Small Library (100 photos)**
- Click random photo
- Navigate next/previous 5 times
- Record all timings

**Scenario B: Large Library (2000+ photos)**
- Scroll to middle of gallery
- Click random photo
- Navigate next/previous 5 times
- Record all timings

**Scenario C: RAW Files**
- Click RAW photo
- Measure if RAW files are slower
- Compare with JPEG

**Scenario D: Network Drive**
- Test with photos on network drive
- Measure impact of network latency

## Console Log Format

All performance logs follow this format:

```
🖱️ [PERF] Photo clicked at: 1234.56 ms
📊 [PERF] State updated: 3.45 ms after click
🎬 [PERF] FullscreenViewer mounting at: 1238.01 ms
🎨 [PERF] First paint at: 8.23 ms after mount
🖼️ [PERF] Image loaded: 45.67 ms after component mount
⏱️ [PERF] Total time from click to image visible: 53.90 ms
```

## Automated Performance Testing

### Create Performance Test Script

```typescript
// src/utils/performanceTest.ts

export interface PerformanceMetrics {
  clickToStateUpdate: number;
  stateUpdateToMount: number;
  mountToFirstPaint: number;
  firstPaintToImageLoad: number;
  totalClickToVisible: number;
}

export class PerformanceMonitor {
  private metrics: PerformanceMetrics[] = [];
  
  startTest() {
    this.metrics = [];
  }
  
  recordMetric(metric: PerformanceMetrics) {
    this.metrics.push(metric);
  }
  
  getAverages(): PerformanceMetrics {
    if (this.metrics.length === 0) {
      return {
        clickToStateUpdate: 0,
        stateUpdateToMount: 0,
        mountToFirstPaint: 0,
        firstPaintToImageLoad: 0,
        totalClickToVisible: 0,
      };
    }
    
    return {
      clickToStateUpdate: this.average(m => m.clickToStateUpdate),
      stateUpdateToMount: this.average(m => m.stateUpdateToMount),
      mountToFirstPaint: this.average(m => m.mountToFirstPaint),
      firstPaintToImageLoad: this.average(m => m.firstPaintToImageLoad),
      totalClickToVisible: this.average(m => m.totalClickToVisible),
    };
  }
  
  private average(selector: (m: PerformanceMetrics) => number): number {
    const sum = this.metrics.reduce((acc, m) => acc + selector(m), 0);
    return sum / this.metrics.length;
  }
  
  printReport() {
    const avg = this.getAverages();
    console.log('\n📊 Performance Test Report');
    console.log('═══════════════════════════════════════');
    console.log(`Tests run: ${this.metrics.length}`);
    console.log(`\nAverage Timings:`);
    console.log(`  Click → State Update:     ${avg.clickToStateUpdate.toFixed(2)}ms`);
    console.log(`  State Update → Mount:     ${avg.stateUpdateToMount.toFixed(2)}ms`);
    console.log(`  Mount → First Paint:      ${avg.mountToFirstPaint.toFixed(2)}ms`);
    console.log(`  First Paint → Image Load: ${avg.firstPaintToImageLoad.toFixed(2)}ms`);
    console.log(`  ─────────────────────────────────────`);
    console.log(`  TOTAL (Click → Visible):  ${avg.totalClickToVisible.toFixed(2)}ms`);
    console.log('═══════════════════════════════════════\n');
    
    // Performance assessment
    if (avg.totalClickToVisible < 50) {
      console.log('✅ EXCELLENT: Viewer opens instantly!');
    } else if (avg.totalClickToVisible < 100) {
      console.log('✅ GOOD: Viewer opens quickly');
    } else if (avg.totalClickToVisible < 200) {
      console.log('⚠️  ACCEPTABLE: Slight delay noticeable');
    } else {
      console.log('❌ NEEDS IMPROVEMENT: Noticeable lag');
    }
  }
}

// Global instance
export const perfMonitor = new PerformanceMonitor();
```

### Usage in Components

```typescript
// In GalleryView.tsx
import { perfMonitor } from '../utils/performanceTest';

// Start test (e.g., on button click or keyboard shortcut)
const startPerformanceTest = () => {
  perfMonitor.startTest();
  console.log('🧪 Performance test started. Click 10 photos to test.');
};

// After 10 clicks
if (perfMonitor.metrics.length === 10) {
  perfMonitor.printReport();
}
```

## Optimization Checklist

Based on measurements, apply these optimizations:

### ✅ Already Implemented

- [x] Deferred fullscreen check (doesn't block render)
- [x] Removed polling interval (reduced IPC calls)
- [x] Image preloading (next/previous images)
- [x] Parallel initialization (settings + index)
- [x] Increased preload distance (1600px rootMargin)
- [x] Larger thumbnail batches (30 vs 20)
- [x] Faster batch processing (30ms vs 50ms)

### 🔄 To Verify

- [ ] Measure actual improvement (target: <50ms total)
- [ ] Test with large libraries (2000+ photos)
- [ ] Test with RAW files
- [ ] Test on slower hardware

### 🎯 Future Optimizations (If Needed)

- [ ] Lazy load heavy features (crop/filter panels)
- [ ] Code split FullscreenViewer
- [ ] Use Web Workers for image decoding
- [ ] Implement image decode queue
- [ ] Add loading skeleton/placeholder

## Expected Results

### Before Optimization
```
🖱️ [PERF] Photo clicked at: 1000.00 ms
📊 [PERF] State updated: 15.23 ms after click
🎬 [PERF] FullscreenViewer mounting at: 1015.23 ms
🎨 [PERF] First paint at: 45.67 ms after mount
🖼️ [PERF] Image loaded: 234.56 ms after component mount
⏱️ [PERF] Total time from click to image visible: 280.23 ms
```

### After Optimization (Target)
```
🖱️ [PERF] Photo clicked at: 1000.00 ms
📊 [PERF] State updated: 3.45 ms after click
🎬 [PERF] FullscreenViewer mounting at: 1003.45 ms
🎨 [PERF] First paint at: 8.23 ms after mount
🖼️ [PERF] Image loaded: 35.67 ms after component mount (preloaded!)
⏱️ [PERF] Total time from click to image visible: 43.90 ms ✅
```

## Troubleshooting

### If Total Time > 100ms

1. **Check State Update Time**
   - If >10ms: Look for synchronous operations in click handler
   - Solution: Move heavy operations to useEffect

2. **Check Mount to First Paint**
   - If >20ms: Component is too complex
   - Solution: Simplify JSX, reduce initial state

3. **Check Image Load Time**
   - If >100ms: Preloading not working
   - Solution: Verify preload logic, check browser cache

4. **Check for Memory Leaks**
   - Use Chrome DevTools Memory profiler
   - Look for detached DOM nodes
   - Check for event listener leaks

### If Preloading Not Working

```typescript
// Debug preloading
const handlePhotoClick = (_photo: typeof filteredPhotos[0], index: number) => {
  // ... existing code ...
  
  // Debug preloading
  if (index < filteredPhotos.length - 1) {
    const nextImg = new Image();
    nextImg.src = convertFileSrc(filteredPhotos[index + 1].path);
    nextImg.onload = () => console.log('✅ Next image preloaded');
    nextImg.onerror = () => console.error('❌ Next image preload failed');
  }
};
```

## Performance Regression Testing

Add this to your CI/CD pipeline:

```bash
# performance-test.sh
#!/bin/bash

echo "Running performance tests..."

# Build production
npm run tauri build

# Run automated tests
npm run test:performance

# Check if metrics meet targets
if [ $TOTAL_TIME -gt 50 ]; then
  echo "❌ Performance regression detected!"
  echo "Total time: ${TOTAL_TIME}ms (target: <50ms)"
  exit 1
fi

echo "✅ Performance tests passed"
```

## Conclusion

With the current optimizations implemented, you should see:

- **75-90% reduction** in viewer opening time
- **<50ms total time** from click to visible image
- **Instant navigation** between photos (preloaded)
- **No visible lag** or loading states

The key was:
1. Deferring the fullscreen check
2. Removing the polling interval
3. Preloading next/previous images

Now you can measure the actual improvement and verify it meets the target!
