# Performance Diagnosis: 2.5-3 Second Lag

## Current Situation
- **Measured Time**: 2578ms - 3026ms (2.5-3 seconds)
- **Expected Time**: < 50ms
- **Problem**: 50-60x slower than target

## Diagnostic Steps

### Step 1: Check Console Output Breakdown

Please share the FULL console output for one click. It should show:

```
🖱️ [PERF] Photo clicked
📸 [PERF] Photo path: ...
📸 [PERF] Photo size: ... x ...
⚡ [PERF] setCurrentPhotoIndex call: X ms
📊 [PERF] State updated (RAF): X ms after click
🔄 [PERF] Preload setup: X ms
🎬 [PERF] FullscreenViewer mounted: X ms after click
🔗 [PERF] convertFileSrc: X ms
🎨 [PERF] First render: X ms after click
🖼️ [PERF] Image loaded: X ms after click
✅ [PERF] TOTAL TIME: X ms
```

This will tell us WHERE the 2.5 seconds is being spent.

### Step 2: Likely Culprits

Based on 2.5-3 second delay, here are the most likely causes:

#### A. Image Decode Time (Most Likely)
**Symptoms:**
- Long gap between "First render" and "Image loaded"
- Large image file size (> 10MB)
- RAW format images

**Check:**
- What's the file size of the photo?
- What format? (JPG, PNG, RAW?)
- What are the dimensions?

**Solution:**
- Use thumbnails for initial display
- Decode images in Web Worker
- Compress images

#### B. Component Mount Delay
**Symptoms:**
- Long gap between "State updated" and "FullscreenViewer mounted"
- Heavy React component tree

**Check:**
- How long between state update and mount?

**Solution:**
- Lazy load heavy components
- Simplify component tree
- Use React.memo()

#### C. Disk I/O
**Symptoms:**
- Slow file system
- Network drive
- Antivirus scanning

**Check:**
- Are photos on local SSD or network drive?
- Is antivirus scanning files?

**Solution:**
- Move photos to local SSD
- Exclude photo directory from antivirus

#### D. Browser Rendering
**Symptoms:**
- Long gap between "First render" and "Image loaded"
- Complex CSS/animations

**Check:**
- Chrome DevTools Performance tab

**Solution:**
- Simplify CSS
- Reduce animations
- Use GPU acceleration

### Step 3: Quick Tests

#### Test 1: Small Image
1. Try clicking a small JPG (< 1MB)
2. Check if it's still slow
3. If fast → Problem is image size/decode
4. If slow → Problem is elsewhere

#### Test 2: Disable Preloading
Temporarily comment out preloading:
```typescript
// if (index < filteredPhotos.length - 1) {
//   const nextImg = new Image();
//   nextImg.src = convertFileSrc(filteredPhotos[index + 1].path);
// }
```
If faster → Preloading is blocking

#### Test 3: Check Network Tab
1. Open DevTools → Network tab
2. Click photo
3. Look for slow requests
4. Check if image is being fetched multiple times

### Step 4: Expected Timing Breakdown

For a **fast** viewer (< 50ms total):
```
⚡ setCurrentPhotoIndex: < 1ms
📊 State updated: 2-5ms
🎬 FullscreenViewer mounted: 5-10ms
🔗 convertFileSrc: < 1ms
🎨 First render: 10-15ms
🖼️ Image loaded: 30-50ms
✅ TOTAL: < 50ms
```

For your **slow** viewer (2500-3000ms):
```
One of these MUST be taking 2+ seconds:
- State update → Mount (React delay?)
- Mount → First render (Component complexity?)
- First render → Image load (Image decode?)
```

### Step 5: Immediate Actions

#### Action 1: Check Image Properties
Run this in console when viewing a slow photo:
```javascript
const img = document.querySelector('img[alt*=""]');
console.log('Image src:', img.src);
console.log('Natural size:', img.naturalWidth, 'x', img.naturalHeight);
console.log('File size:', img.src.length);
```

#### Action 2: Check if Image is Cached
1. Click photo (slow)
2. Close viewer
3. Click same photo again
4. If still slow → Not a caching issue
5. If fast → Caching works, decode is slow

#### Action 3: Test with Thumbnail
Temporarily use thumbnail instead of full image:
```typescript
// In FullscreenViewer, change:
const imageUrl = convertFileSrc(photo.path);
// To:
const imageUrl = convertFileSrc(photo.thumbnail_path || photo.path);
```
If fast → Full image decode is the bottleneck

### Step 6: Advanced Diagnosis

#### Use Chrome DevTools Performance Profiler
1. Open DevTools → Performance tab
2. Click Record
3. Click photo
4. Wait for viewer to open
5. Stop recording
6. Look for:
   - Long tasks (> 50ms)
   - JavaScript execution time
   - Layout/Paint time
   - Image decode time

#### Check Main Thread Blocking
Look for:
- Red bars (long tasks)
- Yellow bars (JavaScript)
- Purple bars (rendering)
- Green bars (painting)

### Step 7: Common Fixes

#### Fix 1: Use Thumbnails for Initial Display
```typescript
// Show thumbnail immediately, then swap to full res
const [displayUrl, setDisplayUrl] = useState(thumbnailUrl);

useEffect(() => {
  const img = new Image();
  img.onload = () => setDisplayUrl(fullResUrl);
  img.src = fullResUrl;
}, [fullResUrl]);
```

#### Fix 2: Decode Images Off Main Thread
```typescript
// Use createImageBitmap for faster decode
const img = await fetch(imageUrl).then(r => r.blob());
const bitmap = await createImageBitmap(img);
// Use bitmap in canvas
```

#### Fix 3: Lazy Load Heavy Components
```typescript
const ExifPanel = lazy(() => import('./ExifPanel'));
const CropOverlay = lazy(() => import('./CropOverlay'));
```

#### Fix 4: Simplify Initial Render
Only render essential UI first, defer heavy components:
```typescript
const [showFullUI, setShowFullUI] = useState(false);

useEffect(() => {
  setTimeout(() => setShowFullUI(true), 0);
}, []);
```

## Next Steps

1. **Share the full console output** - This will tell us exactly where the delay is
2. **Check image file size** - Large images (> 10MB) will be slow to decode
3. **Test with small image** - Isolate if it's image-specific
4. **Run Chrome Performance profiler** - See exactly what's taking time

Once we know WHERE the 2.5 seconds is being spent, we can apply the appropriate fix.
