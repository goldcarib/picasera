# Enhanced Setup Flow Specification

## Overview

This specification defines an enhanced setup flow for Picasera that provides users with three flexible import options instead of only custom folder selection. It also removes the problematic automatic folder-based album creation feature.

## Status

✅ **Requirements Complete** - 8 requirements with 40 acceptance criteria  
✅ **Design Complete** - Architecture, components, and 10 correctness properties defined  
✅ **Tasks Complete** - 16 implementation tasks with optional testing tasks  
⏳ **Implementation** - Ready to begin

## Quick Summary

### What's Being Built

1. **Three Import Options**:
   - Common Folders: Select from Documents, Pictures, Desktop, Downloads with horizontal toggles
   - Whole Computer: Scan all accessible drives with system directory exclusions
   - Custom Folder: Existing behavior (select any folder)

2. **Removed Feature**:
   - Automatic folder-based album creation (broken feature being disabled)

### Key Features

- Horizontal toggle layout for common folders as requested
- Preview of what will be scanned before import
- Consistent scanning behavior across all import modes
- Platform-specific system folder detection (Windows/macOS/Linux)
- Graceful permission error handling
- Progressive photo loading maintained

### Technical Approach

- New backend commands: `get_system_folders`, `scan_multiple_directories`, `scan_all_drives`
- New frontend components: `ImportOptionsSelector`, `FolderToggles`, `ImportPreview`
- Uses existing `scan_directory_command` (NOT `scan_directory_with_albums_command`)
- No database schema changes required
- Backward compatible with existing photo index

## Files

- `requirements.md` - 8 requirements following EARS pattern
- `design.md` - Complete architecture and design with 10 correctness properties
- `tasks.md` - 16 implementation tasks (tests marked optional for faster MVP)

## Next Steps

To begin implementation:

1. Open `tasks.md` in Kiro
2. Click "Start task" next to Task 1
3. Follow the implementation plan sequentially

## Testing Strategy

- **Unit Tests**: Component behavior and backend commands (optional)
- **Property Tests**: 10 properties with 100+ iterations each (optional)
- **Integration Tests**: End-to-end flows and cross-platform compatibility (optional)
- **Manual Testing**: All three import modes on Windows/macOS/Linux (required)

## Dependencies

- `dirs` crate for system folder paths (Rust)
- Existing Tauri commands and hooks
- Existing SetupScreen component (to be refactored)

## Estimated Effort

- Backend: 2-3 hours (system folders, multi-directory scanning, drive enumeration)
- Frontend: 3-4 hours (new components, SetupScreen refactor, import flows)
- Album removal: 1-2 hours (remove auto-creation, update UI)
- Testing & polish: 2-3 hours (cross-platform testing, UI polish)

**Total: 8-12 hours** (excluding optional test tasks)
