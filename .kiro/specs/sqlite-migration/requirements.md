# Requirements Document

## Introduction

This feature migrates Picasero's data storage from JSON files to SQLite database for improved performance, scalability, and query capabilities. The migration supports large photo libraries (100,000+ photos) with face detection, object detection, and activity tagging features.

## Glossary

- **SQLite**: Embedded relational database engine that stores data in a single file
- **Migration**: Process of converting existing JSON data to SQLite format
- **Schema**: Database structure definition (tables, columns, indexes)
- **Transaction**: Atomic database operation that either completes fully or rolls back
- **Index**: Database structure that speeds up queries on specific columns
- **Foreign Key**: Database constraint that maintains referential integrity between tables

## Requirements

### Requirement 1

**User Story:** As a developer, I want to migrate photo data from JSON to SQLite, so that the application can handle large photo libraries efficiently.

#### Acceptance Criteria

1. WHEN the application starts THEN it SHALL check if SQLite database exists
2. WHEN SQLite database does not exist THEN the system SHALL create it with the correct schema
3. WHEN JSON photo index exists and SQLite is empty THEN the system SHALL migrate all photo data
4. WHEN migration completes THEN the system SHALL verify data integrity
5. WHEN migration fails THEN the system SHALL preserve original JSON files and report the error

### Requirement 2

**User Story:** As a user, I want photo queries to be fast, so that I can browse and filter large libraries without delays.

#### Acceptance Criteria

1. WHEN loading the photo index THEN the system SHALL complete in under 100ms for 100,000 photos
2. WHEN filtering photos by date THEN the system SHALL return results in under 50ms
3. WHEN filtering photos by location THEN the system SHALL return results in under 50ms
4. WHEN searching photos THEN the system SHALL return results in under 100ms
5. WHEN adding a new photo THEN the system SHALL insert it in under 10ms

### Requirement 3

**User Story:** As a user, I want face detection data to be stored efficiently, so that I can quickly find photos of specific people.

#### Acceptance Criteria

1. WHEN storing face detections THEN the system SHALL link them to photos via foreign keys
2. WHEN querying faces by person THEN the system SHALL return results in under 50ms
3. WHEN adding face tags THEN the system SHALL update the database in under 10ms
4. WHEN deleting a photo THEN the system SHALL cascade delete all associated face detections
5. WHEN loading a photo's faces THEN the system SHALL include all detection metadata

### Requirement 4

**User Story:** As a user, I want object detection data to be stored efficiently, so that I can quickly filter photos by content.

#### Acceptance Criteria

1. WHEN storing object detections THEN the system SHALL link them to photos via foreign keys
2. WHEN filtering by object class THEN the system SHALL return results in under 50ms for 100,000 photos
3. WHEN adding object tags THEN the system SHALL update the database in under 10ms
4. WHEN deleting a photo THEN the system SHALL cascade delete all associated object detections
5. WHEN querying objects by class THEN the system SHALL use indexes for fast lookup

### Requirement 5

**User Story:** As a user, I want albums to be stored in the database, so that album operations are fast and reliable.

#### Acceptance Criteria

1. WHEN creating an album THEN the system SHALL store it in SQLite
2. WHEN adding photos to an album THEN the system SHALL use a junction table for many-to-many relationships
3. WHEN querying album photos THEN the system SHALL return results in under 50ms
4. WHEN deleting an album THEN the system SHALL remove album-photo associations but preserve photos
5. WHEN a photo is deleted THEN the system SHALL remove it from all albums

### Requirement 6

**User Story:** As a developer, I want the database schema to support future features, so that we can extend functionality without major migrations.

#### Acceptance Criteria

1. WHEN designing the schema THEN it SHALL support extensibility through additional tables
2. WHEN adding new metadata fields THEN the system SHALL use ALTER TABLE without data loss
3. WHEN schema changes are needed THEN the system SHALL support versioned migrations
4. WHEN the database opens THEN the system SHALL check and apply pending migrations
5. WHEN migrations fail THEN the system SHALL roll back to the previous schema version

### Requirement 7

**User Story:** As a user, I want my data to be safe during migration, so that I don't lose any photos or metadata.

#### Acceptance Criteria

1. WHEN migration starts THEN the system SHALL create a backup of JSON files
2. WHEN migration is in progress THEN the system SHALL show progress indicators
3. WHEN migration completes successfully THEN the system SHALL verify record counts match
4. WHEN migration fails THEN the system SHALL restore from backup and report the error
5. WHEN migration completes THEN the system SHALL keep JSON files as backup until user confirms

### Requirement 8

**User Story:** As a user, I want settings to remain in JSON format, so that they are easy to edit and backup.

#### Acceptance Criteria

1. WHEN storing settings THEN the system SHALL use JSON files
2. WHEN storing small configuration data THEN the system SHALL use JSON files
3. WHEN storing large queryable data THEN the system SHALL use SQLite
4. WHEN the application starts THEN it SHALL load settings from JSON
5. WHEN settings change THEN the system SHALL save them to JSON immediately

### Requirement 9

**User Story:** As a developer, I want database operations to be transactional, so that data remains consistent even if operations fail.

#### Acceptance Criteria

1. WHEN performing multiple related updates THEN the system SHALL use transactions
2. WHEN a transaction fails THEN the system SHALL roll back all changes
3. WHEN adding a photo with detections THEN the system SHALL insert all data atomically
4. WHEN deleting a photo THEN the system SHALL remove all related data atomically
5. WHEN concurrent operations occur THEN the system SHALL handle them safely with proper locking

### Requirement 10

**User Story:** As a user, I want the database to be optimized for common queries, so that the application remains responsive.

#### Acceptance Criteria

1. WHEN querying by date THEN the system SHALL use indexes on year and month columns
2. WHEN querying by location THEN the system SHALL use indexes on country columns
3. WHEN querying by object class THEN the system SHALL use indexes on class_name columns
4. WHEN querying by person THEN the system SHALL use indexes on person_id columns
5. WHEN the database grows large THEN the system SHALL maintain query performance through proper indexing
