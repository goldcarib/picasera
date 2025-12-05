# Requirements Document: Folder-Based Albums

## Introduction

This feature enhances the album system to automatically create albums from folder structures when users scan directories. It introduces hierarchical album relationships (parent/child) to mirror the folder structure, allowing users to organize photos naturally based on their existing file system organization.

## Glossary

- **Album**: A virtual collection of photo references that does not modify the original files
- **Folder-Based Album**: An album automatically created from a directory in the file system
- **Parent Album**: An album that contains one or more child albums
- **Child Album**: An album that belongs to a parent album
- **Album Hierarchy**: The tree structure of parent-child album relationships
- **Photo Library**: The root directory being scanned for photos
- **Subfolder**: A directory contained within another directory

## Requirements

### Requirement 1: Automatic Album Creation from Folders

**User Story:** As a user, I want albums to be automatically created from my folder structure when I scan a directory, so that my existing organization is preserved in the application.

#### Acceptance Criteria

1. WHEN a user scans a directory THEN the system SHALL create an album for each subfolder that contains photos
2. WHEN a subfolder contains no photos directly but has subfolders with photos THEN the system SHALL create an album for that folder as a parent album
3. WHEN an album is created from a folder THEN the system SHALL use the folder name as the album name
4. WHEN multiple folders have the same name in different paths THEN the system SHALL create unique albums with disambiguated names
5. WHEN a folder contains both photos and subfolders THEN the system SHALL add the photos to the parent album and create child albums for the subfolders

### Requirement 2: Hierarchical Album Structure

**User Story:** As a user, I want to see parent-child relationships between albums that mirror my folder structure, so that I can navigate my photos hierarchically.

#### Acceptance Criteria

1. WHEN an album has child albums THEN the system SHALL store the parent-child relationship
2. WHEN displaying albums THEN the system SHALL show child albums nested under their parent albums
3. WHEN a parent album is collapsed THEN the system SHALL hide its child albums from view
4. WHEN a parent album is expanded THEN the system SHALL display its child albums indented beneath it
5. WHEN a user selects a parent album THEN the system SHALL display only photos directly in that album, not photos from child albums

### Requirement 3: Album Display and Navigation

**User Story:** As a user, I want to easily navigate between parent and child albums, so that I can browse my hierarchical photo organization.

#### Acceptance Criteria

1. WHEN viewing the album list THEN the system SHALL display a visual indicator for albums that have children
2. WHEN a user clicks on a parent album indicator THEN the system SHALL toggle the expansion state of that album
3. WHEN child albums are visible THEN the system SHALL display them with visual indentation to show hierarchy
4. WHEN a user selects any album THEN the system SHALL filter the gallery to show only photos in that specific album
5. WHEN displaying album photo counts THEN the system SHALL show only the direct photo count, not including child album photos

### Requirement 4: Folder Path Mapping

**User Story:** As a user, I want the system to maintain the relationship between albums and their source folders, so that the organization remains consistent with my file system.

#### Acceptance Criteria

1. WHEN an album is created from a folder THEN the system SHALL store the source folder path
2. WHEN a folder structure changes and a rescan occurs THEN the system SHALL update album relationships to match the new structure
3. WHEN a folder is renamed THEN the system SHALL update the corresponding album name on rescan
4. WHEN a folder is deleted THEN the system SHALL mark the corresponding album as orphaned but preserve it
5. WHEN new subfolders are added THEN the system SHALL create new child albums on rescan

### Requirement 5: Manual Album Compatibility

**User Story:** As a user, I want to continue creating manual albums alongside folder-based albums, so that I have flexibility in organization.

#### Acceptance Criteria

1. WHEN a user creates a manual album THEN the system SHALL distinguish it from folder-based albums
2. WHEN displaying albums THEN the system SHALL show both manual and folder-based albums in the same list
3. WHEN a manual album is created THEN the system SHALL allow it to have a parent album
4. WHEN a user drags photos to a folder-based album THEN the system SHALL add the photos to that album
5. WHEN a folder-based album is rescanned THEN the system SHALL preserve manually added photos that are not in the source folder

### Requirement 6: Album Metadata and Persistence

**User Story:** As a system administrator, I want album hierarchy and metadata to be persisted reliably, so that user organization is never lost.

#### Acceptance Criteria

1. WHEN albums are created or modified THEN the system SHALL persist the hierarchy to the database
2. WHEN the application restarts THEN the system SHALL restore the complete album hierarchy
3. WHEN an album has a parent THEN the system SHALL store the parent album ID
4. WHEN an album is folder-based THEN the system SHALL store the source folder path
5. WHEN album data is saved THEN the system SHALL maintain referential integrity of parent-child relationships

### Requirement 7: Performance with Large Hierarchies

**User Story:** As a user with a large photo collection, I want the hierarchical album system to perform efficiently, so that navigation remains responsive.

#### Acceptance Criteria

1. WHEN loading albums THEN the system SHALL load the complete hierarchy in under 500ms for up to 1000 albums
2. WHEN expanding or collapsing parent albums THEN the system SHALL update the UI in under 100ms
3. WHEN filtering photos by album THEN the system SHALL apply the filter in under 200ms for up to 10,000 photos
4. WHEN rescanning folders THEN the system SHALL update album hierarchy incrementally without blocking the UI
5. WHEN displaying the album list THEN the system SHALL render efficiently using virtualization for 100+ albums

### Requirement 8: User Feedback and Visibility

**User Story:** As a user, I want clear visual feedback about album hierarchy and folder relationships, so that I understand the organization structure.

#### Acceptance Criteria

1. WHEN an album is folder-based THEN the system SHALL display a folder icon indicator
2. WHEN an album is manually created THEN the system SHALL display a different icon indicator
3. WHEN hovering over a folder-based album THEN the system SHALL show a tooltip with the source folder path
4. WHEN an album has children THEN the system SHALL display the count of child albums
5. WHEN an album is orphaned (folder deleted) THEN the system SHALL display a warning indicator
