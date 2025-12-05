# Extension Settings Dialog - Requirements

## Introduction

This feature adds a pre-execution settings dialog system for extensions. When a user invokes an extension that requires configuration (format, quality, output folder, etc.), a React-based dialog appears to collect these settings before the extension runs. This keeps extensions simple (no UI code) while providing a consistent, extensible UI pattern.

## Glossary

- **Extension**: A standalone executable that processes photos
- **Settings Schema**: JSON schema defining what settings an extension needs
- **Settings Dialog**: React component that renders a form based on the schema
- **Pre-Execution**: Settings are collected before the extension runs
- **Extension Input**: Data structure passed to extension including photos and settings

## Requirements

### Requirement 1: Settings Schema Definition

**User Story:** As an extension developer, I want to define what settings my extension needs using a JSON schema, so that Picasera can automatically generate a UI for them.

#### Acceptance Criteria

1. WHEN an extension includes a settings-schema.json file THEN the system SHALL parse and validate the schema
2. WHEN the schema defines a field THEN the system SHALL support types: string, number, boolean, select, folder
3. WHEN a field has a default value THEN the system SHALL pre-populate the dialog with that value
4. WHEN a field is marked as required THEN the system SHALL prevent submission until it's filled
5. WHEN a field has validation rules THEN the system SHALL enforce them before submission

### Requirement 2: Settings Dialog UI

**User Story:** As a user, I want to see a dialog with form fields when I invoke an extension, so that I can configure how the extension should process my photos.

#### Acceptance Criteria

1. WHEN a user invokes an extension with a settings schema THEN the system SHALL display a modal dialog
2. WHEN the dialog opens THEN the system SHALL show all fields defined in the schema
3. WHEN a field is a select type THEN the system SHALL render a dropdown with the defined options
4. WHEN a field is a folder type THEN the system SHALL show a "Browse" button to select a folder
5. WHEN the user clicks Cancel THEN the system SHALL close the dialog without invoking the extension
6. WHEN the user clicks OK THEN the system SHALL validate all fields and invoke the extension with the settings

### Requirement 3: Batch Converter Settings

**User Story:** As a user, I want to configure output format, quality, resize options, and destination folder when batch converting photos, so that I have control over the conversion process.

#### Acceptance Criteria

1. WHEN invoking Batch Converter THEN the system SHALL show a dialog with format selection (JPEG, PNG, WebP, TIFF, BMP)
2. WHEN JPEG is selected THEN the system SHALL show a quality slider (1-100)
3. WHEN the user wants to resize THEN the system SHALL show an optional width field
4. WHEN the user wants to choose output location THEN the system SHALL show a folder picker with default to source folder
5. WHEN all settings are valid THEN the system SHALL pass them to the extension via the settings field

### Requirement 4: Extension Integration

**User Story:** As the system, I want to pass user-configured settings to extensions, so that extensions can use them during processing.

#### Acceptance Criteria

1. WHEN settings are collected THEN the system SHALL include them in the ExtensionInput.settings field
2. WHEN an extension has no settings schema THEN the system SHALL invoke it immediately without showing a dialog
3. WHEN an extension reads settings THEN the system SHALL provide them as a JSON object
4. WHEN settings include a folder path THEN the system SHALL validate the path exists before passing it
5. WHEN the extension completes THEN the system SHALL remember the last-used settings for next time

### Requirement 5: Reusable Dialog Component

**User Story:** As a developer, I want a generic settings dialog component that works for any extension, so that new extensions automatically get UI support.

#### Acceptance Criteria

1. WHEN creating a new extension THEN the developer SHALL only need to provide a settings-schema.json file
2. WHEN the schema changes THEN the UI SHALL automatically update to match
3. WHEN rendering a field THEN the system SHALL use the appropriate input component based on type
4. WHEN an extension has complex settings THEN the system SHALL support field groups and descriptions
5. WHEN settings are invalid THEN the system SHALL show clear error messages

## Out of Scope

- Custom UI components beyond the standard field types
- Settings persistence across app restarts (future enhancement)
- Settings presets or templates
- Conditional field visibility based on other field values
