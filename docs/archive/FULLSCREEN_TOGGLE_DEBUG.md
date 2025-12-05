# Fullscreen Toggle Debugging

## Issue
The fullscreen toggle button in the FullscreenViewer may not be working as expected. Debug logging has been added to diagnose the issue.

## Changes Made

### 1. Enhanced Debug Logging in `toggleFullscreen()`

Added comprehensive logging to track the fullscreen toggle process:

```typescript
const toggleFullscreen = async () => {
  try {
    const appWindow = getCurrentWindow();
    console.log('Window label:', appWindow.label);
    
    const currentFullscreen = await appWindow.isFullscreen();
    console.log('Current fullscreen state:', currentFullscreen);
    
    const targetState = !currentFullscreen;
    console.log('Attempting to set fullscreen to:', targetState);
    
    await appWindow.setFullscreen(targetState);
    console.log('setFullscreen() call completed');
    
    // Verify the state changed
    const newState = await appWindow.isFullscreen();
    console.log('New fullscreen state after toggle:', newState);
    
    setIsFullscreen(newState);
    console.log('Fullscreen toggled successfully. UI state updated to:', newState);
    
    if (newState !== targetState) {
      console.warn('Warning: Fullscreen state mismatch. Expected:', targetState, 'Got:', newState);
    }
  } catch (error) {
    console.error('Failed to toggle fullscreen:', error);
    console.error('Error details:', {
      name: error instanceof Error ? error.name : 'Unknown',
      message: error instanceof Error ? error.message : String(error),
      stack: error instanceof Error ? error.stack : undefined
    });
    alert(`Failed to toggle fullscreen: ${error instanceof Error ? error.message : 'Unknown error'}`);
  }
};
```

### 2. Improved Initial State Check

Added polling mechanism to detect external fullscreen changes (e.g., F11 key):

```typescript
useEffect(() => {
  const checkFullscreen = async () => {
    try {
      const appWindow = getCurrentWindow();
      console.log('Checking initial fullscreen state...');
      const fullscreen = await appWindow.isFullscreen();
      console.log('Initial fullscreen state:', fullscreen);
      setIsFullscreen(fullscreen);
    } catch (error) {
      console.error('Failed to check fullscreen state:', error);
      console.error('Error details:', error);
    }
  };
  checkFullscreen();
  
  // Poll fullscreen state periodically as a fallback
  const pollInterval = setInterval(async () => {
    try {
      const appWindow = getCurrentWindow();
      const fullscreen = await appWindow.isFullscreen();
      setIsFullscreen(prev => {
        if (prev !== fullscreen) {
          console.log('Fullscreen state changed externally:', prev, '->', fullscreen);
        }
        return fullscreen;
      });
    } catch (error) {
      // Silently fail for polling
    }
  }, 1000);
  
  return () => clearInterval(pollInterval);
}, []);
```

## Verified Configuration

### Tauri Capabilities (`src-tauri/capabilities/default.json`)

✅ Fullscreen permissions are properly configured:
```json
{
  "permissions": [
    "core:window:allow-is-fullscreen",
    "core:window:allow-set-fullscreen"
  ]
}
```

### Window Configuration (`src-tauri/tauri.conf.json`)

✅ Window is properly configured with label "main":
```json
{
  "app": {
    "windows": [
      {
        "label": "main",
        "title": "Picasero",
        "width": 1200,
        "height": 800
      }
    ]
  }
}
```

## Testing Instructions

### 1. Open Browser Console
- Press F12 or right-click → Inspect
- Go to Console tab

### 2. Test Fullscreen Toggle
Click the fullscreen button (Maximize2/Minimize2 icon) and observe console output:

**Expected output on success:**
```
Window label: main
Current fullscreen state: false
Attempting to set fullscreen to: true
setFullscreen() call completed
New fullscreen state after toggle: true
Fullscreen toggled successfully. UI state updated to: true
```

**If there's an error:**
```
Failed to toggle fullscreen: [error message]
Error details: { name: ..., message: ..., stack: ... }
```

### 3. Test Keyboard Shortcuts
- **F11**: Should toggle fullscreen
- **Ctrl+F** (or Cmd+F on Mac): Should toggle fullscreen

### 4. Test External Changes
- Press F11 directly (browser/OS fullscreen)
- Console should log: `Fullscreen state changed externally: false -> true`

## Common Issues and Solutions

### Issue 1: Permission Denied
**Symptom:** Error message about permissions
**Solution:** Verify capabilities file includes fullscreen permissions (already verified ✅)

### Issue 2: Window Not Found
**Symptom:** Error about window label
**Solution:** Check that window label matches "main" in tauri.conf.json (already verified ✅)

### Issue 3: State Mismatch
**Symptom:** Warning about state mismatch in console
**Solution:** This indicates the fullscreen API call succeeded but the state didn't change as expected. May be platform-specific behavior.

### Issue 4: No Response
**Symptom:** Button click does nothing, no console output
**Solution:** Check if button is disabled (cropMode, filterMode, or processing state)

## Platform-Specific Behavior

### Windows
- Fullscreen should work with native window API
- May have slight delay in state change

### macOS
- Fullscreen uses native macOS fullscreen mode
- Includes animation transition
- May take 300-500ms to complete

### Linux
- Behavior depends on window manager
- Some WMs may not support programmatic fullscreen
- F11 key usually works regardless

## Next Steps

1. **Run the app** and click the fullscreen button
2. **Check console output** to see where the process fails
3. **Share console logs** if the issue persists
4. **Test on different platforms** if available

## Fallback Options

If programmatic fullscreen doesn't work:

### Option 1: Document F11 Key
Update UI to emphasize F11 key as primary fullscreen method

### Option 2: Browser Fullscreen API
For web builds, use browser's Fullscreen API as fallback:
```typescript
if (document.fullscreenEnabled) {
  await document.documentElement.requestFullscreen();
}
```

### Option 3: Maximize Window
As a last resort, maximize the window instead of true fullscreen:
```typescript
await appWindow.maximize();
```

## Related Files

- `src/components/viewer/FullscreenViewer.tsx` - Main implementation
- `src-tauri/capabilities/default.json` - Permissions configuration
- `src-tauri/tauri.conf.json` - Window configuration

## Status

✅ Debug logging added
✅ Permissions verified
✅ Configuration verified
⏳ Awaiting test results

The enhanced logging should help identify exactly where and why the fullscreen toggle is failing.
