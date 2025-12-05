# Theme System Implementation Spec

## Overview
Implement a theme system that allows users to switch between different color themes instantly. The current app uses a dark theme, and we'll add 5 additional themes with immediate visual feedback.

## Themes

### 1. Dark (Default) - Current
- Background: `#111827` (gray-900)
- Secondary: `#1F2937` (gray-800)
- Accent: `#3B82F6` (blue-500)

### 2. Light
- Background: `#F0F0F0` (Light Gray)
- Secondary: `#FFFFFF` (White)
- Accent: `#007AFF` (Cool Azure)
- Text: `#1F2937` (Dark Gray)

### 3. Cool Azure
- Background: `#1E3A5F` (Deep Blue)
- Secondary: `#2C5282` (Medium Blue)
- Accent: `#007AFF` (Cool Azure)

### 4. Festive Cheer
- Background: `#0B4A2D` (Deep Pine Green / Forest Green)
- Secondary: `#0F5C38` (Lighter Pine)
- Accent: `#D22B2B` (Vibrant Red / Ruby Red)

### 5. Spooky Season
- Background: `#421B4C` (Deep Purple / Dark Aubergine)
- Secondary: `#5A2566` (Lighter Purple)
- Accent: `#FF7518` (Bright Orange / Pumpkin)

### 6. Cherry Blossom
- Background: `#E0E0E0` (Soft Gray / Light Dove Gray)
- Secondary: `#F5F5F5` (Very Light Gray)
- Accent: `#F7A8B8` (Pastel Pink / Sakura Pink)
- Text: `#2D2D2D` (Dark Gray)

## Technical Implementation

### 1. Theme Configuration
Create a theme configuration object with all color values for each theme.

### 2. CSS Variables Approach
Use CSS custom properties (variables) for dynamic theme switching:
- `--bg-primary`: Main background color
- `--bg-secondary`: Secondary background (cards, panels)
- `--bg-tertiary`: Tertiary background (hover states)
- `--text-primary`: Main text color
- `--text-secondary`: Secondary text color
- `--accent-primary`: Primary accent color
- `--accent-hover`: Accent hover state
- `--border-color`: Border colors

### 3. Settings Integration
- Update `AppSettings` type to include theme field
- Extend theme options in DisplayTab dropdown
- Apply theme immediately on selection (no save required)
- Persist theme choice in settings

### 4. Theme Application
- Apply theme to document root (`<html>` or `<body>`)
- Use Tailwind's CSS variable support or inline styles
- Ensure all components respect theme variables

## Implementation Steps

### Step 1: Define Theme Configuration
Create `src/themes/index.ts` with theme definitions

### Step 2: Create Theme Hook
Create `src/hooks/useTheme.ts` for theme management

### Step 3: Update Settings Type
Add theme type to `AppSettings` in `src/types/index.ts`

### Step 4: Update DisplayTab
Expand theme dropdown with all 6 options

### Step 5: Apply Theme on App Load
Initialize theme in `App.tsx` based on saved settings

### Step 6: Apply Theme Immediately
Update theme when user changes selection (no save button needed)

### Step 7: Update Components
Ensure key components use theme-aware colors:
- GalleryView
- FullscreenViewer
- Settings dialog
- Sidebar
- Modals

## User Experience

### Immediate Feedback
- Theme changes apply instantly when dropdown value changes
- No need to click "Save" for theme to take effect
- Settings still persist theme choice for next session

### Visual Consistency
- All UI elements respect theme colors
- Photos remain unaffected (only UI changes)
- Smooth transition between themes (optional CSS transition)

## Files to Modify

### New Files
1. `src/themes/index.ts` - Theme definitions
2. `src/hooks/useTheme.ts` - Theme management hook

### Modified Files
1. `src/types/index.ts` - Add theme type
2. `src/components/settings/DisplayTab.tsx` - Update dropdown
3. `src/App.tsx` - Initialize theme on load
4. `src/stores/appStore.ts` - Add theme to store if needed
5. `index.html` or `App.css` - CSS variables

## Testing Checklist

- [ ] All 6 themes display correctly
- [ ] Theme changes apply immediately
- [ ] Theme persists across app restarts
- [ ] All UI components respect theme colors
- [ ] Text remains readable in all themes
- [ ] Photos display correctly in all themes
- [ ] Modals and dialogs use theme colors
- [ ] Hover states work in all themes

## Notes

- Light themes (Light, Cherry Blossom) need dark text
- Dark themes need light text
- Ensure sufficient contrast for accessibility
- Consider adding smooth CSS transitions for theme changes
- Photos should never be affected by theme changes
