pub mod photo_commands;
pub mod index_commands;
pub mod album_commands;
pub mod thumbnail_commands;
pub mod edit_commands;
pub mod settings_commands;
pub mod duplicate_commands;
pub mod color_commands;
pub mod location_commands;
pub mod database_commands;
// REMOVED: AI feature commands (unused)
// pub mod face_commands;
// pub mod object_commands;
pub mod backup_commands;
pub mod google_backup_commands;
pub mod google_drive_commands;
// REMOVED: Model downloader commands (unused)
// pub mod model_commands;
pub mod preset_commands;
pub mod window_commands;
pub mod extension_commands;
pub mod tag_commands;
pub mod file_watcher_commands;
pub mod fast_image_commands;
pub mod advanced_image_commands;
pub mod streaming_scan_commands;
pub mod incremental_scan_commands;

pub use photo_commands::*;
pub use index_commands::*;
pub use album_commands::*;
pub use thumbnail_commands::*;
pub use edit_commands::*;
pub use settings_commands::*;
pub use duplicate_commands::*;
pub use color_commands::*;
pub use location_commands::*;
pub use database_commands::*;
// REMOVED: AI feature command exports (unused)
// pub use face_commands::*;
// pub use object_commands::*;
pub use backup_commands::*;
pub use google_drive_commands::*;
pub use google_backup_commands::*;
// REMOVED: Model downloader command exports (unused)
// pub use model_commands::*;
pub use preset_commands::*;
pub use window_commands::*;
pub use extension_commands::*;
pub use tag_commands::*;
pub use file_watcher_commands::*;
pub use streaming_scan_commands::*;
pub use incremental_scan_commands::*;
pub use fast_image_commands::*;
pub use advanced_image_commands::*;
pub use streaming_scan_commands::*;
