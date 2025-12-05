# Design Document

## Overview

This feature extends the existing EXIF metadata extraction to include camera and lens information, then adds filtering UI components similar to the existing location and color filters. The implementation leverages the existing filter infrastructure and EXIF parsing capabilities.

## Architecture

The camera/lens filtering system integrates with the existing filter architecture:

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  CameraFilter    │  │  useFilteredPhotos Hook      ││
│  │  Component       │  │  (extended with camera/lens) ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                  Rust Backend                            │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  EXIF Extractor  │  │  Camera Statistics           ││
│  │  (enhanced)      │  │  Commands                    ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: Enhanced EXIF Extraction

**Extend Photo Model:**
```rust
pub struct Photo {
    // ... existing fields
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
}
```

**EXIF Extraction Enhancement:**
- Extract `Make` tag (camera manufacturer)
- Extract `Model` tag (camera model)
- Extract `LensModel` tag (lens information)
- Normalize manufacturer names (e.g., "NIKON CORPORATION" → "Nikon")

### Backend: Camera Statistics Commands

```rust
#[tauri::command]
fn get_camera_statistics() -> Result<CameraStats, String>

#[tauri::command]
fn get_lens_statistics() -> Result<LensStats, String>

pub struct CameraStats {
    pub cameras: Vec<CameraInfo>,
}

pub struct CameraInfo {
    pub make: String,
    pub model: String,
    pub count: usize,
    pub percentage: f32,
}
```

### Frontend: CameraFilter Component

Similar to ColorFilter and LocationFilter:
- Dropdown with camera makes
- Nested dropdown for models within selected make
- Separate lens filter dropdown
- Display photo counts for each option
- Clear filter button

### Frontend: Store Integration

Extend `appStore.ts`:
```typescript
interface AppStore {
    // ... existing fields
    cameraFilter: { make: string | null; model: string | null };
    lensFilter: string | null;
    setCameraFilter: (make: string | null, model: string | null) => void;
    setLensFilter: (lens: string | null) => void;
}
```

### Frontend: useFilteredPhotos Hook Extension

Add camera/lens filtering logic:
```typescript
const filteredPhotos = useMemo(() => {
    return photos.filter(photo => {
        // ... existing filters
        if (cameraFilter.make && photo.camera_make !== cameraFilter.make) return false;
        if (cameraFilter.model && photo.camera_model !== cameraFilter.model) return false;
        if (lensFilter && photo.lens_model !== lensFilter) return false;
        return true;
    });
}, [photos, cameraFilter, lensFilter, /* other filters */]);
```

## Data Models

No new data structures needed - extends existing Photo model with optional fields.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Camera filter exclusivity
*For any* photo collection and camera make filter, all returned photos should have that camera make or have null camera_make.
**Validates: Requirements 1.1, 1.3**

### Property 2: Model filter implies make
*For any* photo collection with camera model filter active, all returned photos should have the corresponding camera make.
**Validates: Requirements 2.2, 2.3**

### Property 3: Lens filter independence
*For any* photo collection and lens filter, the lens filter should work independently of camera filters.
**Validates: Requirements 3.1, 3.3**

### Property 4: Statistics accuracy
*For any* photo collection, the sum of camera counts in statistics should equal the total number of photos with camera metadata.
**Validates: Requirements 4.1, 4.2**

### Property 5: Filter combination
*For any* photo collection with multiple filters active, returned photos should satisfy all filter criteria simultaneously.
**Validates: Requirements 5.1, 5.2**

## Error Handling

- Missing EXIF data: Categorize as "Unknown Camera" or "Unknown Lens"
- Malformed EXIF: Log warning and continue processing
- Filter with no matches: Display empty state with clear message

## Testing Strategy

### Unit Tests
- Test EXIF extraction for various camera brands
- Test camera make normalization
- Test filter logic with various combinations
- Test statistics calculation accuracy

### Integration Tests
- Test full flow: index → extract → filter → display
- Test filter combinations with existing filters
- Test performance with large libraries

## Implementation Details

### EXIF Tag Mapping

Common EXIF tags to extract:
- `Make` (0x010F): Camera manufacturer
- `Model` (0x0110): Camera model
- `LensModel` (0xA434): Lens model
- `LensMake` (0xA433): Lens manufacturer (optional)

### Camera Make Normalization

Normalize common variations:
- "NIKON CORPORATION" → "Nikon"
- "Canon" → "Canon" (already normalized)
- "SONY" → "Sony"
- "FUJIFILM" → "Fujifilm"

### UI Layout

Add camera/lens filters to FilterBar:
```
[Year ▼] [Month ▼] [Country ▼] [Color ●] [Camera ▼] [Lens ▼] [Clear All]
```

## Performance Considerations

- Camera/lens data extracted during initial indexing (no additional scan needed)
- Filter operations are client-side (no backend calls during filtering)
- Statistics calculated on-demand (cached in frontend)
- Minimal impact on existing performance

## Alternative Approaches Considered

### 1. Separate Camera Management UI
**Rejected:** Adds complexity; simple filters are sufficient for MVP

### 2. Camera Brand Icons
**Deferred:** Nice-to-have but not essential for functionality

### 3. Lens Database Integration
**Deferred:** Would require external API; use EXIF data directly for MVP

## Future Enhancements

1. Camera/lens usage timeline (photos per month by gear)
2. Gear comparison view (side-by-side photos from different cameras)
3. Lens focal length filtering
4. Aperture/ISO filtering
5. Export gear usage reports
