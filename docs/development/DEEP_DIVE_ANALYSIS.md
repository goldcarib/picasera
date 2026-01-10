# Deep Dive: Why Image Loading is Catastrophically Slow

## The Evidence

- **First render:** 115ms ✅
- **Image load:** 12,774ms ❌  
- **File size:** 45KB (tiny)
- **Delay:** 12.6 seconds of pure waiting

## Root Cause Analysis

### What's Actually Happening

1. **Component renders immediately** (115ms)
   - React mounts
   - State initializes
   - DOM updates

2. **Image tag gets src attribute**
   - `src={fallbackUrl}` where `fallbackUrl = convertFileSrc(photo.path)`
   - This creates: `https://asset.localhost/C:/Users/.../image.jpg`

3. **Browser makes request to asset protocol**
   - This goes through Tauri's asset protocol handler
   - **THIS IS WHERE THE 12+ SECOND DELAY HAPPENS**

4. **Tauri asset protocol is EXTREMELY slow**
   - Not a file I/O issue (45KB file)
   - Not a network issue (local file)
   - **It's the protocol conversion/handling itself**

### Why Asset Protocol is Slow

The Tauri asset protocol (`https://asset.localhost`) involves:
1. Browser makes HTTP request
2. Tauri intercepts request
3. Tauri validates path
4. Tauri reads file
5. Tauri converts to HTTP response
6. Tauri streams back to browser

**Each step adds latency, and something in this chain is taking 12+ seconds.**

## Why Our "Fast Loading" Didn't Work

### The Fast Command Approach
```typescript
const dataUrl = await invoke('read_image_as_data_url', { path: photo.path });
```

**Problem:** This command is being called, but:
1. It's async (runs in background)
2. Meanwhile, the image tag ALREADY has `src={fallbackUrl}`
3. Browser IMMEDIATELY starts loading via slow asset protocol
4. By the time fast command completes, browser is stuck waiting on asset protocol

**The fallback is blocking the fast path!**

## The Real Solution

We need to **prevent the asset protocol from being used at all** until the fast command completes.

### Option 1: Start with Empty, Show Placeholder
```typescript
const [imageUrl, setImageUrl] = useState<string>(''); // Empty initially
const [isLoading, setIsLoading] = useState(true);

// Show loading spinner while fast command runs
{isLoading && <LoadingSpinner />}
<img src={imageUrl} style={{ display: imageUrl ? 'block' : 'none' }} />
```

**Pros:**
- No slow asset protocol
- Fast command runs unimpeded
- User sees loading state

**Cons:**
- Blank screen initially
- Need loading UI

### Option 2: Use Thumbnail First
```typescript
const thumbnailUrl = convertFileSrc(getThumbnailPath(photo.path));
const [imageUrl, setImageUrl] = useState<string>(thumbnailUrl);

// Thumbnail loads fast (small file)
// Then upgrade to full-res via fast command
```

**Pros:**
- Instant visual feedback (thumbnail)
- Progressive enhancement
- Smooth upgrade to full-res

**Cons:**
- Requires thumbnail system
- Two loads per image

### Option 3: Preload Before Opening Viewer
```typescript
// In gallery, on hover or click:
const dataUrl = await invoke('read_image_as_data_url', { path });
// Cache it
imageCache.set(path, dataUrl);

// Then open viewer with cached URL
<FullscreenViewer imageUrl={imageCache.get(path)} />
```

**Pros:**
- Instant display (already loaded)
- No waiting in viewer
- Best UX

**Cons:**
- Preload overhead
- Cache management
- More complex

### Option 4: Abandon Asset Protocol Entirely
```typescript
// NEVER use convertFileSrc
// ALWAYS use fast command
const [imageUrl, setImageUrl] = useState<string>('');

useEffect(() => {
  invoke('read_image_as_data_url', { path }).then(setImageUrl);
}, [path]);

// Show loading state while empty
{!imageUrl && <LoadingSpinner />}
<img src={imageUrl} />
```

**Pros:**
- Simple
- No slow protocol
- Direct solution

**Cons:**
- Loading state required
- No fallback

## Recommended Solution

**Hybrid Approach: Thumbnail + Fast Command**

```typescript
// 1. Start with thumbnail (instant, small file via asset protocol is OK)
const thumbnailUrl = convertFileSrc(getThumbnailPath(photo.path));
const [imageUrl, setImageUrl] = useState<string>(thumbnailUrl);
const [isUpgrading, setIsUpgrading] = useState(true);

// 2. Immediately start fast command for full-res
useEffect(() => {
  invoke('read_image_as_data_url', { path: photo.path })
    .then(dataUrl => {
      setImageUrl(dataUrl);
      setIsUpgrading(false);
    });
}, [photo.path]);

// 3. User sees thumbnail instantly, then smooth upgrade to full-res
```

**Why This Works:**
- Thumbnail via asset protocol is OK (small file, ~50-100ms)
- Full-res via fast command (bypasses slow protocol)
- User never waits
- Progressive enhancement

## Action Plan

1. **Verify thumbnail system exists**
   - Check if `getThumbnailPath()` or similar exists
   - Thumbnails should be cached

2. **Implement thumbnail-first approach**
   - Start with thumbnail URL
   - Upgrade to full-res via fast command
   - Add smooth transition

3. **Remove asset protocol for full-res**
   - Never use `convertFileSrc` for full-resolution images
   - Only for thumbnails (small, fast)

4. **Add proper loading states**
   - Show thumbnail immediately
   - Indicate when upgrading to full-res
   - Handle errors gracefully

## Why This Will Work

- **Thumbnails are small** (~10-50KB) - asset protocol can handle these
- **Full-res via fast command** - bypasses slow protocol entirely
- **Progressive loading** - user sees something immediately
- **Best of both worlds** - instant feedback + fast full-res

## Next Steps

1. Check if thumbnail system exists
2. Implement thumbnail-first loading
3. Test with 45KB file (should be instant)
4. Measure actual improvement
