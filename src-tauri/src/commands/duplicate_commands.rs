use crate::duplicate_detector::DuplicateDetector;

/// Find duplicate photos using perceptual hashing
/// 
/// # Arguments
/// * `photo_paths` - List of photo paths to check for duplicates
/// * `threshold` - Hamming distance threshold (0-64, lower = more similar)
///   - 0-5: Very similar (likely duplicates)
///   - 6-10: Similar (possible duplicates)
///   - 11-20: Somewhat similar
///   - 20+: Different images
/// 
/// # Returns
/// * `Ok(Vec<Vec<String>>)` - Groups of duplicate photo paths
/// * `Err(String)` - User-friendly error message
#[tauri::command]
pub fn find_duplicates_command(
    photo_paths: Vec<String>,
    threshold: u32,
) -> Result<Vec<Vec<String>>, String> {
    let detector = DuplicateDetector::new();
    detector.find_duplicates(&photo_paths, threshold)
}
