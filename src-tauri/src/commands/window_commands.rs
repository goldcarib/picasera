use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// Open the backup window
#[tauri::command]
pub async fn open_backup_window(app_handle: AppHandle) -> Result<(), String> {
    // Check if window already exists
    if let Some(window) = app_handle.get_webview_window("backup") {
        // Window exists, just focus it
        window.set_focus().map_err(|e| e.to_string())?;
        return Ok(());
    }

    // Create new backup window
    let _window = WebviewWindowBuilder::new(
        &app_handle,
        "backup",
        WebviewUrl::App("index.html#/backup".into()),
    )
    .title("Cloud Backup")
    .inner_size(800.0, 600.0)
    .min_inner_size(600.0, 400.0)
    .resizable(true)
    .center()
    .build()
    .map_err(|e| format!("Failed to create backup window: {}", e))?;

    Ok(())
}

/// Close the backup window
#[tauri::command]
pub async fn close_backup_window(app_handle: AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("backup") {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Focus the backup window (bring to front)
#[tauri::command]
pub async fn focus_backup_window(app_handle: AppHandle) -> Result<(), String> {
    if let Some(window) = app_handle.get_webview_window("backup") {
        window.set_focus().map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("Backup window is not open".to_string())
    }
}

/// Check if backup window is open
#[tauri::command]
pub async fn is_backup_window_open(app_handle: AppHandle) -> Result<bool, String> {
    Ok(app_handle.get_webview_window("backup").is_some())
}
