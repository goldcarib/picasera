# Design Patterns and Architecture

## Architectural Overview

Picasero follows a clean separation between backend (Rust) and frontend (React) with Tauri as the bridge. The architecture prioritizes performance, security, and maintainability.

```
┌─────────────────────────────────────────────────────────┐
│                    React Frontend                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  Components  │  │    Stores    │  │    Hooks     │  │
│  │  (UI Layer)  │  │   (Zustand)  │  │  (useTauri)  │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                     Rust Backend                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │   Commands   │  │   Indexer    │  │    Models    │  │
│  │  (Handlers)  │  │  (Scanner)   │  │    (Data)    │  │
│  └──────────────┘  └──────────────┘  └──────────────┘  │
└─────────────────────────────────────────────────────────┘
                          │
                    Filesystem
                          │
                  ┌───────────────┐
                  │  User Photos  │
                  │  Index Files  │
                  └───────────────┘
```

## Core Design Principles

### 1. Separation of Concerns

**Backend Responsibilities:**
- All filesystem operations (read, write, scan)
- Photo indexing and metadata extraction
- Data persistence (index files, album definitions)
- Thumbnail generation and caching
- EXIF data parsing

**Frontend Responsibilities:**
- UI rendering and user interactions
- State management (UI state only)
- User input collection and validation
- Display logic and formatting

**Never:**
- Frontend should never access filesystem directly
- Backend should never contain UI logic
- Mix presentation and business logic

### 2. Performance-First Design

All design decisions must consider the 10,000+ photo use case:

- **Lazy Loading**: Load data only when needed
- **Virtualization**: Render only visible items
- **Caching**: Cache expensive operations (thumbnails, metadata)
- **Parallel Processing**: Use multi-threading for I/O operations
- **Debouncing**: Delay expensive operations until user input stabilizes

### 3. Security by Design

- Validate all inputs at the boundary
- Canonicalize paths before filesystem access
- Fail closed on errors
- Never expose internal paths or system details to users
- Minimize Tauri allowlist permissions

## Data Flow Patterns

### Pattern 1: Initial Photo Indexing

```
User selects folder
    ↓
Frontend: invoke('scan_directory', { path })
    ↓
Backend: Validate path → Scan recursively → Extract metadata
    ↓
Backend: Return Photo[] to frontend
    ↓
Frontend: Store in Zustand → Render grid
    ↓
Backend: Persist index to disk (async)
```

### Pattern 2: Photo Viewing

```
User clicks thumbnail
    ↓
Frontend: Update selectedPhoto state
    ↓
Frontend: Render full-screen viewer
    ↓
Frontend: invoke('get_full_resolution', { path })
    ↓
Backend: Validate path → Read file → Return bytes
    ↓
Frontend: Display image
```

### Pattern 3: Album Management

```
User creates album
    ↓
Frontend: Validate name → invoke('create_album', { name })
    ↓
Backend: Generate ID → Create Album struct → Persist
    ↓
Backend: Return Album to frontend
    ↓
Frontend: Update albums store → Refresh UI
```

## Component Design Patterns

### Container/Presenter Pattern

Separate data fetching from presentation:

```typescript
// Container: Handles data and logic
export const GalleryContainer: React.FC = () => {
  const { photos, loading } = usePhotoStore();
  const { scanDirectory } = useTauri();
  
  const handleScan = async (path: string) => {
    const results = await scanDirectory(path);
    usePhotoStore.getState().setPhotos(results);
  };
  
  return <GalleryGrid photos={photos} loading={loading} />;
};

// Presenter: Pure UI component
export const GalleryGrid: React.FC<GalleryGridProps> = ({ photos, loading }) => {
  if (loading) return <LoadingSpinner />;
  return (
    <div className="grid gap-4">
      {photos.map(photo => <PhotoThumbnail key={photo.path} photo={photo} />)}
    </div>
  );
};
```

### Custom Hooks Pattern

Encapsulate Tauri invocations and error handling:

```typescript
export const useTauri = () => {
  const handleError = (operation: string, error: unknown) => {
    console.error(`${operation} failed:`, error);
    // Could integrate with toast notifications here
    throw new Error(`${operation} failed: ${error}`);
  };
  
  return {
    scanDirectory: async (path: string) => {
      try {
        return await invoke<Photo[]>('scan_directory', { path });
      } catch (error) {
        handleError('Scan directory', error);
      }
    },
    
    createAlbum: async (name: string) => {
      try {
        return await invoke<Album>('create_album', { name });
      } catch (error) {
        handleError('Create album', error);
      }
    },
  };
};
```

### Memoization Pattern

Optimize expensive renders:

```typescript
// Memoize individual items
export const PhotoThumbnail = React.memo<PhotoThumbnailProps>(
  ({ photo, onSelect }) => {
    return (
      <img
        src={photo.path}
        alt=""
        onClick={() => onSelect(photo)}
        loading="lazy"
        className="cursor-pointer hover:opacity-80"
      />
    );
  },
  (prev, next) => prev.photo.path === next.photo.path
);

// Memoize expensive computations
const filteredPhotos = useMemo(() => {
  return photos.filter(photo => {
    if (yearFilter && photo.year !== yearFilter) return false;
    if (monthFilter && photo.month !== monthFilter) return false;
    return true;
  });
}, [photos, yearFilter, monthFilter]);
```

## State Management Design

### Zustand Store Structure

```typescript
interface AppStore {
  // Photo data
  photos: Photo[];
  selectedPhoto: Photo | null;
  
  // Albums
  albums: Album[];
  selectedAlbum: string | null;
  
  // Filters
  yearFilter: number | null;
  monthFilter: number | null;
  
  // UI state
  viewMode: 'grid' | 'fullscreen';
  loading: boolean;
  
  // Actions
  setPhotos: (photos: Photo[]) => void;
  selectPhoto: (photo: Photo | null) => void;
  addAlbum: (album: Album) => void;
  setFilters: (year: number | null, month: number | null) => void;
  setViewMode: (mode: 'grid' | 'fullscreen') => void;
}
```

**Design Rules:**
- Keep stores flat (avoid deep nesting)
- Actions should be simple setters
- Complex logic belongs in hooks or components
- Never store derived data (compute with useMemo)

## Backend Design Patterns

### Command Handler Pattern

All Tauri commands follow consistent structure:

```rust
#[tauri::command]
fn command_name(param: Type) -> Result<ReturnType, String> {
    // 1. Validate inputs
    let validated = validate_input(param)?;
    
    // 2. Perform operation
    let result = perform_operation(validated)
        .map_err(|e| format!("Operation failed: {}", e))?;
    
    // 3. Return result
    Ok(result)
}
```

### Repository Pattern

Separate data access from business logic:

```rust
// models.rs - Data structures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub path: String,
    pub date_created: i64,
    pub width: u32,
    pub height: u32,
}

// repository.rs - Data access
pub struct PhotoRepository {
    index_path: PathBuf,
}

impl PhotoRepository {
    pub fn load_index(&self) -> Result<Vec<Photo>, String> {
        // Load from disk
    }
    
    pub fn save_index(&self, photos: &[Photo]) -> Result<(), String> {
        // Save to disk
    }
}

// commands.rs - Business logic
#[tauri::command]
fn get_photos() -> Result<Vec<Photo>, String> {
    let repo = PhotoRepository::new()?;
    repo.load_index()
}
```

### Builder Pattern

For complex object construction:

```rust
pub struct IndexBuilder {
    path: PathBuf,
    recursive: bool,
    include_hidden: bool,
    extensions: Vec<String>,
}

impl IndexBuilder {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            recursive: true,
            include_hidden: false,
            extensions: vec!["jpg", "png", "webp"].iter().map(|s| s.to_string()).collect(),
        }
    }
    
    pub fn recursive(mut self, recursive: bool) -> Self {
        self.recursive = recursive;
        self
    }
    
    pub fn build(self) -> Result<Vec<Photo>, String> {
        // Perform indexing with configured options
    }
}

// Usage
let photos = IndexBuilder::new(path)
    .recursive(true)
    .build()?;
```

## Error Handling Design

### Frontend Error Boundaries

```typescript
class ErrorBoundary extends React.Component<Props, State> {
  componentDidCatch(error: Error, errorInfo: React.ErrorInfo) {
    console.error('Component error:', error, errorInfo);
    // Log to error tracking service if configured
  }
  
  render() {
    if (this.state.hasError) {
      return <ErrorFallback />;
    }
    return this.props.children;
  }
}
```

### Backend Error Types

```rust
// Define specific error types
pub enum AppError {
    PathNotFound(String),
    InvalidFormat(String),
    PermissionDenied(String),
    IoError(std::io::Error),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::PathNotFound(p) => write!(f, "Path not found: {}", p),
            AppError::InvalidFormat(msg) => write!(f, "Invalid format: {}", msg),
            AppError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            AppError::IoError(e) => write!(f, "I/O error: {}", e),
        }
    }
}

// Convert to String for Tauri
impl From<AppError> for String {
    fn from(err: AppError) -> String {
        err.to_string()
    }
}
```

## Performance Optimization Patterns

### Thumbnail Caching Strategy

```rust
pub struct ThumbnailCache {
    cache_dir: PathBuf,
    max_size_mb: usize,
}

impl ThumbnailCache {
    pub fn get_or_generate(&self, photo_path: &Path) -> Result<PathBuf, String> {
        let cache_key = self.generate_cache_key(photo_path);
        let cache_path = self.cache_dir.join(&cache_key);
        
        if cache_path.exists() {
            return Ok(cache_path);
        }
        
        // Generate thumbnail
        let thumbnail = self.generate_thumbnail(photo_path)?;
        self.save_thumbnail(&cache_path, thumbnail)?;
        
        Ok(cache_path)
    }
    
    fn generate_cache_key(&self, path: &Path) -> String {
        // Use hash of path + modification time
        format!("{:x}", hash(path))
    }
}
```

### Virtual Scrolling Pattern

```typescript
import { FixedSizeGrid } from 'react-window';

export const VirtualGalleryGrid: React.FC<Props> = ({ photos }) => {
  const columnCount = Math.floor(window.innerWidth / 200);
  const rowCount = Math.ceil(photos.length / columnCount);
  
  const Cell = ({ columnIndex, rowIndex, style }: CellProps) => {
    const index = rowIndex * columnCount + columnIndex;
    if (index >= photos.length) return null;
    
    return (
      <div style={style}>
        <PhotoThumbnail photo={photos[index]} />
      </div>
    );
  };
  
  return (
    <FixedSizeGrid
      columnCount={columnCount}
      columnWidth={200}
      height={window.innerHeight}
      rowCount={rowCount}
      rowHeight={200}
      width={window.innerWidth}
    >
      {Cell}
    </FixedSizeGrid>
  );
};
```

### Debouncing Pattern

```typescript
export const useDebounce = <T,>(value: T, delay: number): T => {
  const [debouncedValue, setDebouncedValue] = useState<T>(value);
  
  useEffect(() => {
    const handler = setTimeout(() => {
      setDebouncedValue(value);
    }, delay);
    
    return () => clearTimeout(handler);
  }, [value, delay]);
  
  return debouncedValue;
};

// Usage
const SearchBar: React.FC = () => {
  const [searchTerm, setSearchTerm] = useState('');
  const debouncedSearch = useDebounce(searchTerm, 300);
  
  useEffect(() => {
    if (debouncedSearch) {
      performSearch(debouncedSearch);
    }
  }, [debouncedSearch]);
  
  return <input value={searchTerm} onChange={e => setSearchTerm(e.target.value)} />;
};
```

## Testing Design

### Unit Test Structure

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_feature_name() {
        // Arrange
        let input = setup_test_data();
        
        // Act
        let result = function_under_test(input);
        
        // Assert
        assert_eq!(result, expected_value);
    }
}
```

### Integration Test Pattern

```typescript
describe('Photo Gallery Integration', () => {
  beforeEach(() => {
    // Setup mock Tauri invoke
    mockIPC((cmd, args) => {
      if (cmd === 'scan_directory') {
        return Promise.resolve(mockPhotos);
      }
    });
  });
  
  it('loads and displays photos', async () => {
    render(<App />);
    
    // Trigger scan
    fireEvent.click(screen.getByText('Scan Directory'));
    
    // Wait for photos to load
    await waitFor(() => {
      expect(screen.getAllByRole('img')).toHaveLength(mockPhotos.length);
    });
  });
});
```

## File Structure Design

```
picasero/
├── src/                          # React frontend
│   ├── components/
│   │   ├── gallery/
│   │   │   ├── GalleryGrid.tsx
│   │   │   ├── PhotoThumbnail.tsx
│   │   │   └── VirtualGrid.tsx
│   │   ├── viewer/
│   │   │   ├── FullscreenViewer.tsx
│   │   │   └── ExifPanel.tsx
│   │   └── albums/
│   │       ├── AlbumList.tsx
│   │       └── AlbumManager.tsx
│   ├── hooks/
│   │   ├── useTauri.ts
│   │   ├── usePhotoStore.ts
│   │   └── useDebounce.ts
│   ├── stores/
│   │   └── appStore.ts
│   ├── types/
│   │   └── index.ts
│   └── App.tsx
│
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── photo_commands.rs
│   │   │   └── album_commands.rs
│   │   ├── indexer/
│   │   │   ├── mod.rs
│   │   │   ├── scanner.rs
│   │   │   └── metadata.rs
│   │   ├── cache/
│   │   │   ├── mod.rs
│   │   │   └── thumbnail_cache.rs
│   │   ├── models.rs
│   │   ├── repository.rs
│   │   └── main.rs
│   └── Cargo.toml
│
└── .kiro/steering/               # Project documentation
    ├── product.md
    ├── tech.md
    ├── code-conventions.md
    ├── security-policies.md
    └── design.md
```

## Design Decision Log

### Why Zustand over Redux?

- Simpler API with less boilerplate
- Better TypeScript support out of the box
- Smaller bundle size
- Sufficient for our use case (no complex middleware needed)

### Why Flat JSON over SQLite for Index?

- Simpler implementation for MVP
- Faster for small-to-medium libraries (<50k photos)
- Easy to inspect and debug
- Can migrate to SQLite later if needed

### Why Masonry Layout?

- Better space utilization for photos of varying aspect ratios
- More visually interesting than rigid grid
- Industry standard (Pinterest, Google Photos)

### Why Local-First?

- Privacy: User data never leaves their machine
- Performance: No network latency
- Reliability: Works offline
- Simplicity: No backend infrastructure to maintain

## Anti-Patterns to Avoid

### ❌ Don't: Direct Filesystem Access from Frontend

```typescript
// WRONG
const photo = fs.readFileSync(path); // Frontend can't do this
```

### ❌ Don't: Storing Derived State

```typescript
// WRONG
interface Store {
  photos: Photo[];
  photoCount: number; // Derived from photos.length
}

// RIGHT
interface Store {
  photos: Photo[];
}
const photoCount = photos.length; // Compute when needed
```

### ❌ Don't: Mixing UI and Business Logic

```typescript
// WRONG
const GalleryGrid = () => {
  const scanDirectory = async () => {
    const files = await invoke('scan_directory');
    const filtered = files.filter(/* complex logic */);
    // ... more business logic
    setPhotos(filtered);
  };
};

// RIGHT - Extract to hook
const usePhotoScanner = () => {
  const scanDirectory = async () => {
    const files = await invoke('scan_directory');
    return processFiles(files);
  };
  return { scanDirectory };
};
```

### ❌ Don't: Blocking the UI Thread

```rust
// WRONG - Synchronous long operation
#[tauri::command]
fn scan_directory(path: String) -> Result<Vec<Photo>, String> {
    // This blocks for seconds/minutes
    scan_recursively(&path)
}

// RIGHT - Use async or progress callbacks
#[tauri::command]
async fn scan_directory(path: String, window: Window) -> Result<Vec<Photo>, String> {
    // Emit progress events
    window.emit("scan-progress", progress)?;
    scan_recursively(&path).await
}
```

## Design Review Checklist

When implementing new features, verify:

- [ ] Backend handles all filesystem operations
- [ ] Frontend only manages UI state
- [ ] All Tauri commands return `Result<T, String>`
- [ ] Paths are validated and canonicalized
- [ ] Performance considered for 10,000+ items
- [ ] Components are memoized where appropriate
- [ ] Error handling provides user-friendly messages
- [ ] Types match between Rust and TypeScript
- [ ] Security implications reviewed
- [ ] Tests cover core functionality
