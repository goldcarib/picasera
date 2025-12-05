# Design Document

## Overview

The timeline view provides a chronological visualization of photos organized by date, with visual groupings and quick navigation. It uses virtual scrolling for performance and integrates seamlessly with the existing gallery infrastructure.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  TimelineView    │  │  DatePicker                  ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  DateGroup       │  │  FloatingDateIndicator       ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                  Photo Data (sorted)
                          │
┌─────────────────────────────────────────────────────────┐
│                  Zustand Store                           │
│  - photos (sorted by date)                               │
│  - viewMode: 'grid' | 'timeline'                         │
│  - timelineScrollPosition                                │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### TimelineView Component

Main timeline container with virtual scrolling:
```typescript
interface TimelineViewProps {
    photos: Photo[];
    onPhotoClick: (photo: Photo) => void;
    onSelectPhoto?: (index: number) => void;
}
```

**Features:**
- Virtual scrolling using react-window
- Date-based grouping
- Infinite scroll loading
- Floating date indicator

### DateGroup Component

Renders a group of photos from the same day:
```typescript
interface DateGroupProps {
    date: Date;
    photos: Photo[];
    onPhotoClick: (photo: Photo) => void;
    collapsed?: boolean;
    onToggleCollapse?: () => void;
}
```

**Layout:**
- Date header with photo count
- Grid of photos (responsive columns)
- Collapse/expand functionality
- Preview thumbnails when collapsed

### DatePicker Component

Quick navigation to specific dates:
```typescript
interface DatePickerProps {
    availableDates: DateRange[];
    onSelectDate: (date: Date) => void;
    currentDate: Date;
}
```

**Features:**
- Year/month selector
- Photo count indicators
- Highlight current position
- Jump to nearest date if exact date unavailable

### FloatingDateIndicator Component

Shows current viewing date while scrolling:
```typescript
interface FloatingDateIndicatorProps {
    currentDate: Date;
    visible: boolean;
}
```

**Behavior:**
- Appears on scroll
- Fades out after 2 seconds of inactivity
- Shows date range if multiple dates visible

## Data Models

### DateGroup Structure

```typescript
interface DateGroup {
    date: Date;
    photos: Photo[];
    collapsed: boolean;
}
```

### Timeline State

```typescript
interface TimelineState {
    dateGroups: DateGroup[];
    scrollPosition: number;
    currentVisibleDate: Date;
    collapsedDates: Set<string>;
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Chronological ordering
*For any* photo collection, photos in timeline view should be sorted by date taken in descending order (newest first).
**Validates: Requirements 1.1, 1.3**

### Property 2: Date grouping consistency
*For any* set of photos with the same date, they should all appear in the same date group.
**Validates: Requirements 2.1, 2.2**

### Property 3: Date picker accuracy
*For any* selected date with photos, jumping to that date should scroll to show photos from that date.
**Validates: Requirements 3.2, 3.4**

### Property 4: Floating indicator accuracy
*For any* scroll position, the floating date indicator should show the date of the topmost visible photo.
**Validates: Requirements 4.1, 4.2**

### Property 5: View switching preservation
*For any* photo selection and view switch, the selected photo context should be preserved.
**Validates: Requirements 6.2, 6.3**

## Error Handling

- Photos without dates: Use file modification date as fallback
- Empty date groups: Skip rendering
- Invalid date jumps: Navigate to nearest available date
- Scroll position restoration: Gracefully handle missing photos

## Testing Strategy

### Unit Tests
- Test date grouping logic
- Test chronological sorting
- Test date picker navigation
- Test collapse/expand state management

### Integration Tests
- Test timeline rendering with various photo counts
- Test view switching between grid and timeline
- Test scroll position preservation
- Test performance with 10,000+ photos

## Implementation Details

### Date Grouping Algorithm

```typescript
function groupPhotosByDate(photos: Photo[]): DateGroup[] {
    const groups = new Map<string, Photo[]>();
    
    photos.forEach(photo => {
        const date = photo.date_created || photo.file_modified;
        const dateKey = formatDate(date, 'YYYY-MM-DD');
        
        if (!groups.has(dateKey)) {
            groups.set(dateKey, []);
        }
        groups.get(dateKey)!.push(photo);
    });
    
    return Array.from(groups.entries())
        .sort((a, b) => b[0].localeCompare(a[0])) // Newest first
        .map(([dateKey, photos]) => ({
            date: parseDate(dateKey),
            photos,
            collapsed: false,
        }));
}
```

### Virtual Scrolling Strategy

Use react-window with dynamic row heights:
- Calculate row height based on photos per row and date header
- Overscan by 3 rows for smooth scrolling
- Update visible date indicator on scroll

### Performance Optimizations

1. **Memoization:** Memoize date groups calculation
2. **Virtual Scrolling:** Render only visible date groups
3. **Lazy Loading:** Load photos progressively as user scrolls
4. **Debounced Updates:** Debounce floating indicator updates
5. **Collapsed Groups:** Render only preview thumbnails when collapsed

## Alternative Approaches Considered

### 1. Month-Based Grouping
**Deferred:** Day-based is more granular; can add month view later

### 2. Horizontal Timeline
**Rejected:** Vertical scrolling is more natural for photo browsing

### 3. Calendar View
**Deferred:** More complex UI; timeline is simpler for MVP

## Future Enhancements

1. Month/year grouping modes
2. Timeline scrubber for quick navigation
3. Animated transitions between dates
4. Timeline search/filter integration
5. Export timeline as PDF/slideshow
