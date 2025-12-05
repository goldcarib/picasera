# Requirements Document: Location-Based Photo Filtering

## Introduction

This feature enables users to filter their photo library by geographic location (country) based on GPS coordinates embedded in photo EXIF data. Users can quickly find photos taken in specific countries, making it easier to organize and browse travel photos.

## Glossary

- **System**: Picasero photo management application
- **GPS Coordinates**: Latitude and longitude values stored in photo EXIF data
- **Reverse Geocoding**: Process of converting GPS coordinates to human-readable location names
- **Country Code**: ISO 3166-1 alpha-2 two-letter country code (e.g., "US", "FR", "JP")
- **Location Cache**: Local storage of GPS-to-country mappings to avoid repeated lookups
- **Photo Index**: JSON file storing photo metadata including location information

## Requirements

### Requirement 1

**User Story:** As a user, I want to see which country each photo was taken in, so that I can understand the geographic distribution of my photo library.

#### Acceptance Criteria

1. WHEN the System extracts EXIF data from a photo with GPS coordinates, THEN the System SHALL determine the country where the photo was taken
2. WHEN the System displays photo information, THEN the System SHALL show the country name if available
3. WHEN a photo lacks GPS coordinates, THEN the System SHALL handle it gracefully without errors
4. WHEN the System processes GPS coordinates, THEN the System SHALL use offline reverse geocoding to avoid network dependencies
5. WHEN the System encounters invalid GPS coordinates, THEN the System SHALL log the error and continue processing other photos

### Requirement 2

**User Story:** As a user, I want to filter my photos by country, so that I can quickly view all photos from a specific location.

#### Acceptance Criteria

1. WHEN the user opens the filter panel, THEN the System SHALL display a country filter dropdown
2. WHEN the System populates the country dropdown, THEN the System SHALL include only countries present in the user's photo library
3. WHEN the user selects a country from the dropdown, THEN the System SHALL display only photos taken in that country
4. WHEN the user selects a country, THEN the System SHALL show the count of photos from that country
5. WHEN the user clears the country filter, THEN the System SHALL display all photos again

### Requirement 3

**User Story:** As a user, I want the location extraction to be fast and not require internet connectivity, so that I can use the feature offline.

#### Acceptance Criteria

1. WHEN the System performs reverse geocoding, THEN the System SHALL use an embedded offline database
2. WHEN the System looks up a country for GPS coordinates, THEN the System SHALL complete the lookup in under 10 milliseconds
3. WHEN the System has previously looked up coordinates, THEN the System SHALL use cached results to improve performance
4. WHEN the System processes a large photo library, THEN the System SHALL extract location data in parallel to minimize processing time
5. WHEN the System stores location data, THEN the System SHALL persist it in the photo index for future sessions

### Requirement 4

**User Story:** As a user, I want to re-extract location data for my existing photos, so that I can add country information to photos that were indexed before this feature existed.

#### Acceptance Criteria

1. WHEN the user triggers location re-indexing from Settings, THEN the System SHALL extract country data for all photos with GPS coordinates
2. WHEN the System re-indexes locations, THEN the System SHALL show progress updates to the user
3. WHEN the System re-indexes locations, THEN the System SHALL run in the background without blocking the UI
4. WHEN location re-indexing completes, THEN the System SHALL save the updated photo index
5. WHEN location re-indexing encounters errors, THEN the System SHALL log them and continue processing remaining photos

### Requirement 5

**User Story:** As a user, I want the location filter to work seamlessly with other filters, so that I can combine country filtering with date and color filters.

#### Acceptance Criteria

1. WHEN the user applies both country and date filters, THEN the System SHALL display photos matching both criteria
2. WHEN the user applies both country and color filters, THEN the System SHALL display photos matching both criteria
3. WHEN the user applies country, date, and color filters together, THEN the System SHALL display photos matching all three criteria
4. WHEN the user clears one filter while others are active, THEN the System SHALL maintain the remaining active filters
5. WHEN the System applies multiple filters, THEN the System SHALL update the photo count to reflect the filtered results

### Requirement 6

**User Story:** As a user, I want to see how many photos I have from each country, so that I can understand my photo collection's geographic distribution.

#### Acceptance Criteria

1. WHEN the System displays the country dropdown, THEN the System SHALL show the photo count next to each country name
2. WHEN the user hovers over a country in the dropdown, THEN the System SHALL display the country name and photo count
3. WHEN the System calculates country statistics, THEN the System SHALL count only photos with valid GPS coordinates
4. WHEN the photo library changes, THEN the System SHALL update country counts accordingly
5. WHEN no photos have GPS coordinates, THEN the System SHALL display a message indicating location filtering is unavailable

### Requirement 7

**User Story:** As a developer, I want the location data to be stored efficiently, so that the application remains performant with large photo libraries.

#### Acceptance Criteria

1. WHEN the System stores country data, THEN the System SHALL add a country field to the Photo struct
2. WHEN the System saves the photo index, THEN the System SHALL include country information in the JSON format
3. WHEN the System loads the photo index, THEN the System SHALL parse country information for each photo
4. WHEN the System filters by country, THEN the System SHALL use client-side filtering without additional backend calls
5. WHEN the System caches GPS lookups, THEN the System SHALL store the cache in a separate file to avoid bloating the photo index
