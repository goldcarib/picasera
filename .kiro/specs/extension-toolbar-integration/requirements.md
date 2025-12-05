# Requirements Document: Extension Toolbar Integration

## Introduction

This feature adds a dedicated extension toolbar button that provides easy access to installed extensions for both the main gallery view and the fullscreen photo viewer. This solves the current issue where extensions are not appearing in context menus, providing an alternative and more reliable way for users to access extension functionality.

## Glossary

- **Extension**: A plugin that adds functionality to Picasera through the extension system
- **Toolbar Button**: A clickable icon in the application toolbar that triggers an action
- **Extension Menu**: A dropdown menu showing available extensions and their actions
- **UI Hook**: An extension integration point that defines where and how an extension appears in the UI
- **Gallery View**: The main view showing a grid of photos
- **Fullscreen Viewer**: The view showing a single photo at full resolution
- **Selected Photos**: Photos that the user has selected in multi-select mode
- **Current Photo**: The photo currently being viewed in fullscreen mode

## Requirements

### Requirement 1: Extension Toolbar Button in Gallery View

**User Story:** As a user browsing my photo gallery, I want a toolbar button that shows available extensions, so that I can easily apply extension actions to my selected photos.

#### Acceptance Criteria

1. WHEN viewing the gallery THEN the system SHALL display an extension toolbar button in the header
2. WHEN no extensions are installed THEN the system SHALL hide the extension toolbar button
3. WHEN extensions are installed but none support gallery actions THEN the system SHALL hide the extension toolbar button
4. WHEN the user clicks the extension button THEN the system SHALL display a dropdown menu with available extensions
5. WHEN no photos are selected THEN the system SHALL disable extension actions that require photo selection

### Requirement 2: Extension Toolbar Button in Fullscreen Viewer

**User Story:** As a user viewing a photo in fullscreen mode, I want a toolbar button that shows available extensions, so that I can apply extension actions to the current photo.

#### Acceptance Criteria

1. WHEN viewing a photo in fullscreen THEN the system SHALL display an extension toolbar button in the viewer header
2. WHEN no extensions are installed THEN the system SHALL hide the extension toolbar button
3. WHEN extensions are installed but none support viewer actions THEN the system SHALL hide the extension toolbar button
4. WHEN the user clicks the extension button THEN the system SHALL display a dropdown menu with available extensions
5. WHEN an extension action is triggered THEN the system SHALL pass the current photo to the extension

### Requirement 3: Extension Menu Display

**User Story:** As a user, I want to see a clear list of available extensions with their icons and names, so that I can choose which extension to use.

#### Acceptance Criteria

1. WHEN the extension menu opens THEN the system SHALL display each extension's icon
2. WHEN the extension menu opens THEN the system SHALL display each extension's name
3. WHEN an extension has multiple actions THEN the system SHALL group them under the extension name
4. WHEN hovering over an extension action THEN the system SHALL highlight it
5. WHEN an extension is disabled THEN the system SHALL show it as grayed out with a disabled indicator

### Requirement 4: Extension Action Execution

**User Story:** As a user, I want to trigger extension actions from the toolbar menu, so that I can process my photos with installed extensions.

#### Acceptance Criteria

1. WHEN a user selects an extension action from the gallery menu THEN the system SHALL pass all selected photo paths to the extension
2. WHEN a user selects an extension action from the viewer menu THEN the system SHALL pass the current photo path to the extension
3. WHEN an extension action is triggered THEN the system SHALL show a loading indicator
4. WHEN an extension completes successfully THEN the system SHALL show a success notification
5. WHEN an extension fails THEN the system SHALL show an error message with details

### Requirement 5: Extension Filtering by Context

**User Story:** As a user, I want to see only relevant extensions for my current context, so that I'm not overwhelmed with irrelevant options.

#### Acceptance Criteria

1. WHEN in gallery view THEN the system SHALL show only extensions with gallery_view or gallery_toolbar hooks
2. WHEN in fullscreen viewer THEN the system SHALL show only extensions with viewer_toolbar hooks
3. WHEN an extension supports multiple contexts THEN the system SHALL show it in all relevant menus
4. WHEN an extension requires multiple photos but only one is selected THEN the system SHALL disable that extension action
5. WHEN an extension requires photo selection but none are selected THEN the system SHALL disable that extension action

### Requirement 6: Visual Feedback and State

**User Story:** As a user, I want clear visual feedback about extension availability and state, so that I understand what actions are available.

#### Acceptance Criteria

1. WHEN extensions are available THEN the system SHALL show the extension button with a normal appearance
2. WHEN an extension is processing THEN the system SHALL show a loading spinner on the extension button
3. WHEN the extension menu is open THEN the system SHALL highlight the extension button
4. WHEN an extension action is disabled THEN the system SHALL show it with reduced opacity and a disabled cursor
5. WHEN hovering over a disabled action THEN the system SHALL show a tooltip explaining why it's disabled

### Requirement 7: Keyboard Accessibility

**User Story:** As a user who prefers keyboard navigation, I want to access extensions via keyboard shortcuts, so that I can work efficiently without using the mouse.

#### Acceptance Criteria

1. WHEN the user presses a keyboard shortcut THEN the system SHALL open the extension menu
2. WHEN the extension menu is open THEN the system SHALL allow arrow key navigation
3. WHEN an extension action is focused THEN the system SHALL allow Enter key to trigger it
4. WHEN the extension menu is open THEN the system SHALL allow Escape key to close it
5. WHEN the extension menu closes THEN the system SHALL return focus to the previous element

### Requirement 8: Extension Icon Display

**User Story:** As a user, I want to see extension icons in the menu, so that I can quickly identify extensions visually.

#### Acceptance Criteria

1. WHEN an extension has a custom icon THEN the system SHALL display it in the menu
2. WHEN an extension has no custom icon THEN the system SHALL display a default extension icon
3. WHEN an extension icon fails to load THEN the system SHALL display a fallback icon
4. WHEN displaying extension icons THEN the system SHALL size them consistently at 20x20 pixels
5. WHEN an extension is disabled THEN the system SHALL display its icon with reduced opacity

### Requirement 9: Multi-Photo Selection Support

**User Story:** As a user with multiple photos selected, I want to apply extension actions to all selected photos at once, so that I can batch process efficiently.

#### Acceptance Criteria

1. WHEN multiple photos are selected THEN the system SHALL pass all selected photo paths to the extension
2. WHEN an extension processes multiple photos THEN the system SHALL show progress for each photo
3. WHEN processing multiple photos THEN the system SHALL allow the user to cancel the operation
4. WHEN some photos fail processing THEN the system SHALL continue with remaining photos and report failures
5. WHEN all photos are processed THEN the system SHALL show a summary of successes and failures

### Requirement 10: Extension State Synchronization

**User Story:** As a user, I want the extension menu to stay up-to-date when extensions are installed or removed, so that I always see current options.

#### Acceptance Criteria

1. WHEN an extension is installed THEN the system SHALL update the extension menu without requiring app restart
2. WHEN an extension is uninstalled THEN the system SHALL remove it from the extension menu immediately
3. WHEN an extension is enabled THEN the system SHALL show it in the extension menu
4. WHEN an extension is disabled THEN the system SHALL hide it from the extension menu or show it as disabled
5. WHEN extension settings change THEN the system SHALL update the extension menu to reflect changes

## Requirements Summary

This feature provides a reliable, user-friendly way to access extensions through dedicated toolbar buttons in both gallery and viewer contexts. It solves the current context menu integration issues by providing an alternative access method that is more visible and easier to maintain.

The implementation focuses on:
- Clear visual presentation of available extensions
- Context-aware filtering of extension actions
- Proper handling of single and multi-photo selections
- Real-time updates when extensions change
- Comprehensive error handling and user feedback
