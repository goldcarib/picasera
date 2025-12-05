---
inclusion: always
---

# Technology Stack

## Core Stack

| Layer | Technology | Notes |
|-------|-----------|-------|
| Desktop Framework | Tauri | Latest stable - mandatory |
| Backend Language | Rust | Stable toolchain - mandatory for file I/O and indexing |
| Frontend Framework | React + TypeScript | Functional components and hooks only |
| Styling | Tailwind CSS | All component styling must use Tailwind utilities |
| State Management | Zustand | Preferred over Redux/Context for performance |
| Frontend-Backend Bridge | Tauri invoke | Only method for frontend-Rust communication |

## Key Dependencies

**Frontend (src/)**
- `zustand` - Primary application state management
- `react-responsive-masonry` - GalleryGrid masonry layout
- `lucide-react` - All application icons

**Backend (src-tauri/)**
- `rusqlite` - SQLite database for photo index and metadata storage
- `serde` / `serde_json` - Data serialization for settings and cache metadata
- `walkdir` - Recursive directory scanning in indexer.rs
- `image` crate - Image processing, thumbnail generation, and metadata reading

## Mandatory Development Rules

### Rust Backend Rules

**Error Handling**
- All `#[tauri::command]` functions MUST return `Result<T, String>`
- Error strings must be user-friendly and suitable for display/logging

**File Paths**
- Always use `std::path::PathBuf` for file handling
- Convert to `String` only when necessary for frontend display

**Indexing**
- `indexer.rs` MUST explicitly check file extensions against allowed list: `.jpg`, `.png`, `.webp`, `.heic`, `.avif`, `.tiff`
- Reject files not matching these extensions before adding to index

### React/TypeScript Frontend Rules

**Styling**
- Use Tailwind CSS utility classes directly in JSX
- DO NOT generate separate `.css` files or use CSS-in-JS solutions

**Tauri Invocation**
- Wrap all Rust command calls in `useTauri` hook
- Always handle catch blocks to log/display errors gracefully

**Performance**
- Implement virtualization or debounced rendering for GalleryGrid
- Must handle 10,000+ items without performance degradation
- Target 60fps for all UI interactions

**Data Flow**
- Frontend is read-only regarding filesystem
- All write operations (saving index, creating albums) MUST be delegated to Rust backend
- Maintain clear separation of concerns

## Architecture Patterns

- **Backend**: Handle all filesystem operations, database queries, and file I/O
- **Frontend**: Pure UI rendering and user interactions
- **Communication**: Use typed Tauri commands with proper error handling
- **State**: Keep UI state in Zustand, persist data via Rust backend
- **Performance**: Offload heavy operations to Rust, keep React rendering lightweight

## Common Commands

```bash
# Development
npm run tauri dev

# Testing
npm test
cargo test

# Building
npm run tauri build

# Type checking
npm run type-check
cargo check
```
