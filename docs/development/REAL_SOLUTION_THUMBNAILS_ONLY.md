# The Real Solution: Use Thumbnails in Viewer

## The Fundamental Problem

We've been trying to load full-resolution images (5-10MB) in the viewer. This is wrong.

**Why it's slow:**
- Full-res files are huge (5-10MB)
- Asset protocol is slow for large files
- Base64 encoding makes files 33% larger
- Reading + encoding 10MB takes seconds

## The Real Solution

**Use thumbnails in the fullscreen viewer, not full-resolution images.**

### Why This Works

1. **Thumbnails are tiny** (~50-200KB vs 5-10MB)
2. **Already cached** (generated during indexing)
3. **Fast to load** (even via asset protocol)
4. **Good enough for viewing** (400x400 or 800x800 is plenty for screen display)

### The Math

**Current approach (full-res):**
- File size: 5-10MB
- Load time: 12+ seconds
- User experience: Terrible

**Thumbnail approach:**
- File size: 50-200KB (50x smaller)
- Load time: 100-500ms
- User experience: Instant

## Implementation

### Simple Change

```typescript
// Instead of:
const imageUrl = convertFileSrc(photo.path);

// Use:
const thumbnailPath = await getThumbnailPath(photo.path);
const imageUrl = convertFileSrc(thumbnailPath);
```

### Why Thumbnails Look Good

- Modern screens are ~1920x1080
- A 1200x800 thumbnail fills the screen perfectly
- Users can't tell the difference
- Only need full-res for:
  - Zooming in (can load on-demand)
  - Editing (load when entering edit mode)
  - Exporting (not viewing)

## What About Zoom?

**Progressive loading:**

1. **Initial view:** Show thumbnail (instant)
2. **User zooms in:** Load full-res on-demand
3. **Cache full-res:** Keep in memory for this session

```typescript
const [imageUrl, setImageUrl] = useState(thumbnailUrl);
const [fullResLoaded, setFullResLoaded] = useState(false);

// Load full-res in background
useEffect(() => {
  if (zoomLevel > 1.0 && !fullResLoaded) {
    loadFullRes(photo.path).then(url => {
      setImageUrl(url);
      setFullResLoaded(true);
    });
  }
}, [zoomLevel]);
```

## Comparison to Other Apps

**Google Photos:**
- Shows thumbnails in viewer
- Loads full-res only when zooming
- Instant viewing experience

**Apple Photos:**
- Shows optimized previews
- Full-res only for editing
- Fast and responsive

**Lightroom:**
- Shows "smart previews" (thumbnails)
- Full-res only when needed
- Professional tool, still uses this approach

## Why We Went Wrong

We assumed "fullscreen viewer" = "full resolution image"

**Wrong assumption:**
- Fullscreen ≠ Full resolution
- Viewing ≠ Editing
- Display ≠ Export

**Correct approach:**
- Fullscreen = Thumbnail at screen size
- Viewing = Optimized preview
- Editing = Load full-res on demand

## Implementation Plan

1. **Use existing thumbnail system**
   - You already have `getThumbnailUrl()` in `thumbnailCache.ts`
   - Thumbnails are already generated
   - Just use them!

2. **Update FullscreenViewer**
   ```typescript
   // Get thumbnail URL
   const thumbnailUrl = await thumbnailCache.getThumbnailUrl(photo.path);
   setImageUrl(thumbnailUrl);
   ```

3. **Load full-res only when needed**
   - User zooms past 1.0x
   - User enters edit mode
   - User exports/saves

4. **Cache full-res in memory**
   - Keep for current session
   - Clear when switching photos
   - Preload next/previous

## Expected Performance

**Thumbnail loading:**
- File size: 50-200KB
- Asset protocol: 100-500ms
- User experience: Feels instant

**Full-res loading (on-demand):**
- Only when zooming
- User expects delay when zooming
- Can show "Loading full resolution..." message

## The Bottom Line

Stop trying to load full-resolution images for viewing. Use thumbnails. Load full-res only when actually needed (zoom, edit).

This is how every professional photo app works. We should do the same.
