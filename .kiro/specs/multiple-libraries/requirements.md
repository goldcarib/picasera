# Requirements Document

## Introduction

This feature adds support for multiple photo libraries in Picasero, allowing users to maintain separate collections for different purposes (e.g., personal, work, archived photos). Users can switch between libraries and manage them independently while maintaining the performance and features of the application.

## Glossary

- **Photo Library**: A distinct collection of photos with its own index, albums, and settings
- **Active Library**: The currently open and displayed photo library
- **Library Switcher**: UI component for changing between libraries
- **Library Settings**: Configuration specific to a single library
- **Library Index**: The metadata database for a specific library

## Requirements

### Requirement 1

**User Story:** As a user, I want to create multiple photo libraries, so that I can organize different collections separately.

#### Acceptance Criteria

1. WHEN a user creates a new library THEN the system SHALL prompt for a name and location
2. WHEN creating a library THEN the system SHALL initialize a new index file
3. WHEN a library is created THEN the system SHALL add it to the list of available libraries
4. WHEN creating a library THEN the system SHALL validate the location is accessible
5. WHEN a library name conflicts THEN the system SHALL prompt for a unique name

### Requirement 2

**User Story:** As a user, I want to switch between libraries, so that I can work with different photo collections.

#### Acceptance Criteria

1. WHEN a user opens the library switcher THEN the system SHALL display all available libraries
2. WHEN a user selects a library THEN the system SHALL close the current library and open the selected one
3. WHEN switching libraries THEN the system SHALL save the current library state
4. WHEN switching libraries THEN the system SHALL load the new library's index and settings
5. WHEN switching libraries THEN the system SHALL complete the switch in under 2 seconds

### Requirement 3

**User Story:** As a user, I want each library to have independent settings, so that I can configure them differently.

#### Acceptance Criteria

1. WHEN a library is active THEN the system SHALL use that library's specific settings
2. WHEN changing settings THEN the system SHALL apply changes only to the active library
3. WHEN a library has custom settings THEN the system SHALL preserve them when switching
4. WHEN a new library is created THEN the system SHALL initialize with default settings
5. WHEN viewing settings THEN the system SHALL indicate they are library-specific

### Requirement 4

**User Story:** As a user, I want to see which library is currently active, so that I don't accidentally work in the wrong collection.

#### Acceptance Criteria

1. WHEN a library is open THEN the system SHALL display the library name in the header
2. WHEN viewing the library switcher THEN the system SHALL highlight the active library
3. WHEN switching libraries THEN the system SHALL show a confirmation of the switch
4. WHEN the active library is displayed THEN the system SHALL show the photo count
5. WHEN multiple libraries exist THEN the system SHALL show a library indicator icon

### Requirement 5

**User Story:** As a user, I want to rename or delete libraries, so that I can manage my library collection.

#### Acceptance Criteria

1. WHEN a user renames a library THEN the system SHALL update the library name
2. WHEN renaming a library THEN the system SHALL preserve all photos and metadata
3. WHEN a user deletes a library THEN the system SHALL prompt for confirmation
4. WHEN deleting a library THEN the system SHALL remove the index but preserve original photos
5. WHEN the last library is deleted THEN the system SHALL prompt to create a new library

### Requirement 6

**User Story:** As a user, I want to import/export libraries, so that I can share or backup library configurations.

#### Acceptance Criteria

1. WHEN a user exports a library THEN the system SHALL create a portable library package
2. WHEN exporting THEN the system SHALL include index, albums, tags, and settings
3. WHEN a user imports a library THEN the system SHALL add it to available libraries
4. WHEN importing THEN the system SHALL validate the library package format
5. WHEN importing THEN the system SHALL handle path differences gracefully

### Requirement 7

**User Story:** As a user, I want the app to remember my last used library, so that it opens automatically on startup.

#### Acceptance Criteria

1. WHEN the app starts THEN the system SHALL open the last active library
2. WHEN no library was previously open THEN the system SHALL prompt to select or create a library
3. WHEN the last library is unavailable THEN the system SHALL show an error and library selector
4. WHEN opening the last library THEN the system SHALL restore the previous view state
5. WHEN the user preference is set THEN the system SHALL allow choosing a default library

### Requirement 8

**User Story:** As a user, I want to see library statistics, so that I can understand the size and content of each library.

#### Acceptance Criteria

1. WHEN viewing library info THEN the system SHALL display total photo count
2. WHEN viewing library info THEN the system SHALL display total storage size
3. WHEN viewing library info THEN the system SHALL display date range of photos
4. WHEN viewing library info THEN the system SHALL display number of albums
5. WHEN viewing library info THEN the system SHALL display last scan date

### Requirement 9

**User Story:** As a user, I want to move photos between libraries, so that I can reorganize my collections.

#### Acceptance Criteria

1. WHEN a user selects photos THEN the system SHALL allow moving to another library
2. WHEN moving photos THEN the system SHALL prompt to select the destination library
3. WHEN photos are moved THEN the system SHALL update both library indexes
4. WHEN moving photos THEN the system SHALL preserve metadata and tags
5. WHEN a move fails THEN the system SHALL display an error and leave photos in original library

### Requirement 10

**User Story:** As a user, I want library operations to be performant, so that managing multiple libraries doesn't slow down the app.

#### Acceptance Criteria

1. WHEN switching libraries THEN the system SHALL complete the operation in under 2 seconds
2. WHEN listing libraries THEN the system SHALL load library metadata quickly
3. WHEN multiple libraries exist THEN the system SHALL not impact photo browsing performance
4. WHEN a library has 10,000+ photos THEN switching SHALL remain performant
5. WHEN library operations run THEN the system SHALL not block the UI
