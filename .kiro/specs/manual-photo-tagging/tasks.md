# Implementation Plan

- [x] 1. Create database schema and migration


  - Create `tags` table with id, name, category, usage_count, created_at
  - Create `photo_tags` junction table with photo_path, tag_id, created_at
  - Add CASCADE delete constraints
  - Create indexes for fast queries (photo_path, tag_id, name, category)
  - Write migration function to create tables on app startup
  - _Requirements: 8.1, 8.2, 8.4, 8.5_

- [x] 2. Implement Rust data models and repository ✅


  - ✅ Create `Tag` and `PhotoTag` structs with serde derives
  - ✅ Implement `save_tag()` - insert or update tag
  - ✅ Implement `get_photo_tags()` - retrieve tags for a photo
  - ✅ Implement `save_photo_tags()` - associate tags with photo
  - ✅ Implement `delete_photo_tags()` - remove tag associations
  - ✅ Implement `get_all_tags()` - retrieve all tags for autocomplete
  - ✅ Implement `batch_save_tags()` - batch operations
  - _Requirements: 8.1, 8.3, 8.4_
  - **Status**: Complete - All database methods implemented (lines 1074-1286 in database.rs)

- [x] 3. Create Tauri commands for tag operations ✅


  - ✅ Implement `save_photo_tags_command(photo_path, tags, categories)`
  - ✅ Implement `get_photo_tags_command(photo_path)`
  - ✅ Implement `search_tags_command(query)` for autocomplete
  - ✅ Implement `get_all_tags_command()` for tag list
  - ✅ Implement `batch_save_tags_command(photo_paths, tags_to_add, tags_to_remove)`
  - ✅ Add proper error handling and user-friendly error messages
  - _Requirements: 1.4, 4.1, 5.3, 5.4_
  - **Status**: Complete - All commands created in tag_commands.rs and registered in lib.rs

- [x] 4. Create TypeScript types and store ✅
  - ✅ Add `Tag` and `PhotoTag` interfaces to types/index.ts
  - ✅ Add `tags?: Tag[]` field to Photo interface (TypeScript)
  - ✅ Add `tags: Option<Vec<Tag>>` field to Photo struct (Rust)
  - ✅ Add tag-related state to Zustand store (selectedTags, availableTags)
  - ✅ Add actions: setSelectedTags, addTag, removeTag, loadTags
  - ✅ Add tag command wrappers to useTauri hook
  - ✅ **PERSISTENCE FIX**: Load tags from database in scan_directory_command
  - _Requirements: 1.5, 7.1, 7.3_
  - **Status**: Complete - All TypeScript types, Rust types, store state, and command wrappers implemented
  - **Persistence**: Tags now load from database on app restart (photo_commands.rs line 113)

- [x] 5. Create TagEditorDialog component ✅
  - ✅ Create modal dialog with photo name/count display
  - ✅ Add comma-separated text input for tags
  - ✅ Implement tag parsing (split by comma, trim whitespace, remove duplicates)
  - ✅ Add category dropdown for each tag
  - ✅ Display current tags as removable chips
  - ✅ Add Save and Cancel buttons
  - ✅ Handle single photo and batch editing modes
  - _Requirements: 1.2, 1.3, 2.1, 2.2, 5.2_
  - **Status**: Complete - Full-featured tag editor dialog with all requirements met

- [x] 6. Implement autocomplete in TagEditorDialog ✅
  - ✅ Add autocomplete dropdown below input field
  - ✅ Call `search_tags_command` on input change (debounced 300ms)
  - ✅ Display suggestions ranked by usage_count
  - ✅ Filter out tags already applied to photo
  - ✅ Allow selecting suggestion with click or keyboard
  - ✅ Fixed onBlur interference with suggestion clicks
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_
  - **Status**: Complete - Full autocomplete with keyboard navigation and proper click handling

- [x] 7. Add "Edit Tags" to context menu ✅
  - ✅ Update photo context menu to include "Edit Tags" option
  - ✅ Show "Edit Tags" for single photo selection
  - ✅ Show "Edit Tags (X photos)" for multiple selection
  - ✅ Open TagEditorDialog with appropriate props
  - ✅ Handle save callback to update database and UI
  - _Requirements: 1.1, 5.1_
  - **Status**: Complete - Context menu integration with single and batch mode support

- [x] 8. Create TagChip component ✅


  - ✅ Create reusable chip component for displaying tags
  - ✅ Show tag name and optional category
  - ✅ Add remove button (X) when editable
  - ✅ Add click handler for filtering
  - ✅ Support small and medium sizes
  - ✅ Style with Tailwind (rounded, colored by category)
  - _Requirements: 2.3, 6.3_
  - **Status**: Complete - Full-featured tag chip component
  - **Features**: 6 category colors (People, Places, Events, Things, Activities, Other)
  - **Modes**: Editable (with remove button) and clickable (for filtering)
  - **Sizes**: Small and medium variants with responsive icon sizing

- [x] 9. Add tag display to photo thumbnails ✅


  - ✅ Show tags on hover as tooltip
  - ✅ Display up to 3 tags, show "+N more" if more exist
  - ✅ Include category in parentheses (via TagChip)
  - ✅ Position tooltip in bottom-left corner of thumbnail
  - _Requirements: 6.1, 6.4, 6.5_
  - **Status**: Complete - TagTooltip component created and integrated

- [x] 10. Add tag display to fullscreen viewer ✅
  - ✅ Add tags section to EXIF panel or separate info panel
  - ✅ Display all tags with categories
  - ✅ Make tags clickable to filter
  - ✅ Show "No tags" message when photo has no tags
  - _Requirements: 6.2, 6.3, 6.4_
  - **Status**: Complete - Tags displayed in ExifPanel with TagChip components

- [x] 11. Integrate tags into search functionality ✅
  - ✅ Update search logic to query both filenames and tags
  - ✅ Search tag names (client-side filtering)
  - ✅ Search category names
  - ✅ Combine filename and tag results
  - ✅ Highlight matched tags in results (via matchedTagsByPhoto)
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_
  - **Status**: Complete - Tag search integrated in GalleryView and searchPhotos utility

- [ ] 12. Create TagFilter component
  - Create filter dropdown showing all available tags
  - Group tags by category
  - Allow multi-select (OR logic between tags)
  - Show selected tags as filter chips
  - Add "Clear" button to remove tag filter
  - _Requirements: 7.1, 7.2, 7.3, 7.4_

- [ ] 13. Integrate TagFilter into GalleryView
  - Add TagFilter to filter bar
  - Connect to Zustand store (selectedTags state)
  - Update useFilteredPhotos hook to filter by tags
  - Combine tag filter with other filters (AND logic)
  - Show tag filter chips with remove buttons
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5_

- [ ] 14. Implement batch tag editing
  - Load common tags when multiple photos selected
  - Show "Common to all" section in dialog
  - Show "Add to all" and "Remove from all" buttons
  - Call batch_save_tags_command with photo paths
  - Update all affected photos in store
  - Show progress indicator for large batches
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 15. Add category management
  - Create category dropdown with existing categories
  - Add "Create New Category" option
  - Show category creation dialog
  - Save new categories to database
  - Allow editing category for existing tags
  - Implement category deletion (preserves tags)
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

- [ ] 16. Optimize performance
  - Add database indexes (already in task 1)
  - Implement debouncing for autocomplete (300ms)
  - Cache tag list in Zustand store
  - Batch database operations where possible
  - Test with 10,000+ tags and 100+ tags per photo
  - Profile search performance (<100ms target)
  - _Requirements: 8.1, 8.2, 8.3_

- [ ] 17. Test and polish
  - Test single photo tagging
  - Test batch photo tagging
  - Test search by tags
  - Test tag filtering
  - Test autocomplete
  - Test category management
  - Verify database constraints work (CASCADE delete)
  - Test with large photo libraries
  - _Requirements: All_
