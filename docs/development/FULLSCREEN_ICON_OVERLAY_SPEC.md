# Fullscreen Icon Overlay - Spec Complete

## Summary

Created a complete specification for adding a fullscreen icon overlay to photo thumbnails in the gallery view. This enhancement improves discoverability by providing a clear visual affordance that clicking a photo will open it in fullscreen mode.

## Problem

Users were unclear that clicking on photo thumbnails would open them in fullscreen view. There was no visual indicator or affordance to suggest this interaction was possible.

## Solution

Add a centered fullscreen icon (Maximize2 from lucide-react) that appears on hover over photo thumbnails. The icon features:
- Semi-transparent circular background with backdrop blur for contrast
- Smooth fade-in/fade-out transitions (200ms)
- Centered positioning for maximum discoverability
- Hidden in multi-select mode to avoid confusion
- Hidden during loading/error states
- Consistent behavior across all gallery layouts (grid, masonry, justified)

## Spec Files Created

1. **Requirements** (`.kiro/specs/fullscreen-icon-overlay/requirements.md`)
   - 3 user stories with 15 acceptance criteria
   - Covers visibility, accessibility, and consistency requirements

2. **Design** (`.kiro/specs/fullscreen-icon-overlay/design.md`)
   - Component architecture and integration approach
   - 5 correctness properties for testing
   - Detailed styling and implementation specifications
   - Z-index management and conditional rendering logic

3. **Tasks** (`.kiro/specs/fullscreen-icon-overlay/tasks.md`)
   - 3 main implementation tasks
   - 2 optional testing tasks (marked with *)
   - Clear requirements mapping for each task

## Implementation Approach

The implementation is minimal and focused:
- Single component modification (PhotoThumbnail.tsx)
- No changes to parent components or data models
- Leverages existing hover state management (CSS group/group-hover)
- Uses pointer-events-none to avoid interfering with click handling
- Pure CSS transitions for optimal performance

## Next Steps

To implement this feature:
1. Open `.kiro/specs/fullscreen-icon-overlay/tasks.md`
2. Click "Start task" next to task 1
3. Follow the implementation details in the design document

The implementation should take approximately 15-30 minutes for the core feature.

## Key Design Decisions

- **Icon Choice**: Maximize2 (expand icon) - clear metaphor for fullscreen
- **Position**: Centered - most discoverable, follows industry patterns
- **Visibility**: Hover-only - keeps UI clean when not needed
- **Background**: Semi-transparent with blur - ensures visibility on any photo
- **Size**: 32px icon in 48px touch target - meets accessibility standards
- **Z-Index**: 5 - above image, below badges and checkboxes
