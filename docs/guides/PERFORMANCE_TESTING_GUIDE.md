# Performance Testing Guide

## Quick Start

This guide provides step-by-step instructions for testing the performance of the thumbnail optimization system.

## Prerequisites

- Picasero application built in release mode
- Test photo library with 1,000+ photos (10,000+ recommended for full testing)
- System monitoring tools (Task Manager, Activity Monitor, or htop)
- Browser with DevTools (Chrome/Edge recommended)

## Test Suite Overview

| Test | Duration | Difficulty | Priority |
|------|----------|------------|----------|
| 1. Scrolling Performance | 5 min | Easy | High |
| 2. Thumbnail Generation | 10 min | Easy | High |
| 3. Memory Usage | 15 min | Medium | High |
| 4. Cache Performance | 5 min | Easy | Medium |
| 5. Batch Operations | 10 min | Easy | Medium |
| 6. Large Library Stress Test | 30 min | Hard | Low |

## Test 1: Scrolling Performance (60fps Target)

**Objective:** Verify smooth 60fps scrolling with 10,000+ photos

### Steps

1. **Build in Release Mode**
   ```bash
   npm run tauri build
   ```

2. **Launch Application**
   - Open the built application (not dev mode)
   - Scan a directory with 10,000+ photos

3. **Enable Performance Monitoring**
   - Press F12 to open DevTools
   - Go to Performance tab
   - Click the record button (circle icon)

4. **Perform Scrolling Test**
   - Scroll rapidly through the gallery
   - Scroll up and down multiple times
   - Try different scroll speeds
   - Continue for at least 30 seconds

5. **Stop Recording and Analyze**
   - Click stop button
   - Look at the FPS graph (should be green, near 60fps)
   - Check for red bars (frame drops)
   - Examine the flame chart for long tasks

### Success Criteria

- ✓ FPS stays at or above 55fps during scrolling
- ✓ No visible stuttering or lag
- ✓ Thumbnails load smoothly as you scroll
- ✓ No frame drops lasting more than 100ms

### Common Issues

| Issue | Cause | Solution |
|-------|-------|----------|
| Low FPS (< 30) | Virtual scrolling not working | Check VirtualGalleryGrid is being used |
| Stuttering | Too many thumbnails rendering | Reduce overscanRowCount |
| Slow thumbnail loading | Network/disk I/O | Check cache is working |

## Test 2: Thumbnail Generation Time

**Objective:** Verify average generation time < 50ms per thumbnail

### Steps

1. **Clear Cache**
   - Open Settings (gear icon)
   - Click "Clear Cache"
   - Confirm the action

2. **Open Console**
   - Press F12
   - Go to Console tab

3. **Scan Directory**
   - Click "Change Folder" or "Scan Directory"
   - Select a folder with 100+ photos
   - Wait for scan to complete

4. **Monitor Generation**
   - Watch console for thumbnail generation messages
   - Note the time taken for batch operations
   - Calculate average time per thumbnail

5. **Test Different Photo Types**
   - Standard JPEG: Should be < 50ms
   - Photos with embedded thumbnails: Should be < 20ms
   - RAW files: Should be < 100ms

### Success Criteria

- ✓ Average generation time < 50ms for standard photos
- ✓ Embedded thumbnail extraction < 20ms
- ✓ RAW file processing < 100ms
- ✓ No errors in console

### Measurement Example

```
Batch complete: 100/100 thumbnails in 3.2 seconds
Average: 32ms per thumbnail ✓ PASS
```

## Test 3: Memory Usage

**Objective:** Verify memory usage < 500MB during batch generation

### Steps

1. **Close Other Applications**
   - Close unnecessary programs
   - Free up system memory

2. **Open System Monitor**
   - **Windows:** Task Manager (Ctrl+Shift+Esc) → Performance tab
   - **macOS:** Activity Monitor → Memory tab
   - **Linux:** htop or System Monitor

3. **Record Baseline**
   - Launch Picasero
   - Wait for it to fully load
   - Note the memory usage (e.g., 150MB)

4. **Scan Large Directory**
   - Scan a directory with 1,000+ photos
   - Watch memory usage during thumbnail generation
   - Note the peak memory usage

5. **Calculate Memory Increase**
   - Peak Memory - Baseline = Memory Increase
   - Example: 580MB - 150MB = 430MB ✓ PASS

6. **Check for Memory Leaks**
   - Wait 5 minutes after generation completes
   - Memory should return close to baseline
   - If it stays high, there may be a leak

### Success Criteria

- ✓ Memory increase < 500MB during batch generation
- ✓ Memory returns to near baseline after completion
- ✓ No continuous memory growth over time

### Memory Usage Targets

| Operation | Expected Memory | Max Acceptable |
|-----------|----------------|----------------|
| Idle | 100-200MB | 300MB |
| Scanning | +50-100MB | +150MB |
| Batch Generation | +200-400MB | +500MB |
| After Completion | Return to baseline | +50MB |

## Test 4: Cache Performance

**Objective:** Verify cache lookups < 1ms

### Steps

1. **Ensure Cache is Populated**
   - Scan a directory (thumbnails will be generated)
   - Wait for all thumbnails to complete

2. **Close and Reopen Application**
   - This ensures we're testing cache loading, not generation

3. **Open Console**
   - Press F12 → Console tab

4. **Scroll Through Gallery**
   - Scroll through the entire gallery
   - Thumbnails should appear instantly
   - No loading spinners should be visible

5. **Check Console for Timing**
   - Look for cache lookup messages
   - Average should be < 1ms

### Success Criteria

- ✓ Thumbnails appear instantly when scrolling
- ✓ No loading indicators for cached thumbnails
- ✓ Cache lookup time < 1ms
- ✓ No cache misses for previously generated thumbnails

## Test 5: Batch Operations

**Objective:** Verify batch generation of 100 photos < 5 seconds

### Steps

1. **Prepare Test Set**
   - Create or select a folder with exactly 100 photos
   - Mix of JPEG, PNG, and RAW if possible

2. **Clear Cache**
   - Settings → Clear Cache

3. **Time the Batch Generation**
   - Open Console (F12)
   - Scan the directory
   - Note the start time
   - Wait for "Batch complete" message
   - Note the end time

4. **Calculate Total Time**
   - End Time - Start Time = Total Time
   - Should be < 5 seconds

### Success Criteria

- ✓ 100 photos processed in < 5 seconds
- ✓ No errors during batch processing
- ✓ All thumbnails generated successfully
- ✓ UI remains responsive during generation

### Performance Breakdown

| Photo Type | Expected Time (100 photos) |
|------------|---------------------------|
| JPEG (no embedded) | 3-4 seconds |
| JPEG (with embedded) | 1-2 seconds |
| RAW files | 5-8 seconds |
| Mixed | 3-5 seconds |

## Test 6: Large Library Stress Test

**Objective:** Verify system handles 10,000+ photos without issues

### Steps

1. **Prepare Large Library**
   - Use or create a library with 10,000+ photos
   - Mix of different formats and sizes

2. **Initial Scan**
   - Scan the directory
   - Monitor memory and CPU usage
   - Note any errors or warnings

3. **Scrolling Test**
   - Scroll through the entire library
   - Test rapid scrolling
   - Test slow scrolling
   - Jump to different sections

4. **Cache Test**
   - Close and reopen application
   - Verify cached thumbnails load quickly
   - Check cache size in Settings

5. **Long-Running Test**
   - Leave application open for 30 minutes
   - Periodically scroll and interact
   - Monitor for memory leaks
   - Check for performance degradation

### Success Criteria

- ✓ Application remains responsive with 10,000+ photos
- ✓ Scrolling maintains 60fps
- ✓ Memory usage stays stable over time
- ✓ No crashes or errors
- ✓ Cache size stays under 1GB (or configured limit)

## Automated Performance Tests

### Running Automated Tests

```bash
cd src-tauri
cargo test --release -- --nocapture performance_test
```

### What the Automated Tests Cover

1. **Single Thumbnail Generation** (50 photos)
   - Measures average generation time
   - Target: < 50ms per thumbnail

2. **Cache Lookup Performance** (100 lookups)
   - Measures cache retrieval speed
   - Target: < 1ms per lookup

3. **Batch Generation** (100 photos)
   - Measures batch processing time
   - Target: < 5 seconds total

4. **Large Library Operations** (1000 photos)
   - Simulates scrolling through large library
   - Target: < 1ms per cache lookup at scale

5. **Cache Statistics** (100 iterations)
   - Measures cache stats retrieval speed
   - Target: < 10ms per call

### Interpreting Results

```
✓ PASS Single Thumbnail Generation: 42.3ms avg (50 ops, 2115ms total) - Target: 50.0ms
✓ PASS Cache Lookup: 0.7ms avg (100 ops, 70ms total) - Target: 1.0ms
✓ PASS Batch Generation (100 photos): 45.2ms avg (100 ops, 4520ms total) - Target: 5000.0ms
✓ PASS Large Library Cache Ops (1000 photos x 3): 0.8ms avg (3000 ops, 2400ms total) - Target: 1.0ms
✓ PASS Cache Statistics Retrieval: 5.3ms avg (100 ops, 530ms total) - Target: 10.0ms

Passed: 5/5
✓ All performance tests passed!
```

## Troubleshooting

### Performance Issues

#### Slow Scrolling (< 30fps)

**Possible Causes:**
- Virtual scrolling not enabled
- Too many components rendering
- Heavy re-renders

**Solutions:**
1. Verify VirtualGalleryGrid is being used
2. Check React DevTools Profiler for unnecessary renders
3. Ensure PhotoThumbnail components are memoized
4. Reduce overscanRowCount if needed

#### Slow Thumbnail Generation (> 100ms)

**Possible Causes:**
- Large source images
- Slow disk I/O
- CPU bottleneck

**Solutions:**
1. Check if embedded thumbnail extraction is working
2. Verify images aren't excessively large (> 100MB)
3. Test on SSD vs HDD
4. Reduce batch size or parallel operations

#### High Memory Usage (> 500MB)

**Possible Causes:**
- Memory leak in thumbnail generation
- Too many thumbnails in memory
- Large batch size

**Solutions:**
1. Reduce batch size from 20 to 10
2. Reduce parallel operations from 4 to 2
3. Check for memory leaks with profiler
4. Ensure images are released after processing

#### Cache Misses

**Possible Causes:**
- Cache corruption
- File modification time changed
- Cache eviction too aggressive

**Solutions:**
1. Run cache repair: Settings → Repair Cache
2. Check cache size limit in Settings
3. Verify cache directory has write permissions
4. Check disk space availability

## Performance Optimization Checklist

Before declaring performance testing complete, verify:

- [ ] Scrolling maintains 60fps with 10,000+ photos
- [ ] Thumbnail generation averages < 50ms
- [ ] Cache lookups average < 1ms
- [ ] Batch generation of 100 photos < 5 seconds
- [ ] Memory usage stays under 500MB during batch operations
- [ ] No memory leaks over 30-minute session
- [ ] Cache size stays under configured limit
- [ ] No errors in console during normal operation
- [ ] Application remains responsive during background operations
- [ ] Startup time < 2 seconds with cached index

## Reporting Results

Document your test results in `PERFORMANCE_TEST_RESULTS.md`:

1. Fill in test environment details (OS, CPU, RAM, disk type)
2. Record results for each test
3. Note any failures or issues
4. Include screenshots of performance graphs if helpful
5. Suggest optimizations if targets aren't met

## Next Steps

If performance targets are met:
- ✓ Mark task 16 as complete
- ✓ Document results
- ✓ Move to next task

If performance targets are not met:
- Identify bottlenecks using profiling tools
- Implement optimizations from design document
- Re-run tests
- Consider adjusting targets if hardware limitations exist
