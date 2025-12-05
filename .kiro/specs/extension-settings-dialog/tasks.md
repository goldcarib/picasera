# Extension Settings Dialog - Implementation Tasks

- [x] 1. Create settings schema for Batch Converter


  - Create `extensions/batch-converter/settings-schema.json`
  - Define fields: format (select), quality (number), resize_width (number), output_folder (folder)
  - Set appropriate defaults and validation rules
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 3.1, 3.2, 3.3, 3.4_



- [ ] 2. Add backend command to load settings schema
  - Create `get_extension_settings_schema` Tauri command
  - Read settings-schema.json from extension directory
  - Parse and validate JSON
  - Return schema or None if not present
  - _Requirements: 1.1, 4.2_



- [ ] 3. Create TypeScript types for settings schema
  - Add `SettingsSchema` and `SettingsField` interfaces to `src/types/extensions.ts`
  - Match the design document types


  - Export types for use in components
  - _Requirements: 5.2_

- [ ] 4. Create FieldRenderer component
  - Create `src/components/extensions/FieldRenderer.tsx`
  - Implement renderers for: string, number, select, folder, boolean


  - Add validation display (error messages)
  - Add description/help text display
  - Integrate Tauri folder picker for folder type
  - _Requirements: 2.2, 2.3, 2.4, 5.3_



- [ ] 5. Create ExtensionSettingsDialog component
  - Create `src/components/extensions/ExtensionSettingsDialog.tsx`
  - Render modal dialog with form fields
  - Initialize settings with defaults from schema


  - Implement validation logic
  - Handle submit and cancel actions
  - Show photo count in dialog header
  - _Requirements: 2.1, 2.5, 2.6, 3.5, 5.4, 5.5_


- [ ] 6. Add settings schema loading to extension store
  - Add `loadSettingsSchema` function to `extensionStore.ts`
  - Call `get_extension_settings_schema` command
  - Cache schemas to avoid repeated loads
  - _Requirements: 1.1, 4.2_





- [ ] 7. Integrate settings dialog into ExtensionToolbarButton
  - Check for settings schema before invoking extension
  - Show ExtensionSettingsDialog if schema exists
  - Pass collected settings to extension via ExtensionInput.settings
  - Invoke immediately if no schema
  - _Requirements: 2.1, 4.1, 4.2, 4.3, 5.1_

- [ ] 8. Update extension invocation to pass settings
  - Modify `invokeExtension` in extensionStore to accept settings parameter
  - Include settings in ExtensionInput.settings field
  - Ensure empty object is passed if no settings
  - _Requirements: 4.1, 4.3_

- [ ] 9. Test Batch Converter with settings dialog
  - Build batch-converter extension



  - Test dialog appears when invoked
  - Test all field types render correctly
  - Test validation (required fields, min/max)
  - Test folder picker
  - Test conversion with various settings
  - Verify converted files are created
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [ ] 10. Add settings validation in backend
  - Validate folder paths exist before passing to extension
  - Validate required fields are present
  - Return clear error messages for invalid settings
  - _Requirements: 4.4, 5.5_

- [ ] 11. Handle special case: output_folder = "source"
  - When output_folder is "source", use same directory as input photo
  - Update batch-converter to handle this special value
  - Document this pattern for other extensions
  - _Requirements: 3.4_

- [ ] 12. Add error handling for schema parsing
  - Handle missing schema file gracefully
  - Handle invalid JSON in schema
  - Show user-friendly error messages
  - Log detailed errors for debugging
  - _Requirements: 1.1, 5.5_

- [ ] 13. Documentation and examples
  - Document settings schema format in extension README
  - Add example schemas for common patterns
  - Document how to create new field types
  - Add troubleshooting guide
  - _Requirements: 5.1, 5.2_
