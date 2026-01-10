# Requirements Document

## Introduction

This specification defines an enhanced setup flow for Picasera that provides users with flexible options for importing photos. Instead of only allowing a single custom folder selection, users can choose from predefined common locations (Documents, Pictures, Desktop, Downloads), scan their entire computer, or select a custom folder. This feature also includes disabling the automatic folder-based album creation that currently has issues.

## Glossary

- **Setup Screen**: The initial screen shown when Picasera has no photos indexed, allowing users to configure their photo library
- **Import Options**: The three methods users can choose to import photos: Common Folders, Whole Computer, or Custom Folder
- **Common Folders**: Predefined system folders (Documents, Pictures, Desktop, Downloads) that typically contain user photos
- **Folder Toggle**: A UI control that allows users to enable/disable individual common folders for scanning
- **Import Button**: The button that initiates the photo scanning process after users have selected their import options
- **Dynamic Album Creation**: The automatic creation of folder-based albums during photo scanning (to be disabled)
- **Photo Scanning**: The process of recursively searching directories for supported image files and extracting their metadata

## Requirements

### Requirement 1

**User Story:** As a user launching Picasera for the first time, I want to see clear import options, so that I understand how to get started with my photo library.

#### Acceptance Criteria

1. WHEN the Setup Screen loads THEN the system SHALL display the text "Picasera is ready to search for pictures on your computer" at the top
2. WHEN the Setup Screen loads THEN the system SHALL display three distinct import options: "Only search Documents, Pictures, Desktop, Downloads", "Search my whole computer for pictures", and "Choose a custom folder"
3. WHEN the Setup Screen loads THEN the system SHALL present the import options in a clear, mutually exclusive manner
4. WHEN the Setup Screen loads THEN the system SHALL default to no option selected
5. WHEN the Setup Screen loads THEN the system SHALL disable the import button until an option is selected

### Requirement 2

**User Story:** As a user, I want to select specific common folders to scan, so that I can import photos from multiple standard locations without scanning my entire computer.

#### Acceptance Criteria

1. WHEN a user selects the "Only search Documents, Pictures, Desktop, Downloads" option THEN the system SHALL display four horizontal toggle controls for Documents, Pictures, Desktop, and Downloads
2. WHEN a user toggles a common folder on THEN the system SHALL mark that folder for inclusion in the scan
3. WHEN a user toggles a common folder off THEN the system SHALL exclude that folder from the scan
4. WHEN a user has the common folders option selected THEN the system SHALL enable the import button only when at least one folder is toggled on
5. WHEN a user clicks the import button with common folders selected THEN the system SHALL scan only the toggled folders and their subdirectories

### Requirement 3

**User Story:** As a user, I want to scan my entire computer for photos, so that I can find all images regardless of their location.

#### Acceptance Criteria

1. WHEN a user selects the "Search my whole computer for pictures" option THEN the system SHALL enable the import button immediately
2. WHEN a user clicks the import button with whole computer selected THEN the system SHALL scan all accessible drives and directories for supported image files
3. WHEN scanning the whole computer THEN the system SHALL skip system directories and inaccessible locations gracefully
4. WHEN scanning the whole computer THEN the system SHALL provide progress feedback showing directories being scanned
5. WHEN whole computer scanning completes THEN the system SHALL display the total number of photos discovered

### Requirement 4

**User Story:** As a user, I want to choose a custom folder to scan, so that I can import photos from a specific location of my choice.

#### Acceptance Criteria

1. WHEN a user selects the "Choose a custom folder" option THEN the system SHALL immediately open the folder selection dialog
2. WHEN a user selects a folder in the dialog THEN the system SHALL enable the import button
3. WHEN a user cancels the folder selection dialog THEN the system SHALL deselect the custom folder option
4. WHEN a user clicks the import button with a custom folder selected THEN the system SHALL scan only that folder and its subdirectories
5. WHEN custom folder scanning completes THEN the system SHALL behave identically to the current implementation

### Requirement 5

**User Story:** As a user, I want the import process to work consistently across all import options, so that I have a predictable experience regardless of which method I choose.

#### Acceptance Criteria

1. WHEN any import option is initiated THEN the system SHALL display scanning progress with photo count
2. WHEN any import option is scanning THEN the system SHALL emit photo-discovered events for progressive loading
3. WHEN any import option completes THEN the system SHALL save the photo index to the database
4. WHEN any import option completes THEN the system SHALL transition to the gallery view
5. WHEN any import option encounters an error THEN the system SHALL display a user-friendly error message and allow retry

### Requirement 6

**User Story:** As a developer, I want to disable dynamic album creation during scanning, so that the system does not create broken folder-based albums.

#### Acceptance Criteria

1. WHEN the system scans directories THEN the system SHALL NOT automatically create folder-based albums
2. WHEN the system completes scanning THEN the system SHALL only save photo metadata to the database
3. WHEN the system uses the scan command THEN the system SHALL call a simplified scan function that returns only photos
4. WHEN the system loads existing photos THEN the system SHALL NOT attempt to load folder-based albums
5. WHEN the system displays the gallery THEN the system SHALL not show folder-based albums in the sidebar

### Requirement 7

**User Story:** As a user, I want to see which folders will be scanned before I start the import, so that I can make informed decisions about my photo library setup.

#### Acceptance Criteria

1. WHEN a user has common folders toggled on THEN the system SHALL display the full paths of the selected folders
2. WHEN a user selects whole computer scan THEN the system SHALL display a warning about scan duration
3. WHEN a user selects a custom folder THEN the system SHALL display the selected folder path
4. WHEN a user changes their selection THEN the system SHALL update the displayed information immediately
5. WHEN a user hovers over folder paths THEN the system SHALL show the complete path in a tooltip if truncated

### Requirement 8

**User Story:** As a user, I want the UI to be responsive and intuitive, so that I can easily understand and use the import options.

#### Acceptance Criteria

1. WHEN the Setup Screen renders THEN the system SHALL use a horizontal layout for folder toggles
2. WHEN the Setup Screen renders THEN the system SHALL use clear, consistent styling for all import options
3. WHEN a user interacts with toggles THEN the system SHALL provide immediate visual feedback
4. WHEN a user selects an option THEN the system SHALL visually indicate the selected option
5. WHEN the import button is disabled THEN the system SHALL visually indicate why it is disabled
