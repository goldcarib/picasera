# Requirements Document

## Introduction

Users need a way to manually organize and categorize their photos using custom tags and categories. This feature allows users to add descriptive keywords and organize them into categories, making photos easily searchable and filterable.

## Glossary

- **Tag**: A keyword or label attached to a photo (e.g., "vacation", "family", "sunset")
- **Category**: A grouping mechanism for related tags (e.g., "Events", "People", "Themes")
- **Tag Editor**: The UI dialog for adding/editing tags on photos
- **Search Index**: The system that makes tags searchable from the main search field

## Requirements

### Requirement 1

**User Story:** As a user, I want to add custom tags to my photos, so that I can organize them with my own keywords and find them easily later.

#### Acceptance Criteria

1. WHEN a user right-clicks on a photo THEN the system SHALL display a context menu with an "Edit Tags" option
2. WHEN a user selects "Edit Tags" THEN the system SHALL open a tag editor dialog showing the current tags for that photo
3. WHEN a user enters comma-separated tags in the editor THEN the system SHALL parse and save each tag individually
4. WHEN tags are saved THEN the system SHALL persist them to the database immediately
5. WHEN the tag editor closes THEN the system SHALL update the UI to reflect the new tags

### Requirement 2

**User Story:** As a user, I want to organize my tags into categories, so that I can maintain a structured tagging system.

#### Acceptance Criteria

1. WHEN a user adds a tag THEN the system SHALL allow optionally assigning it to a category
2. WHEN a user creates a new category THEN the system SHALL save it for reuse on other photos
3. WHEN displaying tags THEN the system SHALL show the category alongside each tag
4. WHEN a user selects a category THEN the system SHALL show all tags within that category
5. WHEN a category is deleted THEN the system SHALL preserve the tags but remove the category assignment

### Requirement 3

**User Story:** As a user, I want to search for photos by tags, so that I can quickly find photos with specific keywords.

#### Acceptance Criteria

1. WHEN a user types in the main search field THEN the system SHALL search both filenames and tags
2. WHEN a search matches a tag THEN the system SHALL return all photos with that tag
3. WHEN a search matches a category THEN the system SHALL return all photos with tags in that category
4. WHEN displaying search results THEN the system SHALL highlight which tags matched the search
5. WHEN a user clears the search THEN the system SHALL return to showing all photos

### Requirement 4

**User Story:** As a user, I want tag suggestions while typing, so that I can reuse existing tags and maintain consistency.

#### Acceptance Criteria

1. WHEN a user types in the tag editor THEN the system SHALL show autocomplete suggestions from existing tags
2. WHEN multiple tags match THEN the system SHALL rank suggestions by frequency of use
3. WHEN a user selects a suggestion THEN the system SHALL add the complete tag
4. WHEN a tag already exists on the photo THEN the system SHALL not suggest it again
5. WHEN no tags match THEN the system SHALL allow creating a new tag

### Requirement 5

**User Story:** As a user, I want to edit tags on multiple photos at once, so that I can efficiently organize large batches of photos.

#### Acceptance Criteria

1. WHEN multiple photos are selected THEN the context menu SHALL show "Edit Tags" for batch editing
2. WHEN batch editing tags THEN the system SHALL show tags common to all selected photos
3. WHEN a user adds a tag in batch mode THEN the system SHALL add it to all selected photos
4. WHEN a user removes a tag in batch mode THEN the system SHALL remove it from all selected photos
5. WHEN batch editing completes THEN the system SHALL update all affected photos in the database

### Requirement 6

**User Story:** As a user, I want to see which tags are applied to a photo, so that I can understand how it's organized without opening the editor.

#### Acceptance Criteria

1. WHEN hovering over a photo THEN the system SHALL display a tooltip showing applied tags
2. WHEN viewing a photo in fullscreen THEN the system SHALL show tags in the info panel
3. WHEN tags are displayed THEN the system SHALL show both the tag name and category
4. WHEN a photo has no tags THEN the system SHALL indicate this clearly
5. WHEN tags are too numerous to display THEN the system SHALL show a count (e.g., "+5 more")

### Requirement 7

**User Story:** As a user, I want to filter photos by tags, so that I can view only photos with specific keywords.

#### Acceptance Criteria

1. WHEN a user clicks on a tag THEN the system SHALL filter to show only photos with that tag
2. WHEN multiple tags are selected THEN the system SHALL show photos matching ANY of the tags (OR logic)
3. WHEN a tag filter is active THEN the system SHALL show a filter chip indicating the active tag
4. WHEN a user removes a tag filter THEN the system SHALL return to showing all photos
5. WHEN combining tag filters with other filters THEN the system SHALL apply all filters together (AND logic between filter types)

### Requirement 8

**User Story:** As a developer, I want tags stored efficiently in the database, so that searching and filtering remain fast with large photo libraries.

#### Acceptance Criteria

1. WHEN tags are saved THEN the system SHALL store them in a normalized database table
2. WHEN querying photos by tag THEN the system SHALL use indexed database queries
3. WHEN loading photos THEN the system SHALL efficiently join tag data
4. WHEN a tag is used on many photos THEN the system SHALL store the tag name only once
5. WHEN deleting a photo THEN the system SHALL clean up orphaned tag associations
