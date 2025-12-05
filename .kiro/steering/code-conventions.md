# Code Conventions

## General Principles

- **Clarity over cleverness**: Write code that is easy to understand and maintain
- **Consistency**: Follow established patterns throughout the codebase
- **Performance-conscious**: Always consider the impact on large photo libraries (10,000+ items)
- **Type safety**: Leverage TypeScript and Rust's type systems fully

## Rust Backend Conventions

### File Organization

```
src-tauri/
├── src/
│   ├── main.rs           # App entry point, Tauri setup
│   ├── commands/         # Tauri command handlers
│   ├── indexer.rs        # Photo indexing logic
│   ├── models.rs         # Data structures and types
│   └── utils.rs          # Helper functions
```

### Naming Conventions

- **Files**: `snake_case.rs`
- **Modules**: `snake_case`
- **Structs/Enums**: `PascalCase`
- **Functions/Variables**: `snake_case`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Tauri Commands**: `snake_case` (e.g., `scan_directory`, `get_photo_metadata`)

### Code Style

**Error Handling**
```rust
// GOOD: Return Result with user-friendly error messages
#[tauri::command]
fn scan_directory(path: String) -> Result<Vec<Photo>, String> {
    let path_buf = PathBuf::from(&path);
    if !path_buf.exists() {
        return Err(format!("Directory not found: {}", path));
    }
    // ... implementation
}

// BAD: Using unwrap() or expect() in command handlers
#[tauri::command]
fn scan_directory(path: String) -> Vec<Photo> {
    let path_buf = PathBuf::from(&path).unwrap(); // DON'T DO THIS
    // ...
}
```

**Type Definitions**
```rust
// GOOD: Use serde for serialization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub path: String,
    pub date_created: i64,
    pub width: u32,
    pub height: u32,
}

// GOOD: Use PathBuf internally, convert to String for frontend
fn process_photo(path: PathBuf) -> Result<Photo, String> {
    // ... work with PathBuf
    Ok(Photo {
        path: path.to_string_lossy().to_string(),
        // ...
    })
}
```

**File Extension Validation**
```rust
// GOOD: Explicit whitelist checking
const ALLOWED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif"];

fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ALLOWED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}
```

### Documentation

```rust
/// Scans a directory recursively for supported image files.
///
/// # Arguments
/// * `path` - The directory path to scan
/// * `recursive` - Whether to scan subdirectories
///
/// # Returns
/// * `Ok(Vec<Photo>)` - List of discovered photos
/// * `Err(String)` - User-friendly error message
#[tauri::command]
fn scan_directory(path: String, recursive: bool) -> Result<Vec<Photo>, String> {
    // ...
}
```

## React/TypeScript Frontend Conventions

### File Organization

```
src/
├── components/
│   ├── GalleryGrid.tsx
│   ├── PhotoViewer.tsx
│   └── AlbumManager.tsx
├── hooks/
│   ├── useTauri.ts
│   └── usePhotoStore.ts
├── stores/
│   └── photoStore.ts
├── types/
│   └── index.ts
└── App.tsx
```

### Naming Conventions

- **Files**: `PascalCase.tsx` for components, `camelCase.ts` for utilities
- **Components**: `PascalCase`
- **Hooks**: `useCamelCase`
- **Functions/Variables**: `camelCase`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Types/Interfaces**: `PascalCase`

### Code Style

**Component Structure**
```typescript
// GOOD: Functional components with TypeScript
interface GalleryGridProps {
  photos: Photo[];
  onPhotoClick: (photo: Photo) => void;
}

export const GalleryGrid: React.FC<GalleryGridProps> = ({ photos, onPhotoClick }) => {
  // Hooks at the top
  const [selectedIndex, setSelectedIndex] = useState<number | null>(null);
  
  // Event handlers
  const handleClick = (photo: Photo, index: number) => {
    setSelectedIndex(index);
    onPhotoClick(photo);
  };
  
  // Render
  return (
    <div className="grid gap-4 p-4">
      {photos.map((photo, index) => (
        <img
          key={photo.path}
          src={photo.path}
          alt=""
          onClick={() => handleClick(photo, index)}
          className="cursor-pointer hover:opacity-80 transition-opacity"
        />
      ))}
    </div>
  );
};

// BAD: Class components
class GalleryGrid extends React.Component { /* ... */ }
```

**Tauri Invocation Pattern**
```typescript
// GOOD: Centralized error handling in custom hook
export const useTauri = () => {
  const scanDirectory = async (path: string): Promise<Photo[]> => {
    try {
      const result = await invoke<Photo[]>('scan_directory', { path });
      return result;
    } catch (error) {
      console.error('Failed to scan directory:', error);
      throw new Error(`Could not scan directory: ${error}`);
    }
  };
  
  return { scanDirectory };
};

// Usage in component
const { scanDirectory } = useTauri();
const photos = await scanDirectory('/path/to/photos');
```

**State Management with Zustand**
```typescript
// GOOD: Typed store with clear actions
interface PhotoStore {
  photos: Photo[];
  selectedAlbum: string | null;
  setPhotos: (photos: Photo[]) => void;
  selectAlbum: (albumId: string | null) => void;
}

export const usePhotoStore = create<PhotoStore>((set) => ({
  photos: [],
  selectedAlbum: null,
  setPhotos: (photos) => set({ photos }),
  selectAlbum: (albumId) => set({ selectedAlbum: albumId }),
}));
```

**Styling with Tailwind**
```typescript
// GOOD: Tailwind utilities directly in JSX
<div className="flex flex-col h-screen bg-gray-900">
  <header className="px-6 py-4 border-b border-gray-800">
    <h1 className="text-2xl font-semibold text-white">Picasero</h1>
  </header>
  <main className="flex-1 overflow-auto">
    {/* content */}
  </main>
</div>

// BAD: Separate CSS files or inline styles
<div style={{ display: 'flex', flexDirection: 'column' }}>
```

### Type Definitions

```typescript
// GOOD: Match Rust types exactly
export interface Photo {
  path: string;
  date_created: number;
  width: number;
  height: number;
}

export interface Album {
  id: string;
  name: string;
  photo_paths: string[];
  created_at: number;
}
```

## Performance Guidelines

### Backend

- Use `rayon` for parallel processing when scanning large directories
- Implement thumbnail generation with caching to avoid repeated work
- Use `Arc` and `Mutex` for shared state across threads
- Profile with `cargo flamegraph` for bottlenecks

### Frontend

- Always use virtualization for lists/grids with 100+ items
- Debounce filter operations (300ms minimum)
- Lazy load images with `loading="lazy"`
- Use `React.memo()` for expensive components
- Avoid inline function definitions in render methods

```typescript
// GOOD: Memoized component
export const PhotoThumbnail = React.memo<PhotoThumbnailProps>(({ photo }) => {
  return <img src={photo.path} alt="" loading="lazy" />;
});

// GOOD: Debounced search
const [searchTerm, setSearchTerm] = useState('');
const debouncedSearch = useMemo(
  () => debounce((term: string) => performSearch(term), 300),
  []
);
```

## Testing Conventions

### Rust Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_is_supported_image() {
        assert!(is_supported_image(Path::new("photo.jpg")));
        assert!(is_supported_image(Path::new("photo.PNG")));
        assert!(!is_supported_image(Path::new("video.mp4")));
    }
}
```

### TypeScript Tests

```typescript
describe('GalleryGrid', () => {
  it('renders photos correctly', () => {
    const photos = [
      { path: '/photo1.jpg', date_created: 123, width: 800, height: 600 },
    ];
    render(<GalleryGrid photos={photos} onPhotoClick={jest.fn()} />);
    expect(screen.getByRole('img')).toBeInTheDocument();
  });
});
```

## Git Commit Conventions

Use conventional commits format:

```
feat: add album creation functionality
fix: resolve thumbnail caching issue
perf: optimize directory scanning with parallel processing
docs: update README with installation instructions
refactor: extract EXIF parsing into separate module
test: add property tests for photo indexing
```

## Code Review Checklist

- [ ] All Tauri commands return `Result<T, String>`
- [ ] No `unwrap()` or `panic!()` in production code paths
- [ ] File extensions validated against whitelist
- [ ] Tailwind CSS used for all styling (no separate CSS files)
- [ ] Components are functional with proper TypeScript types
- [ ] Performance considered for large datasets (10,000+ items)
- [ ] Error messages are user-friendly
- [ ] Tests added for new functionality
