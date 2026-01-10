# Restart Dev Server to Load New Command

## The Issue

The `read_image_as_data_url` Rust command was added but the dev server hasn't picked it up yet. The logs show:
- `🔍 [PERF] Attempting fast image load` - Command is being called
- **No success or error message** - Command isn't responding

## Solution

Restart the dev server to compile and register the new Rust command.

## Steps

1. **Stop the current dev server**
   - Press `Ctrl+C` in the terminal running `npm run tauri dev`
   - Wait for it to fully stop

2. **Kill any lingering processes**
   ```powershell
   taskkill /F /IM node.exe
   taskkill /F /IM picasera.exe
   ```

3. **Start fresh**
   ```powershell
   npm run tauri dev
   ```

4. **Wait for compilation**
   - Watch for "Compiling picasera"
   - Wait for "Finished `dev` profile"
   - Wait for app window to open

5. **Test again**
   - Click on a photo
   - Check console for:
     ```
     🔍 [PERF] Attempting fast image load for: ...
     📁 [PERF] Fast image load SUCCESS: XXms
     ```

## Expected Result

After restart, you should see:
```
🔍 [PERF] Attempting fast image load for: C:\path\to\image.jpg
📁 [PERF] Fast image load SUCCESS: 150ms
📊 [PERF] Data URL length: 2500000 chars
⚡ [PERF] Total fast load time: 150ms
🖼️ [PERF] Image loaded: 200ms after click
```

## If Still Not Working

If you still don't see the success message, the command might not be registered. Check:

1. **Command is in invoke_handler**
   - File: `src-tauri/src/lib.rs`
   - Look for: `commands::read_image_as_data_url`

2. **Module is exported**
   - File: `src-tauri/src/commands/mod.rs`
   - Look for: `pub use fast_image_commands::*;`

3. **Check for compile errors**
   - Look at terminal output during `npm run tauri dev`
   - Any errors about `read_image_as_data_url`?
