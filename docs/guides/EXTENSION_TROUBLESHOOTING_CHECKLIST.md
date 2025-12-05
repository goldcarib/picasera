# Extension System Troubleshooting Checklist

## Quick Diagnostic Steps

### 1. Check if Extensions are Built ✓

```bash
cd extensions
dir batch-converter\batch-converter.exe
dir photo-collage\photo-collage.exe
dir duplicate-finder\duplicate-finder.exe
```

**Expected:** All three .exe files exist

**If missing:** Run `build-extensions.bat`

---

### 2. Check if Extensions are Installed ✓

```bash
dir "%APPDATA%\picasera\extensions"
```

**Expected:** Three folders:
- `com.picasera.batch-converter`
- `com.picasera.photo-collage`
- `com.picasera.duplicate-finder`

**If missing:** Run install commands from `EXTENSION_BUILD_INSTRUCTIONS.md`

---

### 3. Check Browser Console (F12) ✓

**Open app → Open console → Look for:**

```
🔍 Starting loadExtensions...
✅ Extension manager initialized
📊 Extension count: 3
```

**If Extension count: 0:**
- Extensions not installed → Go to step 2
- Manifest parsing failed → Check step 4

**If Extension count: 3:**
- Extensions are loading! → Continue to step 5

---

### 4. Check Manifest Format ✓

Open `extensions/batch-converter/manifest.json`:

```json
{
  "id": "com.picasera.batch-converter",
  "name": "Batch Converter",
  "version": "1.0.0",
  "entry_point": "batch-converter.exe",
  "ui_hooks": [
    {
      "type": "context_menu",  // ← Must be "type" not "hook_type"
      "label": "Convert Selected...",
      "selection": "multiple"
    }
  ]
}
```

**Check:**
- ✓ `"type": "context_menu"` (not `hook_type`)
- ✓ `"selection": "multiple"` (or "single" or "none")
- ✓ `"entry_point"` matches actual file name

---

### 5. Check Hook Type Filtering ✓

**In console, look for:**

```
🔍 Filtering extensions by hook type: "context_menu"
  - Batch Converter: enabled=true, hasHook=true, hooks=context_menu
  - Photo Collage: enabled=true, hasHook=true, hooks=context_menu
✅ Filtered extensions: 2
```

**If hasHook=false:**
- Manifest doesn't have context_menu hook
- Check manifest.json format (step 4)

**If enabled=false:**
- Extension disabled in settings
- Go to Settings → Extensions → Enable

---

### 6. Check Context Menu Component ✓

**In console, look for:**

```
All extensions in store: [3 extensions]
Context menu extensions: [2 extensions]
Selected photos count: 3
```

**If Context menu extensions: 0:**
- All extensions filtered out
- Check enabled status
- Check hook types

**If Context menu extensions: 2:**
- Extensions should appear! → Check step 7

---

### 7. Check UI Rendering ✓

**Right-click on a photo:**

**Expected:**
- Context menu appears
- Shows "Convert Selected..."
- Shows "Create Collage from Selected..."

**If menu is empty:**
- Check `availableExtensions.length` in console
- Check selection requirements match

---

## Common Issues & Solutions

### Issue: Extension count: 0

**Solution:**
```bash
cd extensions
build-extensions.bat
xcopy /E /I batch-converter "%APPDATA%\picasera\extensions\com.picasera.batch-converter"
xcopy /E /I photo-collage "%APPDATA%\picasera\extensions\com.picasera.photo-collage"
xcopy /E /I duplicate-finder "%APPDATA%\picasera\extensions\com.picasera.duplicate-finder"
```

Then restart app or click "Scan for New" in Settings.

---

### Issue: hasHook=false

**Solution:**
Check manifest.json uses correct format:
```json
{
  "ui_hooks": [
    {
      "type": "context_menu",  // ← Not "hook_type"
      "label": "...",
      "selection": "multiple"
    }
  ]
}
```

---

### Issue: enabled=false

**Solution:**
1. Open Settings → Extensions
2. Find the extension
3. Click "Enable" button
4. Try again

---

### Issue: Filtered extensions: 0

**Solution:**
Check selection requirements:
- `"selection": "none"` → Always available
- `"selection": "single"` → Need exactly 1 photo selected
- `"selection": "multiple"` → Need 1+ photos selected

---

### Issue: Context menu extensions: 0

**Solution:**
All extensions filtered out. Check:
1. Are extensions enabled? (Settings → Extensions)
2. Do manifests have `"type": "context_menu"`?
3. Do selection requirements match?

---

## Success Criteria

When everything works:

✅ **Console shows:**
```
📊 Extension count: 3
✅ Filtered extensions: 2
Context menu extensions: [2 extensions]
```

✅ **Context menu shows:**
- "Convert Selected..."
- "Create Collage from Selected..."

✅ **Clicking extension:**
- Executes successfully
- Creates new files
- No errors

---

## Still Not Working?

1. **Copy console output** (all the 🔍 ✅ 📊 logs)
2. **Check backend logs** (terminal where you ran `npm run tauri dev`)
3. **Verify file structure:**
   ```
   %APPDATA%\picasera\extensions\
     com.picasera.batch-converter\
       manifest.json
       batch-converter.exe
   ```

4. **Try manual test:**
   ```bash
   cd extensions\batch-converter
   echo {"photos":[{"path":"test.jpg","metadata":{}}],"settings":{}} | batch-converter.exe
   ```

---

## Quick Test Command

Run this to verify everything:

```bash
# 1. Check files exist
dir extensions\batch-converter\batch-converter.exe
dir "%APPDATA%\picasera\extensions\com.picasera.batch-converter\manifest.json"

# 2. Test extension directly
cd extensions\batch-converter
echo {"photos":[],"settings":{}} | batch-converter.exe

# 3. Check manifest format
type manifest.json | findstr "type"
```

Expected output:
- Files exist ✓
- Extension runs ✓
- Manifest has `"type": "context_menu"` ✓

---

## Debug Logging Reference

All the emoji indicators mean:

- 🔍 = Starting/checking something
- ✅ = Success
- ❌ = Error
- 📊 = Statistics/count
- 📦 = Extension details
- ℹ️ = Information

Look for these in the console to track progress!
