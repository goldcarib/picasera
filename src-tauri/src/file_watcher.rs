use notify::{Watcher, RecursiveMode, Event, EventKind, event::{CreateKind, RemoveKind, ModifyKind}};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::thread;
use tauri::{Emitter, Window};

/// File system watcher for detecting changes to photo directories
pub struct FileWatcher {
    _watcher: notify::RecommendedWatcher,
    watched_path: PathBuf,
}

impl FileWatcher {
    /// Create a new file watcher for the given path
    pub fn new(path: PathBuf, window: Window) -> Result<Self, String> {
        let (tx, rx) = channel();
        
        // Create watcher
        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                tx.send(event).ok();
            }
        }).map_err(|e| format!("Failed to create watcher: {}", e))?;
        
        // Start watching
        watcher.watch(&path, RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch path: {}", e))?;
        
        // Spawn thread to handle events
        let watched_path_clone = path.clone();
        thread::spawn(move || {
            Self::handle_events(rx, window, watched_path_clone);
        });
        
        Ok(Self {
            _watcher: watcher,
            watched_path: path,
        })
    }
    
    /// Handle file system events
    fn handle_events(rx: Receiver<Event>, window: Window, _watched_path: PathBuf) {
        for event in rx {
            // Filter for image files only
            let paths: Vec<String> = event.paths.iter()
                .filter(|p| Self::is_image_file(p))
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            
            if paths.is_empty() {
                continue;
            }
            
            // Determine event type
            let event_type = match event.kind {
                EventKind::Create(CreateKind::File) => "create",
                EventKind::Remove(RemoveKind::File) => "remove",
                EventKind::Modify(ModifyKind::Data(_)) => "modify",
                _ => continue,  // Ignore other events
            };
            
            // Emit event to frontend
            let payload = serde_json::json!({
                "type": event_type,
                "paths": paths,
            });
            
            if let Err(e) = window.emit("fs-change", payload) {
                eprintln!("Failed to emit fs-change event: {}", e);
            }
        }
    }
    
    /// Check if a file is a supported image format
    fn is_image_file(path: &Path) -> bool {
        const SUPPORTED_EXTENSIONS: &[&str] = &[
            "jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif", "bmp", "gif",
            "cr2", "cr3", "nef", "arw", "dng", "raf", "orf", "rw2", "pef", "ptx",
            "3fr", "iiq", "k25", "kdc", "mrw", "raw", "rwl", "x3f", "nrw", "srf", "sr2"
        ];
        
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
            .unwrap_or(false)
    }
    
    /// Get the watched path
    pub fn watched_path(&self) -> &Path {
        &self.watched_path
    }
}
