# Image Preloading Memory Management Fix Implementation Plan

## Phase 1: Critical Bug Fix

- [ ] 1. Fix Rust command parameter mismatch
  - Add optional `range` parameter to `preload_adjacent_images` command
  - Update command signature to accept `range: Option<usize>`
  - Add parameter validation and default range value (2)
  - _Requirements: 1.1, 2.1_

- [ ]* 1.1 Write property test for range parameter validation
  - **Property 1: Range Boundary Correctness**
  - **Validates: Requirements 1.1, 1.3**

- [ ] 2. Implement range-limited preloading in ImageLoadingManager
  - Create `preload_adjacent_with_range` method
  - Calculate start and end indices based on current index and range
  - Extract subset of photo paths using array slicing
  - Adjust current index for the subset before passing to preloader
  - _Requirements: 1.2, 2.2, 2.3_

- [ ]* 2.1 Write property test for index boundary safety
  - **Property 2: Index Boundary Safety**
  - **Validates: Requirements 2.2, 2.3**

- [ ] 3. Update preloader calls to use limited photo sets
  - Modify thumbnail preloading to use adjacent photos subset
  - Update preview preloading for immediate neighbors only
  - Ensure preloader receives correctly sized arrays
  - Add logging to verify correct range limitation
  - _Requirements: 1.3, 1.4_

- [ ] 4. Fix frontend-backend parameter passing
  - Ensure useTauri hook passes range parameter correctly
  - Update TypeScript types to match new command signature
  - Add error handling for parameter validation failures
  - Test parameter passing with various range values
  - _Requirements: 1.5, 2.4_

## Phase 2: Memory Management Enhancement

- [ ] 5. Implement memory usage monitoring
  - Add memory usage tracking to cache statistics
  - Create memory pressure detection logic
  - Implement adaptive range calculation based on memory usage
  - Add memory usage logging and debugging
  - _Requirements: 3.1, 3.2, 3.3_

- [ ]* 5.1 Write property test for memory usage bounds
  - **Property 3: Memory Usage Bounds**
  - **Validates: Requirements 3.1, 3.2**

- [ ] 6. Add preload queue size management
  - Implement queue size monitoring and limits
  - Add queue cleanup when navigation changes
  - Remove duplicate tasks for same image paths
  - Implement priority-based task management
  - _Requirements: 4.1, 4.2, 4.3_

- [ ]* 6.1 Write property test for queue size limitation
  - **Property 4: Queue Size Limitation**
  - **Validates: Requirements 4.1, 4.3**

- [ ] 7. Enhance error handling and recovery
  - Add comprehensive input validation
  - Implement graceful degradation under memory pressure
  - Add retry logic with exponential backoff for failed tasks
  - Implement proper cleanup on preload failures
  - _Requirements: 4.4, 3.4_

## Phase 3: Performance Optimization

- [ ] 8. Optimize range calculation performance
  - Ensure O(1) time complexity for range calculations
  - Minimize memory allocations during range processing
  - Add performance benchmarks for range calculation
  - Profile and optimize critical code paths
  - _Requirements: 2.5_

- [ ]* 8.1 Write property test for range calculation efficiency
  - **Property 5: Range Calculation Efficiency**
  - **Validates: Requirements 2.5**

- [ ] 9. Add configuration and debugging support
  - Implement configurable preload range settings
  - Add detailed logging for preload operations
  - Create debugging tools for memory usage analysis
  - Add performance metrics collection
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

- [ ] 10. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

## Phase 4: Integration Testing and Validation

- [ ]* 11. Write integration tests for end-to-end workflows
  - Test complete preloading workflow with range limitations
  - Validate memory usage with large photo libraries
  - Test navigation performance with constrained preloading
  - Verify graceful degradation under memory pressure

- [ ]* 12. Write performance benchmarks
  - Benchmark memory usage before and after fix
  - Measure preloading effectiveness with limited ranges
  - Test navigation smoothness with various library sizes
  - Compare performance against unlimited preloading

- [ ] 13. Validate fix with large libraries
  - Test with 10,000+ photo libraries
  - Monitor memory usage during extended navigation sessions
  - Verify no memory leaks or excessive growth
  - Test edge cases at library boundaries
  - _Requirements: All requirements validation_

- [ ] 14. Final integration and cleanup
  - Remove any debug logging from production code
  - Update documentation with new preload behavior
  - Add troubleshooting guide for memory issues
  - Verify backward compatibility with existing configurations
  - _Requirements: Final validation_

- [ ] 15. Final Checkpoint - Complete system validation
  - Ensure all tests pass, ask the user if questions arise.
  - Validate memory usage is within expected bounds
  - Confirm preloading works correctly with range limitations
  - Test navigation performance meets requirements
  - Verify no regression in existing functionality