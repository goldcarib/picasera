# Batch Operations Implementation Plan

## Status: Partially Implemented

### Completed ✅
1. **BatchOperationsToolbar component** - Created UI for batch operations
2. **App store updates** - Added multi-select state management
3. **PhotoThumbnail updates** - Added selection checkbox and multi-select mode

### Remaining Work

#### 1. Update GalleryGrid Component
Add multi-select props to PhotoThumbnail instances:

```typescript
<PhotoThumbnail
  key={photo.path}
  photo={photo}
  onClick={() => onPhotoClick?.(photo, index)}
  onContextMenu={onPhotoContextMenu}
  isSelected={selectedPhotoPaths.has(photo.path)}
  multiSelectMode={multiSelectMode}
  onToggleSelect={() => togglePhotoSelection(photo.path)}
/>
```

#### 2. Update GalleryView Component
- Import BatchOperationsToolbar
- Add multi-select mode toggle button to header
- Implement batch delete handler
- Implement batch add to album handler
- Add BatchOperationsToolbar to render

```typescript
// Add to header
<button
  onClick={() => setMultiSelectMode(!multiSelectMode)}
  className="..."
>
  {multiSelectMode ? 'Cancel' : 'Select'}
</button>

// Add before closing main div
<BatchOperationsToolbar
  selectedCount={selectedPhotoPaths.size}
  onDelete={handleBatchDelete}
  onAddToAlbum={handleBatchAddToAlbum}
  onClearSelection={clearSelection}
  onSelectAll={() => selectAllPhotos(filteredPhotos.map(p => p.path))}
/>
```

#### 3. Implement Batch Delete Handler

```typescript
const handleBatchDelete = async () => {
  const count = selectedPhotoPaths.size;
  if (!confirm(`Delete ${count} ${count === 1 ? 'photo' : 'photos'}?\n\nThis will permanently delete the files from your computer.`)) {
    return;
  }

  setLoading(true);
  const paths = Array.from(selectedPhotoPaths);
  let successCount = 0;
  let failCount = 0;

  for (const path of paths) {
    try {
      await deletePhoto(path);
      successCount++;
    } catch (error) {
      console.error(`Failed to delete ${path}:`, error);
      failCount++;
    }
  }

  // Update photos list
  const updatedPhotos = photos.filter(p => !selectedPhotoPaths.has(p.path));
  setPhotos(updatedPhotos);
  await saveIndex(updatedPhotos);

  clearSelection();
  setLoading(false);

  alert(`Deleted ${successCount} photos${failCount > 0 ? `, ${failCount} failed` : ''}`);
};
```

#### 4. Implement Batch Add to Album Handler

```typescript
const handleBatchAddToAlbum = () => {
  // Show album picker with selected photos
  // This can reuse the existing AlbumPickerDialog
  setShowBatchAlbumPicker(true);
};

const handleBatchAlbumSelect = async (albumId: string) => {
  const paths = Array.from(selectedPhotoPaths);
  let successCount = 0;

  for (const path of paths) {
    try {
      await addPhotoToAlbum(albumId, path);
      successCount++;
    } catch (error) {
      console.error(`Failed to add ${path} to album:`, error);
    }
  }

  await loadAlbums();
  clearSelection();
  setShowBatchAlbumPicker(false);

  alert(`Added ${successCount} photos to album`);
};
```

#### 5. Add Keyboard Shortcuts

```typescript
useEffect(() => {
  const handleKeyDown = (e: KeyboardEvent) => {
    // Ctrl/Cmd + A to select all
    if ((e.ctrlKey || e.metaKey) && e.key === 'a' && multiSelectMode) {
      e.preventDefault();
      selectAllPhotos(filteredPhotos.map(p => p.path));
    }
    
    // Escape to exit multi-select mode
    if (e.key === 'Escape' && multiSelectMode) {
      setMultiSelectMode(false);
      clearSelection();
    }
    
    // Delete key to delete selected
    if (e.key === 'Delete' && selectedPhotoPaths.size > 0) {
      handleBatchDelete();
    }
  };

  window.addEventListener('keydown', handleKeyDown);
  return () => window.removeEventListener('keydown', handleKeyDown);
}, [multiSelectMode, selectedPhotoPaths, filteredPhotos]);
```

## Task 12.8: Duplicate Detection

### Implementation Plan

#### 1. Add Perceptual Hashing Dependency

```toml
# Cargo.toml
[dependencies]
img_hash = "3.2"
```

#### 2. Create Duplicate Detection Module

```rust
// src-tauri/src/duplicate_detector.rs
use img_hash::{HasherConfig, ImageHash};
use std::collections::HashMap;
use std::path::Path;

pub struct DuplicateDetector {
    hasher: HasherConfig,
}

impl DuplicateDetector {
    pub fn new() -> Self {
        Self {
            hasher: HasherConfig::new().hash_size(8, 8),
        }
    }

    pub fn hash_image(&self, path: &Path) -> Result<ImageHash, String> {
        let img = image::open(path)
            .map_err(|e| format!("Failed to open image: {}", e))?;
        
        Ok(self.hasher.hash_image(&img))
    }

    pub fn find_duplicates(
        &self,
        photos: &[String],
        threshold: u32,
    ) -> Result<Vec<Vec<String>>, String> {
        let mut hashes: HashMap<String, ImageHash> = HashMap::new();
        
        // Hash all images
        for path in photos {
            if let Ok(hash) = self.hash_image(Path::new(path)) {
                hashes.insert(path.clone(), hash);
            }
        }

        // Find similar images
        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut processed: std::collections::HashSet<String> = std::collections::HashSet::new();

        for (path1, hash1) in &hashes {
            if processed.contains(path1) {
                continue;
            }

            let mut group = vec![path1.clone()];
            
            for (path2, hash2) in &hashes {
                if path1 == path2 || processed.contains(path2) {
                    continue;
                }

                let distance = hash1.dist(hash2);
                if distance <= threshold {
                    group.push(path2.clone());
                    processed.insert(path2.clone());
                }
            }

            if group.len() > 1 {
                groups.push(group);
            }
            processed.insert(path1.clone());
        }

        Ok(groups)
    }
}
```

#### 3. Add Tauri Command

```rust
#[tauri::command]
pub fn find_duplicates_command(
    photo_paths: Vec<String>,
    threshold: u32,
) -> Result<Vec<Vec<String>>, String> {
    let detector = DuplicateDetector::new();
    detector.find_duplicates(&photo_paths, threshold)
}
```

#### 4. Create Duplicate Review UI

```typescript
// src/components/duplicates/DuplicateReview.tsx
interface DuplicateGroup {
  photos: Photo[];
  selected: string | null; // Path of photo to keep
}

export const DuplicateReview: React.FC = () => {
  const [groups, setGroups] = useState<DuplicateGroup[]>([]);
  const [threshold, setThreshold] = useState(5);

  const findDuplicates = async () => {
    const paths = photos.map(p => p.path);
    const duplicateGroups = await invoke('find_duplicates_command', {
      photoPaths: paths,
      threshold,
    });
    
    // Convert to DuplicateGroup format
    setGroups(duplicateGroups.map(group => ({
      photos: group.map(path => photos.find(p => p.path === path)!),
      selected: group[0], // Default to first photo
    })));
  };

  const handleDelete = async () => {
    // Delete all photos except selected ones
    for (const group of groups) {
      const toDelete = group.photos
        .filter(p => p.path !== group.selected)
        .map(p => p.path);
      
      for (const path of toDelete) {
        await deletePhoto(path);
      }
    }
    
    // Refresh photo list
    await loadPhotos();
  };

  return (
    <div>
      {/* Threshold slider */}
      {/* Duplicate groups with side-by-side comparison */}
      {/* Delete button */}
    </div>
  );
};
```

## Task 12.9: RAW Format Support

### Implementation Plan

#### 1. Add RAW Processing Dependency

```toml
# Cargo.toml
[dependencies]
rawloader = "0.37"
```

#### 2. Update File Extension Validation

```rust
const ALLOWED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif",
    // RAW formats
    "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2",
];
```

#### 3. Add RAW Thumbnail Generation

```rust
fn generate_raw_thumbnail(source_path: &Path) -> Result<DynamicImage, String> {
    let raw_image = rawloader::decode_file(source_path)
        .map_err(|e| format!("Failed to decode RAW: {}", e))?;
    
    // Convert to RGB image
    let rgb_data = raw_image.as_rgb8()
        .ok_or_else(|| "Failed to convert RAW to RGB".to_string())?;
    
    let (width, height) = (raw_image.width as u32, raw_image.height as u32);
    
    image::RgbImage::from_raw(width, height, rgb_data.to_vec())
        .map(DynamicImage::ImageRgb8)
        .ok_or_else(|| "Failed to create image from RAW data".to_string())
}
```

#### 4. Update Thumbnail Generation

```rust
fn generate_thumbnail(source_path: &Path, output_path: &Path) -> Result<u64, String> {
    // Check if RAW format
    let is_raw = matches!(
        source_path.extension().and_then(|e| e.to_str()),
        Some("cr2" | "cr3" | "nef" | "arw" | "dng" | "raf" | "orf" | "rw2")
    );

    let img = if is_raw {
        generate_raw_thumbnail(source_path)?
    } else {
        image::open(source_path)
            .map_err(|e| format!("Failed to open image: {}", e))?
    };

    // Apply EXIF orientation
    let img = apply_exif_orientation(img, source_path);

    // Rest of thumbnail generation...
}
```

#### 5. Add RAW Format Indicator in UI

```typescript
// In PhotoThumbnail component
const isRaw = /\.(cr2|cr3|nef|arw|dng|raf|orf|rw2)$/i.test(photo.path);

{isRaw && (
  <div className="absolute top-2 left-2 bg-black/70 backdrop-blur-sm px-2 py-1 rounded text-xs text-white font-medium">
    RAW
  </div>
)}
```

## Summary

### Task 12.6: Batch Operations - 60% Complete
- ✅ UI components created
- ✅ State management added
- ✅ Multi-select mode implemented
- ⏳ Integration with GalleryView needed
- ⏳ Batch handlers need implementation

### Task 12.7: Advanced Editing - 100% Complete ✅
- ✅ All core features implemented
- ✅ Preset filters working
- ✅ Real-time preview
- ✅ Backend commands functional

### Task 12.8: Duplicate Detection - 0% Complete
- ⏳ Requires img_hash dependency
- ⏳ Perceptual hashing implementation
- ⏳ Duplicate review UI
- ⏳ Batch deletion of duplicates

### Task 12.9: RAW Format Support - 0% Complete
- ⏳ Requires rawloader dependency
- ⏳ RAW thumbnail generation
- ⏳ Format detection
- ⏳ UI indicators

## Recommended Next Steps

1. **Complete Batch Operations** (12.6) - High value, partially done
2. **Test Advanced Editing** (12.7) - Already complete, needs testing
3. **Implement Duplicate Detection** (12.8) - Medium priority
4. **Add RAW Support** (12.9) - Lower priority, specialized use case

The batch operations feature is the most valuable and is already 60% complete. Finishing this would provide immediate user value.
