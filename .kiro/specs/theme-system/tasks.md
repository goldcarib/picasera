# Implementation Plan

- [x] 1. Create theme configuration module


  - Create `src/themes/index.ts` with theme definitions
  - Define ThemeName type with all six theme options
  - Define ThemeColors and Theme interfaces
  - Implement themes object with all six theme configurations
  - Implement applyTheme() function to update CSS variables
  - Implement getTheme() helper function
  - Export all types and functions
  - _Requirements: 1.5, 4.1, 4.2, 4.3, 4.4, 4.5, 4.6, 6.1, 6.2_

- [ ] 1.1 Write property test for theme definitions
  - **Property 6: All themes defined**
  - **Validates: Requirements 1.5**
  - Verify all ThemeName values have corresponding theme definitions
  - Verify each theme has all required color properties

- [x] 2. Update TypeScript types


  - Update AppSettings interface in `src/types/index.ts`
  - Change theme field type from `'dark' | 'light'` to ThemeName
  - Import ThemeName type from themes module
  - _Requirements: 1.3, 1.4_

- [x] 3. Create theme management hook


  - Create `src/hooks/useTheme.ts`
  - Implement useTheme hook with currentTheme, applyTheme, and themes
  - Access current theme from useAppStore
  - Provide wrapper for applyTheme function
  - Export UseThemeReturn interface
  - _Requirements: 2.1, 2.2, 2.3_

- [ ] 3.1 Write unit tests for useTheme hook
  - Test hook returns current theme from store
  - Test applyTheme updates CSS variables
  - Test themes array contains all six themes

- [x] 4. Update DisplayTab component


  - Import applyTheme from themes module
  - Update theme dropdown options to include all six themes
  - Modify onChange handler to apply theme immediately
  - Add error handling for theme application
  - Update toast notifications for success/error cases
  - Keep existing save button for other settings
  - _Requirements: 1.1, 1.2, 2.1, 2.4_

- [x] 5. Initialize theme on app startup


  - Update `src/App.tsx` to apply theme after loading settings
  - Import applyTheme function
  - Call applyTheme with loaded theme value
  - Handle case where no theme is saved (use default)
  - Apply theme before rendering UI components
  - _Requirements: 1.4, 2.3_

- [x] 6. Update component styles to use CSS variables


  - Audit existing components for hardcoded colors
  - Replace Tailwind color classes with CSS variable equivalents
  - Update `src/App.css` or create theme CSS file
  - Define CSS variable fallbacks for each variable
  - Test components render correctly in all themes
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 6.3, 6.4_

- [ ] 6.1 Write property test for CSS variable application
  - **Property 1: Theme application updates all CSS variables**
  - **Validates: Requirements 2.2, 6.3**
  - For each theme, apply it and verify all 8 CSS variables are set
  - Verify values match theme definition

- [ ] 6.2 Write property test for theme persistence
  - **Property 2: Theme persistence round-trip**
  - **Validates: Requirements 1.3, 1.4**
  - Generate random theme names
  - Save to settings and load back
  - Verify theme name unchanged

- [ ] 6.3 Write property test for light theme contrast
  - **Property 4: Text contrast in light themes**
  - **Validates: Requirements 5.1, 5.3**
  - For light themes, calculate luminance of text-primary
  - Verify luminance indicates dark text (< 0.5)

- [ ] 6.4 Write property test for dark theme contrast
  - **Property 5: Text contrast in dark themes**
  - **Validates: Requirements 5.2, 5.3**
  - For dark themes, calculate luminance of text-primary
  - Verify luminance indicates light text (> 0.5)

- [x] 7. Test theme switching functionality


  - Manually test each theme in DisplayTab dropdown
  - Verify immediate visual feedback (< 100ms)
  - Verify theme persists after app restart
  - Test all major UI components in each theme
  - Verify text readability in all themes
  - Test error handling for invalid theme names
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 2.1, 2.2, 3.1, 3.2, 3.3, 3.4, 5.1, 5.2, 5.3, 5.4_

- [x] 8. Checkpoint - Ensure all tests pass


  - Ensure all tests pass, ask the user if questions arise.
