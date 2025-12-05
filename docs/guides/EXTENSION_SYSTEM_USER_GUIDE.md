# Extension System - User Guide

## How to Access Extensions

### Main Settings Panel

1. **Open Settings**: Click the Settings/Gear icon in your app
2. **Navigate to Extensions Tab**: Click on the "Extensions" tab (with the 📦 Package icon)
3. **Manage Extensions**: You'll see a list of all installed extensions

## Extension Management UI

The Extensions settings panel has two sections:

### Left Panel: Extension List
- Shows all installed extensions
- Displays extension name, description, version, and author
- Shows "Built-in" badge for system extensions
- Each extension has an **Enable/Disable** toggle button
- Click on any extension to view details

### Right Panel: Extension Details
When you select an extension, you'll see:

#### Extension Information
- Name and description
- Version and author
- Current status (Enabled/Disabled)
- Type (Built-in or Third-party)

#### Permissions
- List of all permissions the extension requests
- Each permission shows what access it grants
- Color-coded by risk level:
  - 🟢 **Green**: Low risk (read operations)
  - 🟡 **Yellow**: Medium risk (write/create operations)
  - 🔴 **Red**: High risk (delete/network/file system access)

#### UI Integration Points
- Shows where the extension appears in the UI
- Menu locations, toolbar buttons, context menus, etc.

#### Settings (if available)
- JSON editor for extension-specific settings
- Save button to persist changes
- Settings are stored in the database

## How to Enable/Disable Extensions

### Method 1: Quick Toggle (Extension List)
1. Find the extension in the left panel
2. Click the **Enable/Disable** button
3. The button will show current state:
   - 🟢 Green "Enabled" = Extension is active
   - ⚪ Gray "Disabled" = Extension is inactive

### Method 2: From Extension Details
1. Select an extension from the list
2. View its details in the right panel
3. Use the toggle button to enable/disable

## Using Extensions

Once enabled, extensions appear in multiple places:

### 1. Tools Menu
- Open the **Tools** menu in the main menu bar
- Extensions with menu hooks appear here
- Click to execute the extension

### 2. Context Menu
- Right-click on photos in the gallery
- Extensions with context menu hooks appear at the bottom
- Respects selection requirements (single/multiple photos)

### 3. Toolbar
- Extensions with toolbar hooks appear as buttons
- Quick access for frequently used extensions
- Shows icon and label

## Built-in Extensions

Picasera comes with three built-in extensions:

### 1. Duplicate Finder
- **Purpose**: Find near-duplicate photos using perceptual hashing
- **Location**: Tools menu
- **Permissions**: Read photos, Read metadata
- **Settings**: Similarity threshold (0-100%)

### 2. Batch Converter
- **Purpose**: Convert photos to different formats
- **Location**: Tools menu, Context menu
- **Permissions**: Read photos, Create photos
- **Features**: Format conversion, resize, quality control

### 3. Photo Collage
- **Purpose**: Create photo collages with grid layouts
- **Location**: Tools menu, Context menu
- **Permissions**: Read photos, Create photos
- **Features**: 2x2, 3x3 grids, high-resolution export

## Installing Third-Party Extensions

### Extension Directory Location
Extensions are stored in:
- **Windows**: `%APPDATA%\picasera\extensions\`
- **macOS**: `~/.local/share/picasera/extensions/`
- **Linux**: `~/.local/share/picasera/extensions/`

### Installation Steps
1. Download the extension package (zip file)
2. Extract to the extensions directory
3. Each extension should be in its own folder with:
   - `manifest.json` - Extension metadata
   - Executable file (e.g., `extension.exe` on Windows)
   - Optional: `settings-schema.json` for settings
4. Restart Picasera or click "Reload Extensions" (if available)
5. The extension will appear in the Extensions settings

### First-Time Permission Review
When you enable a new extension for the first time:
1. A **Permission Review Dialog** appears
2. Shows all requested permissions with descriptions
3. Risk levels are color-coded
4. High-risk permissions show a warning banner
5. Click **"Approve and Enable"** to allow
6. Click **"Deny"** to reject and keep disabled

## Extension Security

### Permission System
Extensions can only access what you explicitly allow:
- **Read Photos**: View photo files
- **Write Photos**: Modify existing photos
- **Create Photos**: Create new photo files
- **Delete Photos**: Delete photos
- **Read/Write Metadata**: Access/modify EXIF data
- **Network Access**: Connect to the internet
- **File System Access**: Access specific directories

### Resource Limits
Extensions are monitored and limited:
- **Memory**: 512 MB default limit
- **CPU**: 80% usage limit
- Extensions exceeding limits are automatically terminated

### Process Isolation
- Each extension runs in a separate process
- Crashes don't affect the main application
- Extensions can't access each other's data

## Troubleshooting

### Extension Not Appearing
- Check that the extension folder contains `manifest.json`
- Verify the executable file exists and is named correctly
- Check extension ID format (must be reverse domain notation)
- Look for errors in the application logs

### Extension Won't Enable
- Review the permission requirements
- Check if you denied permissions previously
- Verify the extension is compatible with your app version
- Try reloading extensions

### Extension Crashes
- Check resource usage (memory/CPU limits)
- Review extension logs (stderr output)
- Verify input data is valid
- Report to extension developer

### Performance Issues
- Disable unused extensions
- Check resource monitor for high usage
- Reduce batch sizes for photo processing
- Consider upgrading hardware

## Tips and Best Practices

### Security
- Only install extensions from trusted sources
- Review permissions carefully before approving
- Pay attention to high-risk permission warnings
- Disable extensions you don't actively use

### Performance
- Keep only necessary extensions enabled
- Monitor resource usage in task manager
- Process photos in smaller batches
- Close other applications during heavy processing

### Organization
- Use descriptive names for custom extensions
- Keep extensions updated to latest versions
- Remove unused extensions to reduce clutter
- Document custom extension settings

## Keyboard Shortcuts

When in the Extensions settings panel:
- **Tab**: Navigate between elements
- **Enter**: Toggle selected extension
- **Escape**: Close settings dialog

## Getting Help

### Extension Issues
- Check extension documentation
- Review permission requirements
- Look for error messages in logs
- Contact extension developer

### App Issues
- Check Picasera documentation
- Report bugs on GitHub
- Check for app updates
- Review system requirements

## Developer Resources

Want to create your own extensions?
- See `extensions/README.md` for development guide
- Use the template in `extensions/EXTENSION_TEMPLATE/`
- Review built-in extensions for examples
- Check the Extension API documentation

---

**Quick Access**: Settings → Extensions Tab → Enable/Disable extensions
