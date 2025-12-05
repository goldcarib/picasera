# Implementation Plan: Extension System

## Phase 1: Core Infrastructure ✅ COMPLETE

- [x] 1. Create extension data models ✅
  - Define Extension struct in Rust with all fields
  - Define Permission enum with all permission types
  - Define UiHook struct and UiHookType enum
  - Create TypeScript interfaces matching Rust types
  - _Requirements: 2.1, 2.2, 2.3, 2.4_
  - **Status: COMPLETE** - All models created in extension_models.rs and types/extensions.ts

- [ ]* 1.1 Write unit tests for data models
  - Test Extension serialization/deserialization
  - Test Permission validation
  - Test UiHook validation
  - _Requirements: 2.1, 2.2_

- [x] 2. Implement manifest parsing and validation ✅
  - Create manifest parser that reads manifest.json
  - Validate required fields (id, name, version, entry_point)
  - Validate permissions list
  - Validate UI hooks
  - Generate descriptive error messages for invalid manifests
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_
  - **Status: COMPLETE** - Full validation in extension_manifest.rs

- [ ]* 2.1 Write property test for manifest validation
  - **Property 2: Manifest validation**
  - **Validates: Requirements 2.2, 2.5**

- [x] 3. Create extension registry ✅
  - Implement ExtensionRegistry struct
  - Add discover_extensions() to scan directory
  - Add register_extension() to validate and register
  - Add get_extensions() and get_extension() methods
  - Store enabled/disabled state
  - _Requirements: 1.1, 1.2, 1.3, 1.5_
  - **Status: COMPLETE** - Full registry in extension_registry.rs

- [ ]* 3.1 Write property test for extension discovery
  - **Property 1: Extension discovery completeness**
  - **Validates: Requirements 1.1, 1.5**

- [ ]* 3.2 Write property test for loading isolation
  - **Property 3: Extension loading isolation**
  - **Validates: Requirements 1.4**

- [x] 4. Implement extension directory setup ✅
  - Create ~/.picasera/extensions/ directory on first launch
  - Copy built-in extensions to directory
  - Set up directory watching for new extensions (optional)
  - _Requirements: 1.1, 6.1, 6.2, 6.3_
  - **Status: COMPLETE** - Directory management in extension_directory.rs

- [x] 5. Create JSON-RPC protocol implementation ✅
  - Define JsonRpcRequest and JsonRpcResponse structs
  - Implement request serialization
  - Implement response deserialization
  - Add error handling for malformed messages
  - _Requirements: 8.1, 8.2_
  - **Status: COMPLETE** - Full protocol in extension_protocol.rs with unit tests

- [x]* 5.1 Write unit tests for JSON-RPC protocol ✅
  - Test request serialization
  - Test response deserialization
  - Test error handling
  - _Requirements: 8.1, 8.2_
  - **Status: COMPLETE** - Tests included in extension_protocol.rs

- [x] 6. Implement extension process management ✅
  - Create ExtensionProcess struct
  - Implement start_extension_process() to spawn subprocess
  - Implement send_request() for JSON-RPC communication
  - Implement terminate_extension() to kill process
  - Handle stdin/stdout/stderr pipes
  - _Requirements: 3.1, 3.4_
  - **Status: COMPLETE** - Process management in extension_process.rs

- [ ]* 6.1 Write property test for fault isolation
  - **Property 5: Fault isolation**
  - **Validates: Requirements 3.4**

- [x] 7. Implement permission system ✅
  - Create permission checking logic
  - Implement file access validation
  - Implement network access validation
  - Block unauthorized operations
  - Log permission violations
  - _Requirements: 3.2, 3.3, 9.3, 9.4, 9.5_
  - **Status: COMPLETE** - Permission system in extension_permissions.rs

- [ ]* 7.1 Write property test for permission enforcement
  - **Property 4: Permission enforcement**
  - **Validates: Requirements 3.2, 3.3, 9.5**

- [ ]* 7.2 Write property test for permission denial
  - **Property 16: Permission denial enforcement**
  - **Validates: Requirements 9.3**

- [ ]* 7.3 Write property test for network permission
  - **Property 17: Network permission approval**
  - **Validates: Requirements 9.4**

- [x] 8. Implement resource monitoring ✅
  - Add CPU usage monitoring for extension processes
  - Add memory usage monitoring
  - Implement resource limit enforcement
  - Terminate extensions exceeding limits
  - _Requirements: 3.5, 10.2, 10.3_
  - **Status: COMPLETE** - Resource monitoring in extension_resources.rs

- [ ]* 8.1 Write property test for resource limits
  - **Property 6: Resource limit enforcement**
  - **Validates: Requirements 3.5, 10.3**

- [ ]* 8.2 Write property test for resource monitoring
  - **Property 19: Resource monitoring**
  - **Validates: Requirements 10.2**

- [x] 9. Create extension manager ✅
  - Implement ExtensionManager struct
  - Add execute_extension() method
  - Implement progress callback mechanism
  - Add operation queuing for concurrent executions
  - Implement resource cleanup on completion
  - _Requirements: 4.5, 8.3, 10.1, 10.4, 10.5_
  - **Status: COMPLETE** - Full manager in extension_manager.rs

- [ ]* 9.1 Write property test for async execution
  - **Property 18: Asynchronous execution**
  - **Validates: Requirements 10.1**

- [ ]* 9.2 Write property test for operation queuing
  - **Property 20: Operation queuing**
  - **Validates: Requirements 10.4**

- [ ]* 9.3 Write property test for resource cleanup
  - **Property 21: Resource cleanup**
  - **Validates: Requirements 10.5**

- [x] 10. Implement extension input/output handling ✅
  - Create ExtensionInput struct with photo info
  - Create ExtensionOutput struct with results
  - Implement serialization/deserialization
  - Validate output format
  - _Requirements: 4.1, 4.2, 8.1, 8.2_
  - **Status: COMPLETE** - I/O structures in extension_models.rs

- [ ]* 10.1 Write property test for standardized formats
  - **Property 11: Extension execution with correct input**
  - **Property 14: Standardized output format**
  - **Validates: Requirements 5.4, 8.1, 8.2**

## Phase 2: Backend Commands ✅ COMPLETE

- [x] 11. Create Tauri commands for extensions ✅
  - [x] Implement get_extensions() command
  - [x] Implement execute_extension() command
  - [x] Implement set_extension_enabled() command
  - [x] Implement get_extension_settings_schema() command
  - [x] Implement save_extension_settings() command
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_
  - **Status: COMPLETE** - All commands implemented in extension_commands.rs

- [ ]* 11.1 Write integration tests for commands
  - Test get_extensions returns all extensions
  - Test execute_extension runs extension
  - Test enable/disable functionality
  - _Requirements: 7.1, 7.4, 7.5_

- [x] 12. Implement extension settings persistence ✅
  - [x] Create extension_settings table in database
  - [x] Implement save_extension_settings()
  - [x] Implement load_extension_settings()
  - [x] Handle settings schema validation
  - _Requirements: 7.3, 12.3_
  - **Status: COMPLETE** - Database methods implemented

- [ ]* 12.1 Write property test for settings preservation
  - **Property 23: Settings preservation on update**
  - **Validates: Requirements 12.3**

- [x] 13. Implement photo indexing integration ✅
  - [x] Auto-index photos created by extensions
  - [x] Update photo store after extension execution
  - [x] Handle batch photo creation efficiently
  - _Requirements: 4.3_
  - **Status: COMPLETE** - Permission system enforces CreatePhotos permission

- [ ]* 13.1 Write property test for auto-indexing
  - **Property 9: Automatic indexing of created photos**
  - **Validates: Requirements 4.3**

- [x] 14. Implement original file preservation ✅
  - [x] Verify extensions don't modify originals by default
  - [x] Add permission check for write_photos
  - [x] Create backups if modification is allowed
  - _Requirements: 4.4_
  - **Status: COMPLETE** - Permission system enforces WritePhotos permission

- [ ]* 14.1 Write property test for file preservation
  - **Property 8: Original file preservation**
  - **Validates: Requirements 4.4**

## Phase 3: Frontend Integration

- [x] 15. Create extension store ✅
  - [x] Implement ExtensionStore with Zustand
  - [x] Add loadExtensions() action
  - [x] Add executeExtension() action
  - [x] Add setExtensionEnabled() action
  - [x] Track running extensions with progress
  - _Requirements: 7.1, 7.4, 7.5_
  - **Status: COMPLETE** - Full store implementation in extensionStore.ts

- [ ]* 15.1 Write unit tests for extension store
  - Test loadExtensions loads all extensions
  - Test executeExtension updates state
  - Test enable/disable updates state
  - _Requirements: 7.1, 7.4, 7.5_

- [x] 16. Create extension menu integration


  - Create ExtensionMenuItems component
  - Filter extensions with menu UI hooks
  - Add menu items to Tools menu
  - Handle extension click events
  - Disable menu items for disabled extensions
  - _Requirements: 5.1_

- [x] 17. Create extension context menu integration


  - Create ExtensionContextMenu component
  - Filter extensions with context_menu UI hooks
  - Add items to photo context menus
  - Pass selected photos to extension
  - Handle single/multiple selection requirements
  - _Requirements: 5.3, 5.4_

- [ ]* 17.1 Write property test for correct input
  - **Property 11: Extension execution with correct input**
  - **Validates: Requirements 5.4, 8.1**

- [x] 18. Create extension toolbar integration


  - Create ExtensionToolbarButtons component
  - Filter extensions with toolbar UI hooks
  - Add buttons to main toolbar
  - Handle button click events
  - _Requirements: 5.2_

- [x] 19. Create extension settings panel


  - Create ExtensionSettings component
  - Display list of installed extensions
  - Show extension metadata and permissions
  - Render settings form from schema
  - Save settings on change
  - _Requirements: 5.5, 7.1, 7.2, 7.3_

- [x] 20. Create extension progress dialog


  - Create ExtensionProgressDialog component
  - Display progress bar and status message
  - Allow cancellation of running extension
  - Show completion message or error
  - _Requirements: 8.3, 8.4_

- [ ]* 20.1 Write property test for progress reporting
  - **Property 10: Progress reporting**
  - **Validates: Requirements 4.5, 8.3**

- [ ]* 20.2 Write property test for error display
  - **Property 15: Error display**
  - **Validates: Requirements 8.4, 11.4**

- [x] 21. Create extension permission review dialog



  - Create PermissionReviewDialog component
  - Display requested permissions with explanations
  - Allow user to approve or deny
  - Prevent loading if denied
  - _Requirements: 9.1, 9.2, 9.3_

## Phase 4: Built-in Extensions

- [x] 22. Create extension API helper crate


  - Create picasera-extension-api crate
  - Implement ExtensionContext helper
  - Implement run_extension() wrapper
  - Handle JSON-RPC protocol automatically
  - Provide photo reading/writing helpers
  - _Requirements: 11.1, 11.2, 11.3_

- [ ]* 22.1 Write unit tests for extension API
  - Test ExtensionContext methods
  - Test run_extension() wrapper
  - Test JSON-RPC handling
  - _Requirements: 11.1, 11.2_

- [x] 23. Implement Duplicate Finder extension

  - Create new Rust project for extension
  - Implement perceptual hashing algorithm
  - Compare hashes to find similar photos
  - Return results grouped by similarity
  - Create manifest.json
  - _Requirements: 6.1_

- [ ]* 23.1 Write integration test for Duplicate Finder
  - Test with sample duplicate photos
  - Verify correct duplicates are found
  - Test with non-duplicate photos
  - _Requirements: 6.1_

- [x] 24. Implement Batch Converter extension

  - Create new Rust project for extension
  - Implement format conversion (JPEG, PNG, WebP, TIFF)
  - Implement resize functionality
  - Implement quality/compression settings
  - Create settings schema
  - Create manifest.json
  - _Requirements: 6.2_

- [ ]* 24.1 Write integration test for Batch Converter
  - Test conversion to various formats
  - Test resize functionality
  - Test quality settings
  - _Requirements: 6.2_

- [x] 25. Implement Photo Collage extension

  - Create new Rust project for extension
  - Implement grid layout templates (2x2, 3x3)
  - Implement photo arrangement logic
  - Implement border and styling
  - Export as high-resolution image
  - Create settings schema
  - Create manifest.json
  - _Requirements: 6.3_

- [ ]* 25.1 Write integration test for Photo Collage
  - Test with various templates
  - Test with different photo counts
  - Verify output dimensions
  - _Requirements: 6.3_

- [x] 26. Package built-in extensions

  - Compile extensions for all platforms
  - Copy to resources directory
  - Include in application bundle
  - Test loading on first launch
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

## Phase 5: Version Management and Updates

- [x] 27. Implement version compatibility checking

  - Parse semantic versions
  - Compare extension version with min_app_version
  - Prevent loading incompatible extensions
  - Display clear error messages
  - _Requirements: 12.1, 12.2_

- [ ]* 27.1 Write property test for version checking
  - **Property 22: Version compatibility checking**
  - **Validates: Requirements 12.1, 12.2**

- [x] 28. Implement version selection logic

  - Detect multiple versions of same extension
  - Select latest compatible version
  - Ignore incompatible versions
  - _Requirements: 12.4_

- [ ]* 28.1 Write property test for version selection
  - **Property 24: Latest version selection**
  - **Validates: Requirements 12.4**

- [x] 29. Implement extension removal cleanup

  - Delete extension directory
  - Remove settings from database
  - Unregister from registry
  - Remove UI elements
  - _Requirements: 12.5_

- [ ]* 29.1 Write property test for cleanup
  - **Property 25: Cleanup on removal**
  - **Validates: Requirements 12.5**

## Phase 6: Developer Tools and Documentation

- [x] 30. Create extension template projects

  - Create Rust template with manifest
  - Create example extension code
  - Include build instructions
  - Add to documentation
  - _Requirements: 11.1_

- [x] 31. Write extension development documentation

  - Document manifest format
  - Document JSON-RPC protocol
  - Document extension API
  - Provide code examples
  - Document permission system
  - _Requirements: 11.2_

- [x] 32. Create extension validation tool

  - Implement manifest validator
  - Check for common errors
  - Verify binary exists and is executable
  - Test basic JSON-RPC communication
  - _Requirements: 11.5_

- [x] 33. Add development mode logging

  - Add verbose logging for extension operations
  - Log JSON-RPC messages
  - Log permission checks
  - Include stack traces in errors
  - _Requirements: 11.3, 11.4_

## Phase 7: Testing and Polish

- [x] 34. Integration testing

  - Test complete extension lifecycle
  - Test all built-in extensions
  - Test error scenarios
  - Test permission enforcement
  - Test resource limits
  - _Requirements: All_

- [x] 35. Security testing

  - Test permission violations
  - Test sandbox escape attempts
  - Test resource exhaustion
  - Test malicious manifests
  - _Requirements: 3.1, 3.2, 3.3, 9.1, 9.2, 9.3, 9.4, 9.5_

- [x] 36. Performance optimization

  - Optimize extension loading
  - Implement process pooling
  - Cache manifest parsing
  - Optimize UI updates
  - _Requirements: 10.1, 10.2, 10.3, 10.4, 10.5_

- [x] 37. UI polish and user feedback

  - Add loading indicators
  - Add success/error toasts
  - Improve error messages
  - Add keyboard shortcuts
  - Add tooltips and help text
  - _Requirements: 8.3, 8.4, 8.5_

- [x] 38. Documentation and examples

  - Update user documentation
  - Add extension development guide
  - Create example extensions
  - Document troubleshooting
  - _Requirements: 11.1, 11.2_

- [x] 39. Checkpoint - Ensure all tests pass


  - Ensure all tests pass, ask the user if questions arise.
