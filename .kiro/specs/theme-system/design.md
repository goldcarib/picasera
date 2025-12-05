# Theme System Design Document

## Overview

The Theme System enables users to customize Picasera's visual appearance by selecting from six predefined color themes. The system uses CSS custom properties for dynamic theme switching, ensuring immediate visual feedback and consistent styling across all UI components. The implementation integrates seamlessly with the existing settings infrastructure and persists user preferences.

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    User Interface                        │
│              (DisplayTab Component)                      │
└─────────────────────┬───────────────────────────────────┘
                      │ Theme Selection
                      ↓
┌─────────────────────────────────────────────────────────┐
│                  Theme Management                        │
│                  (useTheme Hook)                         │
└─────────────────────┬───────────────────────────────────┘
                      │ Apply Theme
                      ↓
┌─────────────────────────────────────────────────────────┐
│              CSS Variables (Document Root)               │
│         --bg-primary, --text-primary, etc.              │
└─────────────────────┬───────────────────────────────────┘
                      │ Styling
                      ↓
┌─────────────────────────────────────────────────────────┐
│              All UI Components                           │
│    (GalleryView, Viewer, Settings, etc.)                │
└─────────────────────────────────────────────────────────┘
```

### Data Flow

1. **Theme Selection**: User selects theme from dropdown in DisplayTab
2. **Immediate Application**: Theme is applied instantly via `applyTheme()` function
3. **Persistence**: Theme choice is saved to AppSettings via Tauri command
4. **Initialization**: On app startup, saved theme is loaded and applied

## Components and Interfaces

### 1. Theme Configuration Module (`src/themes/index.ts`)

**Purpose**: Central theme definitions and application logic

**Interface**:
```typescript
export type ThemeName = 
  | 'dark' 
  | 'light' 
  | 'cool-azure' 
  | 'festive-cheer' 
  | 'spooky-season' 
  | 'cherry-blossom';

export interface ThemeColors {
  bgPrimary: string;
  bgSecondary: string;
  bgTertiary: string;
  textPrimary: string;
  textSecondary: string;
  accentPrimary: string;
  accentHover: string;
  borderColor: string;
}

export interface Theme {
  name: ThemeName;
  displayName: string;
  colors: ThemeColors;
}

export const themes: Record<ThemeName, Theme>;
export function applyTheme(themeName: ThemeName): void;
export function getTheme(themeName: ThemeName): Theme;
```

**Responsibilities**:
- Define all theme color configurations
- Provide `applyTheme()` function to update CSS variables
- Export theme metadata for UI display

### 2. Theme Hook (`src/hooks/useTheme.ts`)

**Purpose**: React hook for theme management in components

**Interface**:
```typescript
export interface UseThemeReturn {
  currentTheme: ThemeName;
  applyTheme: (themeName: ThemeName) => void;
  themes: Theme[];
}

export function useTheme(): UseThemeReturn;
```

**Responsibilities**:
- Access current theme from AppStore
- Provide convenient theme application function
- Expose available themes for UI rendering

### 3. Updated AppSettings Type

**Modification**: Extend theme field to support all theme names

```typescript
export interface AppSettings {
  // ... existing fields
  theme: ThemeName; // Updated from 'dark' | 'light'
}
```

### 4. DisplayTab Component Enhancement

**Modification**: Update theme dropdown to include all six themes

**Changes**:
- Add all theme options to select element
- Apply theme immediately on selection change
- Save theme to settings for persistence
- Show success/error toast notifications

## Data Models

### Theme Color Definitions

```typescript
const themes: Record<ThemeName, Theme> = {
  'dark': {
    name: 'dark',
    displayName: 'Dark (Default)',
    colors: {
      bgPrimary: '#111827',      // gray-900
      bgSecondary: '#1F2937',    // gray-800
      bgTertiary: '#374151',     // gray-700
      textPrimary: '#F9FAFB',    // gray-50
      textSecondary: '#D1D5DB',  // gray-300
      accentPrimary: '#3B82F6',  // blue-500
      accentHover: '#2563EB',    // blue-600
      borderColor: '#4B5563',    // gray-600
    }
  },
  'light': {
    name: 'light',
    displayName: 'Light',
    colors: {
      bgPrimary: '#F0F0F0',
      bgSecondary: '#FFFFFF',
      bgTertiary: '#E5E5E5',
      textPrimary: '#1F2937',
      textSecondary: '#4B5563',
      accentPrimary: '#007AFF',
      accentHover: '#0051D5',
      borderColor: '#D1D5DB',
    }
  },
  'cool-azure': {
    name: 'cool-azure',
    displayName: 'Cool Azure',
    colors: {
      bgPrimary: '#1E3A5F',
      bgSecondary: '#2C5282',
      bgTertiary: '#3A6BA5',
      textPrimary: '#F0F9FF',
      textSecondary: '#BFDBFE',
      accentPrimary: '#007AFF',
      accentHover: '#0051D5',
      borderColor: '#4A7BA7',
    }
  },
  'festive-cheer': {
    name: 'festive-cheer',
    displayName: 'Festive Cheer',
    colors: {
      bgPrimary: '#0B4A2D',
      bgSecondary: '#0F5C38',
      bgTertiary: '#147A4A',
      textPrimary: '#F0FDF4',
      textSecondary: '#BBF7D0',
      accentPrimary: '#D22B2B',
      accentHover: '#B91C1C',
      borderColor: '#16A34A',
    }
  },
  'spooky-season': {
    name: 'spooky-season',
    displayName: 'Spooky Season',
    colors: {
      bgPrimary: '#421B4C',
      bgSecondary: '#5A2566',
      bgTertiary: '#7C3A8C',
      textPrimary: '#FAF5FF',
      textSecondary: '#E9D5FF',
      accentPrimary: '#FF7518',
      accentHover: '#EA580C',
      borderColor: '#A855F7',
    }
  },
  'cherry-blossom': {
    name: 'cherry-blossom',
    displayName: 'Cherry Blossom',
    colors: {
      bgPrimary: '#E0E0E0',
      bgSecondary: '#F5F5F5',
      bgTertiary: '#FAFAFA',
      textPrimary: '#2D2D2D',
      textSecondary: '#525252',
      accentPrimary: '#F7A8B8',
      accentHover: '#F472B6',
      borderColor: '#D4D4D4',
    }
  }
};
```

### CSS Variable Mapping

```css
:root {
  --bg-primary: <theme.colors.bgPrimary>;
  --bg-secondary: <theme.colors.bgSecondary>;
  --bg-tertiary: <theme.colors.bgTertiary>;
  --text-primary: <theme.colors.textPrimary>;
  --text-secondary: <theme.colors.textSecondary>;
  --accent-primary: <theme.colors.accentPrimary>;
  --accent-hover: <theme.colors.accentHover>;
  --border-color: <theme.colors.borderColor>;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Theme application updates all CSS variables

*For any* valid theme name, when `applyTheme()` is called, all eight CSS custom properties on the document root should be updated to match the theme's color values.

**Validates: Requirements 2.2, 6.3**

### Property 2: Theme persistence round-trip

*For any* theme selection, saving the theme to settings and then loading settings should return the same theme value.

**Validates: Requirements 1.3, 1.4**

### Property 3: Immediate theme application

*For any* theme selection in the DisplayTab, the visual changes should be applied within 100 milliseconds without requiring a save button click.

**Validates: Requirements 2.1, 2.4**

### Property 4: Text contrast in light themes

*For any* light theme (Light, Cherry Blossom), the text-primary color should have a luminance value indicating dark text suitable for light backgrounds.

**Validates: Requirements 5.1, 5.3**

### Property 5: Text contrast in dark themes

*For any* dark theme (Dark, Cool Azure, Festive Cheer, Spooky Season), the text-primary color should have a luminance value indicating light text suitable for dark backgrounds.

**Validates: Requirements 5.2, 5.3**

### Property 6: All themes defined

*For any* theme name in the ThemeName type, there should exist a corresponding theme definition in the themes object.

**Validates: Requirements 1.5**

### Property 7: CSS variables applied to root

*For any* theme application, the CSS variables should be set on the document root element (`:root` or `<html>`), not on individual components.

**Validates: Requirements 6.2**

## Error Handling

### Theme Application Errors

**Scenario**: Invalid theme name provided
- **Handling**: Fall back to 'dark' theme
- **Logging**: Console warning with invalid theme name
- **User Feedback**: None (silent fallback)

**Scenario**: CSS variable application fails
- **Handling**: Catch error and log to console
- **Logging**: Full error stack trace
- **User Feedback**: Toast notification "Failed to apply theme"

### Settings Persistence Errors

**Scenario**: Failed to save theme to settings
- **Handling**: Theme remains applied in UI but not persisted
- **Logging**: Error logged to console
- **User Feedback**: Toast notification "Theme applied but failed to save"

**Scenario**: Failed to load theme on startup
- **Handling**: Use default 'dark' theme
- **Logging**: Warning logged to console
- **User Feedback**: None (silent fallback)

## Testing Strategy

### Unit Testing

**Theme Configuration Tests**:
- Verify all six themes are defined
- Verify each theme has all required color properties
- Verify theme names match ThemeName type

**applyTheme Function Tests**:
- Test CSS variables are set correctly for each theme
- Test invalid theme name falls back to dark
- Test function handles missing document.documentElement

**useTheme Hook Tests**:
- Test hook returns current theme from store
- Test applyTheme function updates CSS variables
- Test themes array contains all six themes

### Integration Testing

**Theme Selection Flow**:
- Select theme from dropdown
- Verify CSS variables updated immediately
- Verify settings saved to disk
- Restart app and verify theme persists

**Visual Regression Testing**:
- Capture screenshots of key UI components in each theme
- Verify text remains readable
- Verify accent colors applied correctly
- Verify borders and backgrounds render correctly

### Property-Based Testing

The model MUST pick a property-based testing library for TypeScript (fast-check or jsverify) and specify it here. The model SHOULD configure each property-based test to run a minimum of 100 iterations.

**Library**: fast-check

**Property Tests**:

1. **Theme Round-Trip Property** (Property 2)
   - Generate random theme names
   - Save to settings and load back
   - Verify theme name unchanged
   - **Iterations**: 100

2. **CSS Variable Completeness Property** (Property 1)
   - For each theme, apply it
   - Verify all 8 CSS variables are set
   - Verify values match theme definition
   - **Iterations**: 100 (covers all 6 themes multiple times)

3. **Light Theme Text Contrast Property** (Property 4)
   - For light themes, calculate luminance of text-primary
   - Verify luminance indicates dark text (< 0.5)
   - **Iterations**: 100

4. **Dark Theme Text Contrast Property** (Property 5)
   - For dark themes, calculate luminance of text-primary
   - Verify luminance indicates light text (> 0.5)
   - **Iterations**: 100

## Performance Considerations

### Theme Switching Performance

- **Target**: Theme switch completes in < 100ms
- **Optimization**: Direct CSS variable manipulation (no component re-renders)
- **Measurement**: Use Performance API to measure applyTheme() execution time

### Initial Load Performance

- **Target**: Theme application on startup adds < 50ms to load time
- **Optimization**: Apply theme before React renders
- **Measurement**: Compare startup time with and without theme application

### Memory Impact

- **Expected**: Negligible (< 1KB for theme definitions)
- **Monitoring**: Track memory usage in DevTools

## Security Considerations

### Input Validation

- Validate theme names against ThemeName type
- Sanitize any user-provided theme data (though none expected)
- Prevent injection of arbitrary CSS through theme system

### XSS Prevention

- All color values are hardcoded (no user input)
- CSS variables set via JavaScript API (not innerHTML)
- No risk of CSS injection

## Accessibility Considerations

### Color Contrast

- All themes must meet WCAG AA standards (4.5:1 for normal text)
- Light themes use dark text (#1F2937 or #2D2D2D)
- Dark themes use light text (#F9FAFB or #F0F9FF)

### User Preferences

- Respect system theme preference (future enhancement)
- Provide clear theme names in dropdown
- Ensure theme changes don't disorient users

## Migration Strategy

### Existing Users

- Current users have `theme: 'dark' | 'light'` in settings
- Both values remain valid in new ThemeName type
- No migration needed for existing settings
- New themes available immediately

### Default Theme

- New users get 'dark' theme by default
- Matches current application appearance
- No visual change for existing users

## Future Enhancements

### Custom Themes

- Allow users to create custom themes
- Provide color picker UI for each variable
- Save custom themes to settings
- Export/import theme files

### Theme Transitions

- Add CSS transitions for smooth theme changes
- Animate color changes over 200-300ms
- Optional setting to disable transitions

### System Theme Sync

- Detect system dark/light mode preference
- Auto-switch theme based on system setting
- Optional setting to enable/disable sync

### Theme Preview

- Show theme preview before applying
- Display sample UI elements in theme colors
- Help users choose theme without trial-and-error
