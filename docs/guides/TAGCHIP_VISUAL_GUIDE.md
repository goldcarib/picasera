# TagChip Component - Visual Guide

## Component Overview

The TagChip component is a reusable UI element for displaying tags with optional categories, remove buttons, and click handlers.

## Visual Examples

### Basic Tags (No Category)

```
┌─────────────┐
│  vacation   │  ← Neutral gray background
└─────────────┘
```

### Tags with Categories

```
┌──────────────────┐
│  John (People)   │  ← Blue background (People category)
└──────────────────┘

┌──────────────────┐
│  Paris (Places)  │  ← Green background (Places category)
└──────────────────┘

┌──────────────────────┐
│  Wedding (Events)    │  ← Purple background (Events category)
└──────────────────────┘

┌──────────────────────┐
│  Camera (Things)     │  ← Orange background (Things category)
└──────────────────────┘

┌────────────────────────┐
│  Hiking (Activities)   │  ← Pink background (Activities category)
└────────────────────────┘
```

### Editable Tags (with Remove Button)

```
┌──────────────────────┐
│  vacation      [X]   │  ← Remove button on right
└──────────────────────┘
```

### Size Variants

```
Small:
┌──────────┐
│ vacation │  ← text-xs, compact padding
└──────────┘

Medium:
┌─────────────┐
│  vacation   │  ← text-sm, standard padding
└─────────────┘
```

## Color Palette

### Category Colors

| Category   | Background         | Text Color    | Border         |
|------------|--------------------|---------------|----------------|
| People     | `bg-blue-900/50`   | `text-blue-200` | `border-blue-700/50` |
| Places     | `bg-green-900/50`  | `text-green-200` | `border-green-700/50` |
| Events     | `bg-purple-900/50` | `text-purple-200` | `border-purple-700/50` |
| Things     | `bg-orange-900/50` | `text-orange-200` | `border-orange-700/50` |
| Activities | `bg-pink-900/50`   | `text-pink-200` | `border-pink-700/50` |
| Other/None | `bg-neutral-700`   | `text-neutral-200` | `border-neutral-600` |

## Interactive States

### Hover States

**Clickable Chip (with onClick):**
```
Normal:  opacity: 1.0
Hover:   opacity: 0.8  ← Slight transparency on hover
```

**Remove Button:**
```
Normal:  No background
Hover:   bg-white/10  ← Subtle white overlay
```

### Click Behavior

1. **Chip with onClick only**: Entire chip is clickable for filtering
2. **Chip with onRemove only**: Only X button is clickable
3. **Chip with both**: X button removes, chip body does nothing (prevents confusion)

## Usage in Different Contexts

### 1. Tag Editor Dialog
- **Size**: Medium
- **Features**: Remove button enabled
- **Purpose**: Edit and manage tags

```typescript
<TagChip
  tag="vacation"
  category="Events"
  onRemove={() => removeTag(index)}
  size="medium"
/>
```

### 2. Photo Thumbnail Tooltip (Future)
- **Size**: Small
- **Features**: Click to filter
- **Purpose**: Quick tag viewing and filtering

```typescript
<TagChip
  tag="beach"
  category="Places"
  onClick={() => filterByTag('beach')}
  size="small"
/>
```

### 3. Fullscreen Viewer Info Panel (Future)
- **Size**: Medium
- **Features**: Click to filter
- **Purpose**: View and filter by tags

```typescript
<TagChip
  tag="sunset"
  category="Things"
  onClick={() => filterByTag('sunset')}
  size="medium"
/>
```

### 4. Filter Bar Active Filters (Future)
- **Size**: Small
- **Features**: Remove button enabled
- **Purpose**: Show and remove active filters

```typescript
<TagChip
  tag="family"
  category="People"
  onRemove={() => removeFilter('family')}
  size="small"
/>
```

## Accessibility Features

1. **ARIA Labels**: Remove buttons have descriptive labels
   ```html
   aria-label="Remove vacation tag"
   ```

2. **Keyboard Navigation**: All interactive elements are keyboard accessible

3. **Visual Feedback**: Clear hover states for all interactive elements

4. **Color Contrast**: All text meets WCAG AA standards for readability

## Design Philosophy

The TagChip component follows these design principles:

1. **Consistency**: Matches the app's neutral color scheme with subtle category colors
2. **Clarity**: Tag name is always prominent, category is secondary
3. **Flexibility**: Works in multiple contexts with different sizes and behaviors
4. **Accessibility**: Keyboard-friendly and screen-reader compatible
5. **Performance**: Lightweight with minimal re-renders

## Technical Implementation

### Component Structure
```
TagChip
├── Container (div)
│   ├── Tag Name (span)
│   ├── Category (span, optional)
│   └── Remove Button (button, optional)
```

### Styling Approach
- Tailwind CSS utilities for all styling
- No custom CSS files
- Dynamic class composition based on props
- Responsive to size and category props

### Event Handling
- `stopPropagation()` on remove button to prevent chip click
- Conditional click handlers based on props
- Proper cleanup and event delegation
