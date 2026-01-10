use crate::file_watcher::FileWatcher;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{State, Window};

/// Shared state for the file watcher
pub struct FileWatcherState {
    pub watcher: Mutex<Option<FileWatcher>>,
}

/// Start watching a directory for file system changes
#[tauri::command]
pub fn start_file_watcher_command(
    path: String,
    window: Window,
    state: State<FileWatcherState>,
) -> Result<(), String> {
    let mut watcher_lock = state.watcher.lock().unwrap();
    
    // Stop existing watcher if any
    *watcher_lock = None;
    
    // Create new watcher
    let watcher = FileWatcher::new(PathBuf::from(path), window)?;
    *watcher_lock = Some(watcher);
    
    Ok(())
}

/// Stop the file watcher
#[tauri::command]
pub fn stop_file_watcher_command(
    state: State<FileWatcherState>,
) -> Result<(), String> {
    let mut watcher_lock = state.watcher.lock().unwrap();
    *watcher_lock = None;
    Ok(())
}

/// Check if file watcher is running
#[tauri::command]
pub fn is_file_watcher_running_command(
    state: State<FileWatcherState>,
) -> Result<bool, String> {
    let watcher_lock = state.watcher.lock().unwrap();
    Ok(watcher_lock.is_some())
}

/// Get the currently watched path
#[tauri::command]
pub fn get_watched_path_command(
    state: State<FileWatcherState>,
) -> Result<Option<String>, String> {
    let watcher_lock = state.watcher.lock().unwrap();
    Ok(watcher_lock.as_ref().map(|w| w.watched_path().to_string_lossy().to_string()))
}
