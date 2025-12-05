# Requirements Document

## Introduction

This feature adds camera and lens filtering capabilities to Picasero, allowing users to filter their photo collection by camera make/model and lens information extracted from EXIF metadata. This is particularly useful for photographers who want to analyze their gear usage or find photos taken with specific equipment.

## Glossary

- **Camera Make**: The manufacturer of the camera (e.g., Canon, Nikon, Sony)
- **Camera Model**: The specific camera model (e.g., Canon EOS R5, Nikon D850)
- **Lens Model**: The specific lens used (e.g., Canon RF 24-70mm f/2.8L)
- **EXIF Metadata**: Embedded data in photos containing camera and shooting information
- **Gear Statistics**: Aggregated data showing camera and lens usage across the library

## Requirements

### Requirement 1

**User Story:** As a user, I want to filter photos by camera make, so that I can see all photos taken with cameras from a specific manufacturer.

#### Acceptance Criteria

1. WHEN the system indexes a photo THEN it SHALL extract camera make from EXIF metadata
2. WHEN a user opens the camera filter THEN the system SHALL display all available camera makes
3. WHEN a user selects a camera make THEN the system SHALL display only photos from that manufacturer
4. WHEN no camera make is found in EXIF THEN the system SHALL categorize the photo as "Unknown Camera"
5. WHEN the camera filter is active THEN the system SHALL show the count of matching photos

### Requirement 2

**User Story:** As a user, I want to filter photos by camera model, so that I can see photos taken with a specific camera body.

#### Acceptance Criteria

1. WHEN the system indexes a photo THEN it SHALL extract camera model from EXIF metadata
2. WHEN a user selects a camera make THEN the system SHALL show available models from that manufacturer
3. WHEN a user selects a camera model THEN the system SHALL display only photos from that specific camera
4. WHEN multiple camera models are selected THEN the system SHALL display photos from any selected model
5. WHEN a camera model filter is active THEN the system SHALL display the model name in the filter bar

### Requirement 3

**User Story:** As a user, I want to filter photos by lens, so that I can see all photos taken with a specific lens.

#### Acceptance Criteria

1. WHEN the system indexes a photo THEN it SHALL extract lens model from EXIF metadata
2. WHEN a user opens the lens filter THEN the system SHALL display all available lenses
3. WHEN a user selects a lens THEN the system SHALL display only photos taken with that lens
4. WHEN no lens information is found THEN the system SHALL categorize the photo as "Unknown Lens"
5. WHEN the lens filter is active THEN the system SHALL show the count of matching photos

### Requirement 4

**User Story:** As a user, I want to see camera and lens statistics, so that I can understand my gear usage patterns.

#### Acceptance Criteria

1. WHEN a user views gear statistics THEN the system SHALL show photo counts for each camera
2. WHEN viewing gear statistics THEN the system SHALL show photo counts for each lens
3. WHEN displaying statistics THEN the system SHALL sort by usage (most used first)
4. WHEN a user clicks a camera or lens in statistics THEN the system SHALL apply that filter
5. WHEN statistics are displayed THEN the system SHALL show percentage of total library for each item

### Requirement 5

**User Story:** As a user, I want to combine camera/lens filters with other filters, so that I can perform complex searches.

#### Acceptance Criteria

1. WHEN camera and date filters are active THEN the system SHALL display photos matching both criteria
2. WHEN camera and location filters are active THEN the system SHALL display photos matching both criteria
3. WHEN multiple filters are active THEN the system SHALL show all active filters in the filter bar
4. WHEN a user clears one filter THEN the system SHALL maintain other active filters
5. WHEN all filters are cleared THEN the system SHALL display the complete photo library

### Requirement 6

**User Story:** As a user, I want camera and lens information displayed in photo details, so that I can see what gear was used for any photo.

#### Acceptance Criteria

1. WHEN viewing a photo in fullscreen THEN the system SHALL display camera make and model in EXIF panel
2. WHEN viewing a photo in fullscreen THEN the system SHALL display lens model in EXIF panel
3. WHEN camera information is missing THEN the system SHALL display "Unknown Camera"
4. WHEN lens information is missing THEN the system SHALL display "Unknown Lens"
5. WHEN viewing photo thumbnails THEN the system SHALL optionally show camera icon badge for filtered views
