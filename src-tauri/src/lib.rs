pub mod models;
mod indexer;
mod commands;
mod share_windows;
mod repository;
mod cache;
mod image_processor;
mod filename_generator;
mod duplicate_detector;
mod raw_processor;
mod thumbnail_service;
mod embedded_thumbnail;
mod color_extractor;
mod geocoder;
mod location_extractor;
// REMOVED: Face and object detection modules (unused AI features)
// pub mod face_detector;
// mod face_detection_worker;
// pub mod object_detector;
// pub mod object_database;
// mod object_detection_worker;
// pub mod semantic_groups;
pub mod database;
pub mod migration;
pub mod credential_store;
pub mod backup_provider;
pub mod google_oauth_config;
pub mod oauth2_client;
pub mod token_storage;
pub mod google_drive_client;
pub mod backup_manager_google;
pub mod backup_queue;
// Old providers - commented out for Google Drive MVP
// pub mod ssh_provider;
// pub mod ftp_provider;
// pub mod s3_provider;
// pub mod dropbox_provider;
pub mod google_drive_provider;
mod extension_directory;
mod extension_manager;
mod extension_manifest;
mod extension_models;
mod extension_permissions;
mod extension_process;
mod extension_protocol;
mod extension_registry;
mod extension_resources;
// pub mod encryption; // Not needed for MVP - can add later
pub mod encryption_stub; // Stub module to allow compilation without encryption
pub use encryption_stub as encryption; // Alias for compatibility
pub mod backup_manager;
pub mod backup_worker;
pub mod bandwidth_limiter;
pub mod network_monitor;
// REMOVED: Model downloader (unused AI feature)
// pub mod model_downloader;
pub mod color_extraction_worker;
pub mod color_grading;
mod file_watcher;
pub mod advanced_image_loading;

use tauri::{Emitter, Manager};

#[cfg(test)]
mod performance_test;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

/// Checks if a file path has a supported image extension
fn is_supported_image_file(path: &str) -> bool {
    let supported_extensions = [
        "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif", "bmp", "gif",
        "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2", "pef", "ptx",
        "3fr", "iiq", "k25", "kdc", "mrw", "raw", "rwl", "x3f", "nrw", "srf", "sr2"
    ];
    
    if let Some(ext) = std::path::Path::new(path).extension() {
        if let Some(ext_str) = ext.to_str() {
            return supported_extensions.contains(&ext_str.to_lowercase().as_str());
        }
    }
    
    false
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(commands::ThumbnailServiceState {
            service: std::sync::Mutex::new(None),
        })
        // REMOVED: Object detection worker state (unused AI feature)
        // .manage(commands::object_commands::ObjectDetectionWorkerState {
        //     worker: std::sync::Mutex::new(None),
        // })
        .manage(commands::backup_commands::BackupManagerState(
            std::sync::Arc::new(tokio::sync::Mutex::new(backup_manager::BackupManager::new()))
        ))
        .manage(commands::backup_commands::BackupWorkerState(
            std::sync::Arc::new(std::sync::Mutex::new(backup_worker::BackupWorker::new()))
        ))
        .manage(commands::backup_commands::BackupProviderState(
            std::sync::Arc::new(std::sync::Mutex::new(None))
        ))
        .manage(commands::backup_commands::EncryptionKeyState(
            std::sync::Arc::new(std::sync::Mutex::new(None))
        ))
        .manage(commands::google_drive_commands::OAuth2ClientState(
            std::sync::Arc::new(tokio::sync::Mutex::new(None))
        ))
        .manage(commands::google_drive_commands::CsrfTokenState(
            std::sync::Arc::new(tokio::sync::Mutex::new(None))
        ))
        .manage(commands::google_backup_commands::GoogleBackupManagerState(
            std::sync::Arc::new(tokio::sync::Mutex::new(backup_manager_google::GoogleBackupManager::new()))
        ))
        .manage(commands::google_backup_commands::BackupQueueState(
            std::sync::Arc::new(tokio::sync::Mutex::new(backup_queue::BackupQueue::new()))
        ))
        .manage(commands::extension_commands::ExtensionManagerState(
            std::sync::Mutex::new(None)
        ))
        .manage(commands::file_watcher_commands::FileWatcherState {
            watcher: std::sync::Mutex::new(None),
        })

        .setup(|app| {
            // Handle file opening from command line arguments (for "Open With" functionality)
            let args: Vec<String> = std::env::args().collect();
            
            // Check if a file path was passed (skip first arg which is the executable)
            if args.len() > 1 {
                let file_path = &args[1];
                
                // Validate it's a supported image file
                if is_supported_image_file(file_path) {
                    eprintln!("Opening file from command line: {}", file_path);
                    
                    // Emit event to frontend to open this file
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.emit("open-file", file_path.clone());
                    }
                }
            }
            
            // Check if migration from JSON to SQLite is needed
            match migration::needs_migration() {
                Ok(true) => {
                    println!("Migration needed, starting automatic migration...");
                    if let Err(e) = migration::migrate_from_json() {
                        eprintln!("Migration failed: {}", e);
                        eprintln!("Application will continue using JSON files");
                    }
                }
                Ok(false) => {
                    println!("No migration needed");
                }
                Err(e) => {
                    eprintln!("Failed to check migration status: {}", e);
                }
            }
            
            // Initialize database schema if needed
            match database::Database::new() {
                Ok(db) => {
                    if let Err(e) = db.initialize_schema() {
                        eprintln!("Failed to initialize database schema: {}", e);
                    }
                    
                    // Run album hierarchy migration if needed
                    if let Err(e) = migration::migrate_albums_to_hierarchy() {
                        eprintln!("Failed to migrate albums to hierarchy: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Failed to open database: {}", e);
                }
            }
            
            // REMOVED: Model downloader cleanup (unused AI feature)
            // match model_downloader::ModelDownloader::new() {
            //     Ok(downloader) => {
            //         if let Err(e) = downloader.cleanup_partial_downloads() {
            //             eprintln!("Failed to cleanup partial model downloads: {}", e);
            //         }
            //     }
            //     Err(e) => {
            //         eprintln!("Failed to initialize model downloader: {}", e);
            //     }
            // }
            
            // Note: Cache size check removed from startup for faster loading
            // It will run on-demand when needed
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::scan_directory_with_albums_command,
            commands::get_system_folders_command,
            commands::scan_multiple_directories_command,
            commands::scan_all_drives_command,
            commands::start_scan_command,
            commands::cancel_scan_command,
            commands::get_scan_status,
            commands::start_incremental_scan_command,
            commands::index_single_photo_command,
            commands::extract_exif_command,
            commands::delete_photo_command,
            commands::show_in_folder_command,
            share_windows::share_photo_windows,
            commands::load_index_command,
            commands::save_index_command,
            commands::get_index_path_command,
            commands::clear_index_command,
            commands::create_album_command,
            commands::get_albums_command,
            commands::add_photo_to_album_command,
            commands::remove_photo_from_album_command,
            commands::rename_album_command,
            commands::delete_album_command,
            commands::get_cached_thumbnail_command,
            commands::get_thumbnail_command,
            commands::get_cache_stats_command,
            commands::clear_cache_command,
            commands::batch_generate_thumbnails_command,
            commands::remove_thumbnail_command,
            commands::batch_remove_thumbnails_command,
            commands::batch_check_thumbnails_command,
            commands::rotate_image_command,
            commands::crop_image_command,
            commands::apply_filters_command,
            commands::apply_color_grading_command,
            commands::load_settings_command,
            commands::save_settings_command,
            commands::get_settings_path_command,
            commands::find_duplicates_command,
            commands::start_thumbnail_service_command,
            commands::stop_thumbnail_service_command,
            commands::is_thumbnail_service_running_command,
            commands::detect_missing_thumbnails_command,
            commands::extract_photo_colors,
            commands::reindex_colors,
            commands::filter_photos_by_color,
            commands::get_color_statistics,
            commands::get_color_extraction_status,
            commands::start_color_extraction,
            commands::pause_color_extraction,
            commands::resume_color_extraction,
            commands::stop_color_extraction,
            commands::get_photos_without_colors_count,
            commands::clear_all_colors_and_reextract,
            commands::reindex_locations,
            commands::get_country_statistics,
            commands::get_database_stats,
            commands::get_database_path,
            commands::is_using_sqlite,
            // REMOVED: Face detection commands (unused AI features)
            // commands::detect_faces,
            // commands::save_faces,
            // commands::load_faces,
            // commands::start_face_detection_batch,
            // commands::pause_face_detection_batch,
            // commands::resume_face_detection_batch,
            // commands::stop_face_detection_batch,
            // commands::get_face_detection_status,
            // commands::get_face_detection_stats,
            // commands::tag_face,
            // commands::get_all_people,
            // commands::get_faces_by_person,
            // commands::remove_face_tag,
            // commands::delete_person,
            // commands::get_similar_faces,
            // REMOVED: Object detection commands (unused AI features)
            // commands::object_commands::detect_objects,
            // commands::object_commands::get_object_classes,
            // commands::object_commands::is_object_detection_available,
            // commands::object_commands::save_detections,
            // commands::object_commands::load_detections,
            // commands::object_commands::get_detected_classes,
            // commands::object_commands::filter_photos_by_objects,
            // commands::object_commands::get_object_class_counts,
            // commands::object_commands::remove_detections,
            // commands::object_commands::add_manual_object_tag,
            // commands::object_commands::remove_object_tag,
            // commands::object_commands::start_object_detection_batch,
            // commands::object_commands::pause_object_detection_batch,
            // commands::object_commands::resume_object_detection_batch,
            // commands::object_commands::stop_object_detection_batch,
            // commands::object_commands::get_object_detection_status,
            // commands::object_commands::search_objects_semantic,
            // commands::object_commands::get_semantic_groups,
            // commands::object_commands::get_semantic_group_classes,
            // commands::object_commands::suggest_activities_for_photo,
            // commands::object_commands::get_activity_tags_for_photo,
            // commands::object_commands::add_activity_tag,
            // commands::object_commands::remove_activity_tag,
            // commands::object_commands::reject_activity_suggestion,
            // commands::object_commands::get_activity_counts,
            commands::backup_commands::get_backup_config,
            commands::backup_commands::set_backup_config,
            commands::backup_commands::save_backup_config,
            commands::backup_commands::load_backup_config,
            commands::backup_commands::set_backup_scope,
            commands::backup_commands::set_bandwidth_config,
            commands::backup_commands::set_schedule_config,
            commands::backup_commands::connect_cloud_provider,
            commands::backup_commands::reconnect_backup_provider,
            commands::backup_commands::start_backup,
            commands::backup_commands::pause_backup,
            commands::backup_commands::get_backup_status,
            commands::backup_commands::add_to_backup_queue,
            commands::backup_commands::get_backup_queue_size,
            commands::backup_commands::clear_backup_queue,
            commands::backup_commands::needs_backup,
            commands::backup_commands::detect_backup_changes,
            commands::backup_commands::load_backup_state,
            commands::backup_commands::save_backup_state,
            commands::backup_commands::restore_photos,
            commands::backup_commands::list_available_backups,
            commands::google_drive_commands::start_google_drive_auth,
            commands::google_drive_commands::complete_google_drive_auth,
            commands::google_drive_commands::disconnect_google_drive,
            commands::google_drive_commands::is_google_drive_connected,
            commands::google_drive_commands::refresh_google_drive_token,
            commands::google_backup_commands::is_backup_connected,
            commands::google_backup_commands::upload_photo_to_drive,
            commands::google_backup_commands::list_backup_files,
            commands::google_backup_commands::add_photo_to_backup_queue,
            commands::start_file_watcher_command,
            commands::stop_file_watcher_command,
            commands::is_file_watcher_running_command,
            commands::get_watched_path_command,
            commands::google_backup_commands::get_backup_queue_status,
            commands::google_backup_commands::process_backup_queue,
            commands::google_backup_commands::clear_google_backup_queue,
            commands::google_backup_commands::download_backup_photo,
            commands::google_backup_commands::get_google_backup_status,
            commands::google_backup_commands::get_google_backup_queue_size,
            commands::google_backup_commands::start_google_backup,
            commands::google_backup_commands::pause_google_backup,
            commands::google_backup_commands::resume_google_backup,
            commands::google_backup_commands::process_entire_backup_queue,
            commands::google_backup_commands::add_photos_to_backup_queue,
            // REMOVED: Model commands (unused AI features)
            // commands::model_commands::download_yolo_model_command,
            // commands::model_commands::download_face_model_command,
            // commands::model_commands::check_model_status,
            // commands::model_commands::cleanup_partial_model_downloads,
            // commands::model_commands::verify_model_integrity,
            commands::preset_commands::save_color_grading_preset,
            commands::preset_commands::load_color_grading_preset,
            commands::preset_commands::get_color_grading_presets,
            commands::preset_commands::delete_color_grading_preset,
            commands::window_commands::open_backup_window,
            commands::window_commands::close_backup_window,
            commands::window_commands::focus_backup_window,
            commands::window_commands::is_backup_window_open,
            commands::extension_commands::init_extension_manager,
            commands::extension_commands::get_extensions,
            commands::extension_commands::get_extension,
            commands::extension_commands::execute_extension,
            commands::extension_commands::set_extension_enabled,
            commands::extension_commands::get_extension_settings_schema,
            commands::extension_commands::save_extension_settings,
            commands::extension_commands::load_extension_settings,
            commands::extension_commands::reload_extensions,
            commands::extension_commands::get_extensions_by_hook_type,
            commands::set_photo_rating,
            commands::batch_set_rating,
            commands::get_rating_statistics,
            commands::add_rating_column_manually,
            commands::save_photo_tags_command,
            commands::get_photo_tags_command,
            commands::search_tags_command,
            commands::get_all_tags_command,
            commands::batch_save_tags_command,
            commands::read_image_as_data_url,
            commands::read_thumbnail_as_data_url,
            commands::init_advanced_image_loading,
            commands::load_image_progressive,
            commands::load_image_size,
            commands::preload_adjacent_images,
            commands::cancel_preloads,
            commands::get_advanced_cache_statistics,
            commands::get_preload_status,
            commands::clear_advanced_cache,
            commands::update_advanced_cache_config,
            commands::get_advanced_image_metrics,
            commands::is_advanced_image_loading_available,
            commands::get_default_advanced_image_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
