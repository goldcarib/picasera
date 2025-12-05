# Picasera Documentation

This directory contains all development documentation, user guides, and archived session notes.

## 📚 Directory Structure

### `/guides/` - User & Developer Guides
User-facing documentation and how-to guides:
- Extension system usage
- Performance testing
- Feature-specific guides
- Troubleshooting

### `/development/` - Development Documentation
Implementation notes, feature specs, and architecture docs:
- Feature implementation summaries
- Architecture decisions
- Performance optimizations
- Database migrations
- Spec documents

### `/archive/` - Historical Documentation
Session summaries, bug fixes, and debugging notes:
- Fix documentation
- Debug sessions
- Critical issue resolutions
- Development history

## 🔍 Finding Documentation

**Looking for how to use a feature?** → Check `/guides/`

**Want to understand implementation details?** → Check `/development/`

**Need to reference a past bug fix?** → Check `/archive/`

## 📖 Key Documents

### User Guides
- [How to Use Extensions](guides/HOW_TO_USE_EXTENSIONS.md)
- [Extension System User Guide](guides/EXTENSION_SYSTEM_USER_GUIDE.md)
- [Batch Converter Quick Start](guides/BATCH_CONVERTER_QUICK_START.md)
- [Performance Testing Guide](guides/PERFORMANCE_TESTING_GUIDE.md)

### Architecture
- [Database Architecture](development/DATABASE_ARCHITECTURE_SUMMARY.md)
- [Extension Architecture](development/EXTENSION_ARCHITECTURE_EXPLAINED.md)
- [Data Storage Locations](development/DATA_STORAGE_LOCATIONS.md)

### Feature Specs
Located in `/.kiro/specs/` - formal specifications for major features

## 🤝 Contributing

When adding new documentation:
- User guides → `/guides/`
- Implementation notes → `/development/`
- Session summaries → `/archive/` (or don't commit them)

## 📝 Notes

The `/archive/` directory contains historical development notes. These can be safely deleted if you want to reduce repository size, but they provide valuable context for understanding how features evolved.
