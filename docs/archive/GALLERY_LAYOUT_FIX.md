# Gallery Layout Toggle - Build Fix

## Issue
App failed to launch with error:
```
[ERROR] Could not resolve "prop-types"
node_modules/react-responsive-masonry/es/ResponsiveMasonry/index.js:2:22
```

## Root Cause
The `react-responsive-masonry` library requires `prop-types` as a peer dependency, but it wasn't installed.

## Solution
Installed the missing dependency:
```bash
npm install prop-types
```

## Additional Fix
Removed unused import in `src-tauri/src/indexer/metadata.rs`:
- Removed: `use crate::location_extractor;`
- This was causing a compiler warning

## Verification
✅ App now launches successfully
✅ Vite dev server running on http://localhost:1420/
✅ Rust compilation completed with only minor warnings (unused code)
✅ Cache repair runs successfully on startup

## Status
**RESOLVED** - App is now running correctly with the new gallery layout toggle feature.
