# Background Color Extraction Spec - Complete

## Summary

Successfully created a complete specification for the Background Color Extraction feature that solves the performance and UX issues with color filtering in Picasero.

## Problem Statement

**Current Issues**:
1. ❌ Color extraction during scan makes initial loading 50-200x slower
2. ❌ Color filter is broken - no indication colors aren't extracted
3. ❌ Manual "Extract Colors" button in Settings is hidden and unintuitive
4. ❌ Sequential scanning is slow (10-15 seconds for 1000 photos)
5. ❌ No way to track extraction progress

## Solution Overview

**Automatic Background Color Extraction**:
1. ✅ Fast parallel scanning (2-4 seconds for 1000 photos)
2. ✅ Photos appear immediately in gallery
3. ✅ Colors extracted automatically in background
4. ✅ Real-time progress indicator
5. ✅ Color filter auto-enables when ready
6. ✅ Pause/resume controls
7. ✅ Graceful error handling

## Specification Files

### 1. Requirements Document
**Location**: `.kiro/specs/background-color-extraction/requirements.md`

**8 Main Requirements**:
1. Fast Initial Photo Scanning (5 acceptance criteria)
2. Automatic Background Color Extraction (5 acceptance criteria)
3. Progress Indication and Status (5 acceptance criteria)
4. Color Filter Availability (5 acceptance criteria)
5. Database Color Caching (5 acceptance criteria)
6. Resource Management (5 acceptance criteria)
7. Error Handling and Recovery (5 acceptance criteria)
8. Manual Control Options (5 acceptance criteria)

**Total**: 40 acceptance criteria following EARS patterns

### 2. Design Document
**Location**: `.kiro/specs/background-color-extraction/design.md`

**Key Components**:
- **Parallel Scanner** - 4-8x faster metadata extraction using rayon
- **ColorExtractionWorker** - Background service with pause/resume
- **Progress UI** - Real-time status in FilterBar
- **Database Queries** - Efficient color data management
- **Event System** - Progress and completion events

**21 Correctness Properties**:
1. No colors during initial scan
2. Photos available immediately
3. Auto-start extraction after scan
4. Only process photos without colors
5. Colors saved immediately
6. Resume extraction after restart
7. Progress events accuracy
8. Completion event emission
9. Color filter uses cached data
10. Five colors stored per photo
11. Complete color data storage
12. Preserve colors on re-scan
13. Skip photos with existing colors
14. Graceful stop and save progress
15. Continue after extraction errors
16. Database write retry
17. Error event emission
18. Pause preserves state
19. Resume continues from saved state
20. Re-scan triggers full extraction
21. Clear database removes all colors

**Performance Targets**:
- Scan 1000 photos: < 5 seconds (vs 10-15 currently)
- Color extraction: 50-200ms per photo
- Filter queries: < 100ms for 10,000+ photos

### 3. Task List
**Location**: `.kiro/specs/background-color-extraction/tasks.md`

**20 Main Tasks**:
1. Add parallel processing to scanner
2. Create ColorExtractionWorker service
3. Implement progress tracking and event emission
4. Add database query functions
5. Integrate worker with scan command
6. Implement error handling and recovery
7. Add Tauri commands for worker control
8. Update frontend state management
9. Create progress indicator UI
10. Update ColorFilter component
11. Add extraction controls to Settings
12. Implement color preservation on re-scan
13. Add graceful shutdown handling
14. Implement color filter database queries
15. Add validation for stored color data
16. Implement re-extract all colors
17. Add event listeners to frontend
18. Create error display UI
19. Checkpoint - Ensure all tests pass
20. Documentation and polish

**22 Optional Test Tasks** (marked with `*`):
- Property-based tests for all 21 correctness properties
- Integration tests for end-to-end flows
- Performance tests for scanning and extraction

## Architecture Highlights

### Data Flow

```
1. User scans directory
   ↓
2. Parallel Scanner: Extract metadata (2-4 seconds)
   ↓
3. Return photos → Gallery displays immediately
   ↓
4. Auto-start ColorExtractionWorker in background
   ↓
5. Worker: Extract colors for photos without data
   ↓
6. Emit progress events every 5 photos
   ↓
7. Save colors to database incrementally
   ↓
8. Emit completion event → Enable color filter
```

### Key Technologies

**Backend**:
- `rayon` - Parallel processing for scanner
- `tokio` - Async runtime for background worker
- SQLite - Color data caching (existing schema)
- Tauri events - Progress communication

**Frontend**:
- Zustand - State management for extraction status
- Event listeners - Real-time progress updates
- Conditional rendering - Filter availability

## User Experience Improvements

### Before (Current)
1. Scan directory → Wait 10-15 seconds
2. Photos appear
3. Color filter doesn't work (no data)
4. Must find and click "Extract Colors" in Settings
5. Wait 50-200 seconds with no progress indicator
6. Color filter finally works

### After (Proposed)
1. Scan directory → Wait 2-4 seconds (parallel)
2. Photos appear immediately
3. Background: "Extracting colors... 45/1000"
4. Color filter auto-enables when ready
5. Can pause/resume extraction
6. Errors handled gracefully

## Performance Comparison

| Operation | Current | Proposed | Improvement |
|-----------|---------|----------|-------------|
| Scan 1000 photos | 10-15s | 2-4s | 4-8x faster |
| Color extraction | Manual | Automatic | Better UX |
| Progress visibility | None | Real-time | Better UX |
| Filter availability | Broken | Automatic | Better UX |
| Error handling | Crashes | Graceful | Better UX |

## Implementation Strategy

### Phase 1: Core Infrastructure (Tasks 1-7)
- Add parallel processing
- Create background worker
- Implement progress tracking
- Add database queries
- Integrate with scan command

### Phase 2: Frontend Integration (Tasks 8-11)
- Update state management
- Create progress UI
- Update color filter
- Add Settings controls

### Phase 3: Advanced Features (Tasks 12-18)
- Color preservation
- Graceful shutdown
- Query optimization
- Error handling UI

### Phase 4: Testing & Polish (Tasks 19-20)
- Integration tests
- Performance tests
- Documentation

## Next Steps

To begin implementation:

1. **Open the tasks file**:
   ```
   .kiro/specs/background-color-extraction/tasks.md
   ```

2. **Start with Task 1**: Add parallel processing to scanner
   - Click "Start task" next to task 1
   - Follow the implementation details in the design document

3. **Work through tasks sequentially**:
   - Complete one task at a time
   - Test each component as you build
   - Optional test tasks can be skipped for faster MVP

4. **Checkpoint at Task 19**:
   - Verify all core functionality works
   - Test with real photo libraries
   - Measure performance improvements

## Success Criteria

The feature is complete when:

- ✅ Initial scan completes in < 5 seconds for 1000 photos
- ✅ Photos appear in gallery immediately
- ✅ Color extraction runs automatically in background
- ✅ Progress indicator shows accurate status
- ✅ Color filter becomes available automatically
- ✅ Extraction can be paused and resumed
- ✅ Errors are handled gracefully
- ✅ Color data persists across restarts
- ✅ Re-scans preserve existing color data
- ✅ UI remains responsive during extraction

## Questions Answered

### Q: How to get colors without slowing down initial scan?
**A**: Separate fast metadata extraction from slow color extraction. Use parallel processing for metadata (2-4s), then extract colors in background (50-200s).

### Q: Is parallel processing being used?
**A**: Not currently. Will add `rayon` for 4-8x faster scanning.

### Q: Is it faster to do on-demand or cache?
**A**: Cache is much faster (< 1ms vs 50-200ms). Database already supports this.

### Q: How to indicate colors aren't scanned yet?
**A**: Show progress indicator in FilterBar, disable color filter with tooltip, auto-enable when ready.

## Files Created

1. `.kiro/specs/background-color-extraction/requirements.md` - 40 acceptance criteria
2. `.kiro/specs/background-color-extraction/design.md` - Complete architecture and 21 properties
3. `.kiro/specs/background-color-extraction/tasks.md` - 20 main tasks + 22 optional tests
4. `BACKGROUND_COLOR_EXTRACTION_SPEC_COMPLETE.md` - This summary

## Estimated Implementation Time

- **Core Infrastructure** (Tasks 1-7): 4-6 hours
- **Frontend Integration** (Tasks 8-11): 2-3 hours
- **Advanced Features** (Tasks 12-18): 3-4 hours
- **Testing & Polish** (Tasks 19-20): 2-3 hours

**Total**: 11-16 hours for complete implementation

**MVP** (skip optional tests): 8-12 hours

---

**Status**: ✅ Specification Complete - Ready for Implementation

**Next Action**: Open `.kiro/specs/background-color-extraction/tasks.md` and start Task 1
