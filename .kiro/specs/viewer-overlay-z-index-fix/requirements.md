# Requirements Document

## Introduction

When users activate crop mode or advanced color grading mode in the fullscreen photo viewer, the photo becomes completely obscured by dark purple/black overlays, making it impossible to see the photo being edited. This is a critical usability bug that prevents users from performing basic editing operations.

## Glossary

- **Fullscreen Viewer**: The component that displays a single photo in fullscreen mode with editing controls
- **Crop Overlay**: The UI component that allows users to select a crop region on a photo
- **Color Grading Panel**: The advanced editing panel for color adjustments
- **Z-Index**: CSS property that controls the stacking order of overlapping elements
- **Backdrop**: A semi-transparent overlay layer used to dim background content

## Requirements

### Requirement 1

**User Story:** As a user, I want to see the photo clearly when I activate crop mode, so that I can accurately select the region to crop.

#### Acceptance Criteria

1. WHEN a user activates crop mode THEN the system SHALL display the photo at full visibility with crop selection controls overlaid
2. WHEN the crop overlay is displayed THEN the system SHALL ensure the photo remains visible beneath the selection rectangle
3. WHEN the user drags crop handles THEN the system SHALL maintain photo visibility throughout the interaction
4. WHEN the crop overlay includes a backdrop THEN the system SHALL ensure the backdrop does not obscure the photo being edited

### Requirement 2

**User Story:** As a user, I want to see the photo clearly when I activate advanced color grading, so that I can see the effects of my adjustments in real-time.

#### Acceptance Criteria

1. WHEN a user activates color grading mode THEN the system SHALL display the photo with the color grading panel positioned to not obscure the photo
2. WHEN color adjustments are made THEN the system SHALL show real-time preview of changes on the visible photo
3. WHEN the color grading panel is displayed THEN the system SHALL ensure proper z-index layering so the photo remains visible
4. WHEN the panel includes a backdrop THEN the system SHALL position the backdrop to not cover the photo preview area

### Requirement 3

**User Story:** As a user, I want consistent z-index layering across all viewer modes, so that UI elements appear in a predictable and logical order.

#### Acceptance Criteria

1. WHEN any editing mode is activated THEN the system SHALL maintain a consistent z-index hierarchy across all components
2. WHEN multiple overlays are present THEN the system SHALL ensure each layer is positioned correctly relative to others
3. WHEN the user switches between modes THEN the system SHALL maintain proper layering without visual glitches
4. WHEN backdrops are used THEN the system SHALL ensure they only dim non-editing areas and not the photo itself

### Requirement 4

**User Story:** As a developer, I want clear z-index documentation and constants, so that future changes maintain proper layering.

#### Acceptance Criteria

1. WHEN z-index values are defined THEN the system SHALL use named constants or documented values
2. WHEN new overlays are added THEN the system SHALL follow the established z-index hierarchy
3. WHEN z-index values are changed THEN the system SHALL update documentation to reflect the new hierarchy
4. WHEN reviewing code THEN the system SHALL provide clear comments explaining the layering strategy
