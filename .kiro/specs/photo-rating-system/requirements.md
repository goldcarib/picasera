# Requirements Document

## Introduction

Users need a way to rate their photos using a star rating system (1-5 stars) to quickly identify their best photos and filter their library by quality. This feature allows users to rate photos individually or in batches, and filter the gallery to show only photos with specific ratings.

## Glossary

- **Rating**: A 1-5 star score assigned to a photo by the user
- **Star Rating Widget**: The UI component showing 5 stars that can be clicked to set a rating
- **Rating Filter**: The toolbar filter that allows filtering photos by star rating
- **Hover Rating**: The ability to rate a photo by hovering over it in the gallery
- **Unrated**: A photo with no rating assigned (null/0 stars)

## Requirements

### Requirement 1

**User Story:** As a user, I want to rate my photos with 1-5 stars, so that I can mark my favorite photos and organize them by quality.

#### Acceptance Criteria

1. WHEN a user hovers over a photo in the gallery THEN the system SHALL display a star rating widget overlay
2. WHEN a user clicks on a star THEN the system SHALL set the rating to that star level (1-5)
3. WHEN a rating is set THEN the system SHALL save it to the database immediately
4. WHEN a photo has a rating THEN the system SHALL display the rating persistently on the photo thumbnail
5. WHEN a user clicks the same star level again THEN the system SHALL remove the rating (set to unrated)

### Requirement 2

**User Story:** As a user, I want to see and change ratings in the fullscreen viewer, so that I can rate photos while reviewing them one by one.

#### Acceptance Criteria

1. WHEN viewing a photo in fullscreen THEN the system SHALL display the current rating prominently
2. WHEN a user clicks on a star in fullscreen THEN the system SHALL update the rating immediately
3. WHEN navigating between photos THEN the system SHALL show the correct rating for each photo
4. WHEN a rating is changed in fullscreen THEN the system SHALL update the gallery thumbnail immediately
5. WHEN keyboard shortcuts are used THEN the system SHALL allow rating with number keys 1-5 and 0 for unrated

### Requirement 3

**User Story:** As a user, I want to filter photos by star rating, so that I can view only my best photos or photos of a specific quality level.

#### Acceptance Criteria

1. WHEN a user clicks the rating filter button THEN the system SHALL show rating filter options
2. WHEN a user selects "5 stars only" THEN the system SHALL show only photos with 5-star ratings
3. WHEN a user selects "4+ stars" THEN the system SHALL show photos with 4 or 5 stars
4. WHEN a user selects "3+ stars" THEN the system SHALL show photos with 3, 4, or 5 stars
5. WHEN a rating filter is active THEN the system SHALL show a filter chip indicating the active rating filter

### Requirement 4

**User Story:** As a user, I want to rate multiple photos at once, so that I can efficiently organize large batches of photos.

#### Acceptance Criteria

1. WHEN multiple photos are selected THEN the context menu SHALL show "Set Rating" option
2. WHEN "Set Rating" is selected THEN the system SHALL show a rating picker dialog
3. WHEN a rating is chosen in batch mode THEN the system SHALL apply it to all selected photos
4. WHEN batch rating completes THEN the system SHALL update all affected photo thumbnails
5. WHEN batch rating fails for some photos THEN the system SHALL show which photos succeeded and which failed

### Requirement 5

**User Story:** As a user, I want to see rating statistics, so that I can understand how I've rated my photo library.

#### Acceptance Criteria

1. WHEN viewing the library THEN the system SHALL show a count of photos at each rating level
2. WHEN a rating filter is applied THEN the system SHALL show how many photos match
3. WHEN in settings THEN the system SHALL show rating distribution statistics
4. WHEN hovering over rating stats THEN the system SHALL show percentage of total library
5. WHEN clicking on a rating stat THEN the system SHALL filter to that rating level

### Requirement 6

**User Story:** As a user, I want ratings to be searchable, so that I can find highly-rated photos using the search field.

#### Acceptance Criteria

1. WHEN searching for "5 stars" or "rating:5" THEN the system SHALL return all 5-star photos
2. WHEN searching for "4+ stars" or "rating:4+" THEN the system SHALL return photos with 4 or 5 stars
3. WHEN searching for "unrated" THEN the system SHALL return photos with no rating
4. WHEN combining rating search with other terms THEN the system SHALL apply all filters together
5. WHEN search results are displayed THEN the system SHALL show the rating for each photo

### Requirement 7

**User Story:** As a user, I want ratings to be visually clear and accessible, so that I can quickly identify photo quality at a glance.

#### Acceptance Criteria

1. WHEN viewing thumbnails THEN the system SHALL display ratings with filled gold stars
2. WHEN a photo is unrated THEN the system SHALL show empty star outlines or no stars
3. WHEN hovering over a rating THEN the system SHALL highlight the stars being hovered
4. WHEN stars are displayed THEN the system SHALL use sufficient contrast for visibility
5. WHEN in dark mode THEN the system SHALL use appropriate star colors for readability

### Requirement 8

**User Story:** As a developer, I want ratings stored efficiently in the database, so that filtering and sorting by rating is fast.

#### Acceptance Criteria

1. WHEN a rating is saved THEN the system SHALL store it as an integer (0-5) in the photos table
2. WHEN querying photos by rating THEN the system SHALL use indexed database queries
3. WHEN loading photos THEN the system SHALL include rating data without additional queries
4. WHEN sorting by rating THEN the system SHALL use database-level sorting for performance
5. WHEN a photo is deleted THEN the system SHALL automatically remove the rating data
