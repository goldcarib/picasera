# Picasera

A fast, local-first desktop photo library application for organizing and viewing large collections (10,000+ files). Modern Picasa replacement: lightweight, performant, multi-platform, and focused on local control.

## Prerequisites

### Windows
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) with C++ development tools
- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://www.rust-lang.org/tools/install)

### macOS
- Xcode Command Line Tools: `xcode-select --install`
- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://www.rust-lang.org/tools/install)

### Linux
- Build essentials: `sudo apt install build-essential libssl-dev libgtk-3-dev libwebkit2gtk-4.0-dev`
- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://www.rust-lang.org/tools/install)

## Project Structure

```
picasera/
├── src/                          # React frontend
│   ├── components/               # UI components
│   ├── hooks/                    # Custom React hooks
│   ├── stores/                   # Zustand state management
│   ├── types/                    # TypeScript type definitions
│   └── App.tsx                   # Main app component
│
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── commands/             # Tauri command handlers
│   │   ├── indexer/              # Photo indexing logic
│   │   ├── cache/                # Thumbnail caching
│   │   ├── models.rs             # Data structures
│   │   └── main.rs               # App entry point
│   └── Cargo.toml
│
└── .kiro/steering/               # Project documentation
    ├── product.md                # Product requirements
    ├── tech.md                   # Technology stack
    ├── code-conventions.md       # Coding standards
    ├── security-policies.md      # Security guidelines
    ├── design.md                 # Architecture patterns
    └── tasks.md                  # Implementation roadmap
```

## Getting Started

1. **Install dependencies:**
   ```bash
   npm install
   ```

2. **Run development server:**
   ```bash
   npm run tauri dev
   ```

3. **Build for production:**
   ```bash
   npm run tauri build
   ```

## First-Time Setup

On first launch, Picasera will:
1. Prompt you to select a photo directory
2. Scan and index your photos
3. Generate thumbnails in the background
4. Create a local SQLite database for metadata

All data stays on your machine - no cloud services required.

## Development

### Tech Stack
- **Desktop Framework:** Tauri 2.x
- **Backend:** Rust (stable toolchain)
- **Frontend:** React + TypeScript
- **Styling:** Tailwind CSS
- **State Management:** Zustand
- **Icons:** lucide-react

### Key Features (MVP)
- ✅ Directory scanning and photo indexing
- ✅ Masonry grid photo gallery
- ✅ Full-screen photo viewer with keyboard navigation
- ✅ Date-based filtering (year/month)
- ✅ Virtual albums (non-destructive)
- ✅ Basic image editing (rotate, crop)
- ✅ EXIF metadata viewer
- ✅ Thumbnail caching for performance

### Performance Targets
- Index 10,000 photos in under 60 seconds
- Grid scrolling at 60fps
- App startup in under 2 seconds with cached index

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/)
- [Tauri Extension](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode)
- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Documentation

See the `.kiro/steering/` directory for detailed documentation:
- `product.md` - Product vision and requirements
- `tech.md` - Technology stack details
- `code-conventions.md` - Coding standards and patterns
- `security-policies.md` - Security best practices
- `design.md` - Architecture and design patterns
- `tasks.md` - Implementation roadmap

## License

[Add your license here]
