# FS Plugin Configuration Fix

## Problem

When initially installing the fs plugin, the application failed to start with this error:

```
PluginInitialization("fs", "Error deserializing 'plugins.fs' within your Tauri configuration: 
unknown field `scope`, expected `requireLiteralLeadingDot`")
```

## Root Cause

The `tauri.conf.json` file had an outdated configuration format for the fs plugin:

```json
{
  "plugins": {
    "fs": {
      "scope": ["$APPDATA/**", "$RESOURCE/**", "$HOME/**", "**"]
    }
  }
}
```

This format was valid in Tauri v1, but **Tauri v2 uses a different permission system** based on capabilities.

## Solution

### Step 1: Remove Invalid Configuration

Removed the `plugins.fs` section from `tauri.conf.json`:

```json
// REMOVED THIS:
{
  "plugins": {
    "fs": {
      "scope": ["$APPDATA/**", "$RESOURCE/**", "$HOME/**", "**"]
    }
  }
}
```

### Step 2: Configure Permissions in Capabilities

Updated `src-tauri/capabilities/default.json` to include proper fs permissions:

```json
{
  "identifier": "default",
  "description": "Capability for the main window",
  "windows": ["main"],
  "permissions": [
    "core:default",
    "core:window:allow-is-fullscreen",
    "core:window:allow-set-fullscreen",
    "dialog:allow-open",
    "dialog:allow-save",
    "dialog:allow-ask",
    "dialog:allow-message",
    "opener:default",
    "opener:allow-reveal-item-in-dir",
    {
      "identifier": "fs:allow-read-file",
      "allow": [
        { "path": "$APPDATA/**" },
        { "path": "$RESOURCE/**" },
        { "path": "$HOME/**" },
        { "path": "**" }
      ]
    },
    "fs:allow-read-dir",
    "fs:allow-exists",
    "fs:allow-stat"
  ]
}
```

## Key Differences: Tauri v1 vs v2

### Tauri v1 (Old Way)
- Permissions configured in `tauri.conf.json` under `plugins` section
- Used `scope` field for path restrictions
- Plugin-specific configuration

### Tauri v2 (New Way)
- Permissions configured in `capabilities/*.json` files
- Uses `allow` arrays with path objects
- Unified capability system for all plugins
- More granular permission control

## Permissions Explained

### `fs:allow-read-file`
Allows reading file contents. The `allow` array specifies which paths can be accessed:
- `$APPDATA/**` - Application data directory
- `$RESOURCE/**` - Application resources
- `$HOME/**` - User home directory
- `**` - All other paths (needed for photo library access)

### `fs:allow-read-dir`
Allows reading directory contents (listing files)

### `fs:allow-exists`
Allows checking if a file/directory exists

### `fs:allow-stat`
Allows getting file metadata (size, modified date, etc.)

## Testing

After the fix, the application starts successfully:

```
No migration needed
Schema initialized successfully
Album hierarchy migration not needed
✓ All 1971 thumbnails already cached, skipping generation
```

No errors related to fs plugin configuration.

## References

- [Tauri v2 Capabilities Documentation](https://v2.tauri.app/security/capabilities/)
- [Tauri v2 Migration Guide](https://v2.tauri.app/start/migrate/)
- [FS Plugin Documentation](https://v2.tauri.app/plugin/file-system/)

## Related Files

- `src-tauri/tauri.conf.json` - Main Tauri configuration (removed invalid fs config)
- `src-tauri/capabilities/default.json` - Capability definitions (added fs permissions)
