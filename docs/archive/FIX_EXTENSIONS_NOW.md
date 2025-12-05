# Fix Extensions Now - Quick Action Guide

## TL;DR - Run These Commands

```cmd
cd extensions
install-extensions.bat
```

Then restart Picasera. Extensions will appear.

---

## What This Does

The installation script copies your built extensions from the project directory to where Picasera looks for them:

**From:** `extensions/{extension-name}/`
**To:** `%LOCALAPPDATA%\picasera\extensions\com.picasera.{extension-id}/`

## Why This Is Needed

Picasera's extension system looks for extensions in the Local AppData directory, not the project directory. This is by design - it allows users to install extensions without having the source code.

## Complete Fix (If Extensions Aren't Built Yet)

```cmd
# 1. Build extensions
cd extensions
build-extensions.bat

# 2. Install to AppData
install-extensions.bat

# 3. Restart Picasera
```

## Verify It Worked

### Check Installation
```cmd
dir "%LOCALAPPDATA%\picasera\extensions"
```

You should see:
- `com.picasera.batch-converter`
- `com.picasera.photo-collage`
- `com.picasera.duplicate-finder`

### Check in App
After restarting Picasera, you should see:
- 🔄 **Convert** button in toolbar
- 🖼️ **Collage** button in toolbar
- 🔍 **Find Duplicates** button in toolbar
- Extension items in **Tools** menu
- Extension items in right-click context menu

## What Changed

We fixed three issues:

1. ✅ **Location:** Extensions now install to `%LOCALAPPDATA%` (Local AppData) instead of `%APPDATA%` (Roaming)
2. ✅ **Entry Point:** Fixed duplicate-finder manifest to match executable name
3. ✅ **Installation:** Created scripts to automate copying extensions to correct location

## If You Had Extensions in Old Location

Clean up the old Roaming AppData location (optional):

```cmd
rmdir /s /q "%APPDATA%\picasera\extensions"
```

## macOS/Linux

```bash
cd extensions
chmod +x install-extensions.sh
./install-extensions.sh
```

Then restart Picasera.

## Still Not Working?

1. Check console for errors (DevTools in Picasera)
2. Verify manifests are valid JSON
3. Ensure executables exist and have correct names
4. See `EXTENSION_VISIBILITY_FIX.md` for detailed troubleshooting

## Next Steps

Once extensions are visible:
1. Test each extension with sample photos
2. Check settings panels work
3. Verify output files are created correctly

---

**Bottom Line:** Run `install-extensions.bat` and restart Picasera. That's it.
