# Windows Share Feature - Testing Guide

## Quick Test Checklist

### Prerequisites
- Windows 10 or Windows 11
- At least one app installed that supports Windows Share (e.g., Mail, OneNote, Nearby Sharing)
- A photo loaded in Picasera

### Test Steps

#### Test 1: Share from Fullscreen Viewer (Context Menu)
1. Open Picasera
2. Click on any photo to open fullscreen viewer
3. Right-click anywhere on the photo
4. Click "Share" in the context menu
5. **Expected**: Windows Share dialog appears with available share targets
6. Select a share target (e.g., Mail)
7. **Expected**: Selected app opens with photo attached

#### Test 2: Share from Fullscreen Viewer (Toolbar)
1. Open Picasera
2. Click on any photo to open fullscreen viewer
3. Look for the Share icon (Share2 icon) in the toolbar
4. Click the Share button
5. **Expected**: Windows Share dialog appears
6. Press ESC to close the share dialog
7. **Expected**: Dialog closes, viewer remains open

#### Test 3: Error Handling - Invalid Path
1. Open browser console (F12)
2. In console, run: `window.__TAURI__.invoke('share_photo_windows', { path: 'C:\\nonexistent\\photo.jpg' })`
3. **Expected**: Error message "Photo file not found: C:\nonexistent\photo.jpg"

#### Test 4: Share Multiple Photos (Sequential)
1. Open fullscreen viewer
2. Share first photo (verify dialog appears)
3. Close share dialog
4. Navigate to next photo (arrow key)
5. Share second photo
6. **Expected**: Share dialog appears again without issues

### Expected Behavior

#### Success Case
- Share dialog appears within 500ms
- Dialog shows all available share targets
- Photo can be shared to any target
- No error messages in console
- Viewer remains responsive after sharing

#### Error Cases
- Invalid path: Error toast "Failed to share photo"
- No share targets: Empty share dialog (Windows limitation)
- PowerShell not available: Error toast (rare on modern Windows)

### Platform-Specific Tests

#### Windows 10
- [ ] Share dialog appears
- [ ] Can share to Mail app
- [ ] Can share to OneNote
- [ ] Can use Nearby Sharing

#### Windows 11
- [ ] Share dialog appears with new Windows 11 design
- [ ] Can share to Mail app
- [ ] Can share to Teams
- [ ] Can use Nearby Sharing

#### macOS (Fallback Test)
- [ ] Clicking Share opens Finder with photo selected
- [ ] No error messages
- [ ] Can right-click photo in Finder for sharing options

#### Linux (Fallback Test)
- [ ] Clicking Share opens file manager with photo selected
- [ ] No error messages
- [ ] Can use file manager's share features

### Performance Tests

#### Test 1: Share Dialog Speed
1. Open fullscreen viewer
2. Start timer
3. Click Share button
4. Stop timer when dialog appears
5. **Expected**: < 500ms on typical system

#### Test 2: Memory Usage
1. Open Task Manager
2. Note Picasera memory usage
3. Share 10 photos sequentially
4. Check memory usage again
5. **Expected**: No significant memory increase (< 10MB)

### Integration Tests

#### Test 1: Share After Edit
1. Open photo in fullscreen viewer
2. Rotate the photo (R key)
3. Wait for rotation to complete
4. Share the photo
5. **Expected**: Share dialog appears, no errors

#### Test 2: Share During Slideshow
1. Start slideshow (S key)
2. Right-click and select Share
3. **Expected**: Share dialog appears, slideshow pauses

#### Test 3: Share with EXIF Panel Open
1. Open EXIF panel (I key)
2. Right-click and select Share
3. **Expected**: Share dialog appears, EXIF panel remains open

### Troubleshooting

#### Share Dialog Doesn't Appear
- Check Windows version (must be Windows 10+)
- Verify PowerShell is available: `powershell -Command "Write-Host 'Test'"`
- Check console for error messages
- Try sharing from Windows Explorer to verify system sharing works

#### "Failed to execute PowerShell" Error
- PowerShell may be disabled by group policy
- Try running PowerShell manually to verify it works
- Check antivirus software (may block PowerShell execution)

#### Empty Share Dialog
- No apps are registered as share targets
- Install Mail app or other share-capable apps
- This is a Windows limitation, not a Picasera issue

### Automated Testing (Future)

```typescript
// Example test case for automated testing
describe('Windows Share', () => {
  it('should invoke share command with correct path', async () => {
    const mockInvoke = jest.fn();
    global.invoke = mockInvoke;
    
    await sharePhoto('C:\\Photos\\test.jpg');
    
    expect(mockInvoke).toHaveBeenCalledWith(
      'share_photo_windows',
      { path: 'C:\\Photos\\test.jpg' }
    );
  });
});
```

### Known Issues

1. **PowerShell Window Flash**: Brief PowerShell window may flash on screen (< 100ms)
   - This is normal behavior
   - Cannot be completely hidden due to Windows security
   - Does not affect functionality

2. **Share Dialog Position**: Dialog appears at default Windows position
   - Cannot be customized to appear near cursor
   - This is a Windows API limitation

3. **No Share Targets**: If no apps support sharing, dialog will be empty
   - User should install Mail, OneNote, or other share-capable apps
   - Not a Picasera bug

### Success Criteria

- ✅ Share dialog appears on Windows 10/11
- ✅ Photo can be shared to at least one target
- ✅ No errors in console during normal operation
- ✅ Fallback works on macOS/Linux
- ✅ Performance is acceptable (< 500ms)
- ✅ No memory leaks after multiple shares

### Regression Testing

After any changes to share functionality, re-run:
- [ ] All platform-specific tests
- [ ] Error handling tests
- [ ] Integration tests
- [ ] Performance tests

