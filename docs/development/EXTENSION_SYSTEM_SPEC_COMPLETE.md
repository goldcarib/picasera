# Extension System Specification Complete

## Summary

A comprehensive specification has been created for a plugin/extension system that allows developers to extend Picasero's functionality through self-contained modules. Extensions run as separate processes with strong isolation, security, and cross-platform compatibility.

## Specification Location

`.kiro/specs/extension-system/`

## Key Features

### 1. Subprocess-Based Architecture
- Extensions run as separate processes for isolation
- JSON-RPC communication over stdin/stdout
- Strong security boundaries
- Cross-platform compatibility

### 2. Simple Extension Format
- Compiled binaries (Rust, C++, Python, etc.)
- JSON manifest for metadata
- Settings schema support
- UI hook definitions

### 3. Permission System
- Explicit permission declarations
- Runtime enforcement
- User approval for sensitive operations
- Audit logging

### 4. UI Integration
- Menu items (Tools menu)
- Toolbar buttons
- Context menu items
- Settings panels
- Progress dialogs

### 5. Built-in Extensions
- **Duplicate Finder**: Find near-duplicate photos using perceptual hashing
- **Batch Converter**: Convert photos to different formats/folders with resize options
- **Photo Collage**: Create printable collages with templates

### 6. Developer Experience
- Extension API helper crate (picasera-extension-api)
- Template projects
- Comprehensive documentation
- Development mode with logging
- Validation tools

## Architecture Overview

```
Picasero Main Process
    ↓ (JSON-RPC)
Extension Process (Subprocess)
    ↓
Photo Processing Logic
```

**Communication Protocol:**
- JSON-RPC 2.0 over stdin/stdout
- Standardized input/output formats
- Progress reporting
- Error handling

**Security:**
- Process isolation
- Permission enforcement
- Resource monitoring
- Sandbox boundaries

## Extension Directory Structure

```
~/.picasera/extensions/
├── duplicate-finder/
│   ├── manifest.json
│   ├── extension.exe (or extension on Unix)
│   └── README.md
├── batch-converter/
│   ├── manifest.json
│   ├── extension.exe
│   └── settings-schema.json
└── photo-collage/
    ├── manifest.json
    ├── extension.exe
    └── templates/
```

## Manifest Format Example

```json
{
  "id": "com.picasera.duplicate-finder",
  "name": "Duplicate Finder",
  "version": "1.0.0",
  "description": "Find near-duplicate photos",
  "author": "Picasera Team",
  "entry_point": "extension.exe",
  "min_app_version": "0.1.0",
  "permissions": ["read_photos", "read_metadata"],
  "ui_hooks": [{
    "type": "menu",
    "location": "tools",
    "label": "Find Duplicates..."
  }],
  "is_builtin": true
}
```

## Extension Development Example

```rust
use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        let ctx = ExtensionContext::new();
        
        for (i, photo) in input.photos.iter().enumerate() {
            // Process photo
            let data = ctx.read_photo(&photo.path)?;
            
            // Report progress
            let progress = (i as f32 + 1.0) / input.photos.len() as f32;
            ctx.report_progress(progress, "Processing...");
        }
        
        Ok(ExtensionOutput {
            success: true,
            message: Some("Complete".to_string()),
            created_files: vec![],
            modified_files: vec![],
            data: None,
        })
    });
}
```

## Implementation Plan

39 tasks organized in 7 phases:

### Phase 1: Core Infrastructure (Tasks 1-10)
- Extension data models
- Manifest parsing and validation
- Extension registry
- JSON-RPC protocol
- Process management
- Permission system
- Resource monitoring
- Extension manager

### Phase 2: Backend Commands (Tasks 11-14)
- Tauri commands
- Settings persistence
- Photo indexing integration
- File preservation

### Phase 3: Frontend Integration (Tasks 15-21)
- Extension store
- Menu integration
- Context menu integration
- Toolbar integration
- Settings panel
- Progress dialog
- Permission review dialog

### Phase 4: Built-in Extensions (Tasks 22-26)
- Extension API helper crate
- Duplicate Finder
- Batch Converter
- Photo Collage
- Packaging

### Phase 5: Version Management (Tasks 27-29)
- Version compatibility checking
- Version selection
- Extension removal cleanup

### Phase 6: Developer Tools (Tasks 30-33)
- Template projects
- Documentation
- Validation tools
- Development mode

### Phase 7: Testing and Polish (Tasks 34-39)
- Integration testing
- Security testing
- Performance optimization
- UI polish
- Documentation

## Correctness Properties

25 properties defined to ensure correctness:
- Extension discovery and loading
- Manifest validation
- Permission enforcement
- Fault isolation
- Resource management
- API behavior
- Progress reporting
- Version management

## Use Cases

### For Users
1. **Find Duplicates**: Select "Tools > Find Duplicates" to scan library for near-duplicate photos
2. **Batch Convert**: Right-click photos, select "Convert Selected Photos" to convert to different format
3. **Create Collage**: Select multiple photos, choose "Create Collage" to make printable layout

### For Developers
1. **Create Extension**: Use template project and extension API
2. **Test Extension**: Place in extensions directory, enable development mode
3. **Package Extension**: Compile for target platforms, create manifest
4. **Distribute**: Share extension directory or publish to marketplace (future)

## Security Model

**Permissions:**
- `read_photos`: Read photo files
- `write_photos`: Modify existing photos
- `read_metadata`: Access photo metadata
- `write_metadata`: Modify photo metadata
- `create_photos`: Create new photo files
- `delete_photos`: Delete photo files
- `network_access`: Make network requests
- `file_system_access`: Access specific directories

**Enforcement:**
- Runtime permission checks
- Process isolation
- Resource limits (CPU, memory)
- Timeout mechanisms

## Performance Targets

- Extension loading: < 100ms
- Extension execution: Asynchronous, non-blocking
- Resource monitoring: Real-time
- UI updates: < 16ms (60fps)

## Next Steps

To begin implementation:

1. Open `.kiro/specs/extension-system/tasks.md`
2. Click "Start task" next to Task 1
3. Follow the implementation plan sequentially

Or ask: "Start implementing extension system task 1"

## Complexity Assessment

**Complexity: Medium-High**

This is a significant architectural feature that requires:
- Process management and IPC
- Security and sandboxing
- Protocol design and implementation
- UI integration across multiple surfaces
- Developer tooling and documentation

**Estimated Effort:**
- Core infrastructure: 2-3 weeks
- UI integration: 1 week
- Built-in extensions: 1-2 weeks
- Testing and polish: 1 week
- **Total: 5-7 weeks** for full implementation

**Benefits:**
- Extensibility without modifying core app
- Strong isolation and security
- Community contributions possible
- Powerful built-in features (duplicates, conversion, collages)
- Future marketplace potential

## Alternative Approaches Considered

1. **WebAssembly (WASM)**: More complex, limited ecosystem
2. **Embedded scripting (Lua/Python)**: Less isolation, security concerns
3. **Shared library (DLL/SO)**: Platform-specific, crash risks
4. **Subprocess (chosen)**: Best balance of isolation, security, and simplicity

## Files Created

1. `.kiro/specs/extension-system/requirements.md` - 12 requirements with 60 acceptance criteria
2. `.kiro/specs/extension-system/design.md` - Complete architecture, API design, and built-in extensions
3. `.kiro/specs/extension-system/tasks.md` - 39 implementation tasks in 7 phases

## Status

✅ Requirements complete
✅ Design complete  
✅ Tasks complete
⏳ Ready for implementation

The specification is complete and ready for development!
