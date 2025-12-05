use std::path::{Path, PathBuf};

/// Utility for generating unique filenames for edited images
pub struct FilenameGenerator;

impl FilenameGenerator {
    /// Generate an edited filename with the specified operation suffix
    /// 
    /// # Examples
    /// 
    /// ```
    /// use std::path::Path;
    /// let original = Path::new("/photos/vacation.jpg");
    /// let edited = FilenameGenerator::generate_edited_name(original, "rotated");
    /// // Returns: /photos/vacation_rotated.jpg
    /// ```
    pub fn generate_edited_name(original_path: &Path, suffix: &str) -> PathBuf {
        let parent = original_path.parent().unwrap_or_else(|| Path::new(""));
        let stem = original_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");
        let extension = original_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg");
        
        let new_filename = format!("{}_{}.{}", stem, suffix, extension);
        parent.join(new_filename)
    }

    /// Ensure the path is unique by appending numeric suffixes if needed
    /// 
    /// # Examples
    /// 
    /// ```
    /// use std::path::Path;
    /// let path = Path::new("/photos/vacation_rotated.jpg");
    /// let unique = FilenameGenerator::ensure_unique(path);
    /// // If file exists, returns: /photos/vacation_rotated_1.jpg
    /// // If that exists too, returns: /photos/vacation_rotated_2.jpg
    /// // etc.
    /// ```
    pub fn ensure_unique(path: &Path) -> PathBuf {
        if !path.exists() {
            return path.to_path_buf();
        }
        
        let parent = path.parent().unwrap_or_else(|| Path::new(""));
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg");
        
        let mut counter = 1;
        loop {
            let new_filename = format!("{}_{}.{}", stem, counter, extension);
            let new_path = parent.join(new_filename);
            
            if !new_path.exists() {
                return new_path;
            }
            
            counter += 1;
            
            // Safety check to prevent infinite loops
            if counter > 10000 {
                // Fallback to timestamp-based name
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                let fallback_filename = format!("{}_{}.{}", stem, timestamp, extension);
                return parent.join(fallback_filename);
            }
        }
    }

    /// Generate a unique edited filename combining both operations
    /// 
    /// This is a convenience method that combines generate_edited_name and ensure_unique
    pub fn generate_unique_edited_name(original_path: &Path, suffix: &str) -> PathBuf {
        let edited_path = Self::generate_edited_name(original_path, suffix);
        Self::ensure_unique(&edited_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    
    #[cfg(test)]
    use quickcheck::TestResult;
    use quickcheck_macros::quickcheck;

    fn create_temp_file(path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, b"test")?;
        Ok(())
    }

    #[test]
    fn test_generate_edited_name() {
        let original = PathBuf::from("/photos/vacation.jpg");
        let edited = FilenameGenerator::generate_edited_name(&original, "rotated");
        
        assert_eq!(edited, PathBuf::from("/photos/vacation_rotated.jpg"));
    }

    #[test]
    fn test_generate_edited_name_with_multiple_extensions() {
        let original = PathBuf::from("/photos/my.photo.jpg");
        let edited = FilenameGenerator::generate_edited_name(&original, "cropped");
        
        assert_eq!(edited, PathBuf::from("/photos/my.photo_cropped.jpg"));
    }

    #[test]
    fn test_generate_edited_name_preserves_extension() {
        let original = PathBuf::from("/photos/image.png");
        let edited = FilenameGenerator::generate_edited_name(&original, "filtered");
        
        assert_eq!(edited, PathBuf::from("/photos/image_filtered.png"));
    }

    #[test]
    fn test_ensure_unique_when_file_does_not_exist() {
        let path = PathBuf::from("/nonexistent/path/test.jpg");
        let unique = FilenameGenerator::ensure_unique(&path);
        
        assert_eq!(unique, path);
    }

    #[test]
    fn test_ensure_unique_with_existing_file() {
        // Create a temporary directory for testing
        let temp_dir = std::env::temp_dir().join("picasero_test_filename");
        fs::create_dir_all(&temp_dir).unwrap();
        
        // Create a test file
        let original = temp_dir.join("test.jpg");
        create_temp_file(&original).unwrap();
        
        // Ensure unique should return a different name
        let unique = FilenameGenerator::ensure_unique(&original);
        assert_eq!(unique, temp_dir.join("test_1.jpg"));
        
        // Create the _1 file and test again
        create_temp_file(&unique).unwrap();
        let unique2 = FilenameGenerator::ensure_unique(&original);
        assert_eq!(unique2, temp_dir.join("test_2.jpg"));
        
        // Cleanup
        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_generate_unique_edited_name() {
        let temp_dir = std::env::temp_dir().join("picasero_test_unique");
        fs::create_dir_all(&temp_dir).unwrap();
        
        let original = temp_dir.join("photo.jpg");
        create_temp_file(&original).unwrap();
        
        // First edited version should not have a number
        let edited1 = FilenameGenerator::generate_unique_edited_name(&original, "rotated");
        assert_eq!(edited1, temp_dir.join("photo_rotated.jpg"));
        
        // Create the edited file
        create_temp_file(&edited1).unwrap();
        
        // Second edited version should have _1
        let edited2 = FilenameGenerator::generate_unique_edited_name(&original, "rotated");
        assert_eq!(edited2, temp_dir.join("photo_rotated_1.jpg"));
        
        // Cleanup
        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_filename_with_no_extension() {
        let original = PathBuf::from("/photos/image");
        let edited = FilenameGenerator::generate_edited_name(&original, "rotated");
        
        // Should default to .jpg
        assert_eq!(edited, PathBuf::from("/photos/image_rotated.jpg"));
    }

    #[test]
    fn test_filename_with_special_characters() {
        let original = PathBuf::from("/photos/my photo (1).jpg");
        let edited = FilenameGenerator::generate_edited_name(&original, "rotated");
        
        assert_eq!(edited, PathBuf::from("/photos/my photo (1)_rotated.jpg"));
    }

    // Property-Based Tests
    // Feature: image-editing, Property 2: Edited filename uniqueness
    // Validates: Requirements 1.2, 1.4
    
    #[quickcheck]
    fn prop_edited_filename_differs_from_original(stem: String, suffix: String) -> TestResult {
        // Skip empty or invalid inputs
        if stem.is_empty() || suffix.is_empty() || stem.contains('\0') || suffix.contains('\0') {
            return TestResult::discard();
        }
        
        let original = PathBuf::from(format!("/test/{}.jpg", stem));
        let edited = FilenameGenerator::generate_edited_name(&original, &suffix);
        
        // The edited filename should be different from the original
        TestResult::from_bool(edited != original)
    }

    // Feature: image-editing, Property 3: Filename conflict resolution
    // Validates: Requirements 7.2, 9.4
    
    #[quickcheck]
    fn prop_ensure_unique_always_returns_nonexistent_path(base_name: String) -> TestResult {
        // Skip empty or invalid inputs
        if base_name.is_empty() || base_name.contains('\0') {
            return TestResult::discard();
        }
        
        // Use a temp directory that we know doesn't have these files
        let temp_dir = std::env::temp_dir().join(format!("picasero_prop_test_{}", 
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()));
        
        let path = temp_dir.join(format!("{}.jpg", base_name));
        let unique = FilenameGenerator::ensure_unique(&path);
        
        // The returned path should not exist (since we're using a fresh temp dir)
        TestResult::from_bool(!unique.exists())
    }

    // Feature: image-editing, Property 12: Distinct filenames for multiple edits
    // Validates: Requirements 7.5
    
    #[quickcheck]
    fn prop_multiple_edits_generate_distinct_filenames(stem: String) -> TestResult {
        // Skip empty or invalid inputs
        if stem.is_empty() || stem.contains('\0') {
            return TestResult::discard();
        }
        
        let temp_dir = std::env::temp_dir().join(format!("picasero_multi_edit_{}", 
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()));
        fs::create_dir_all(&temp_dir).ok();
        
        let original = temp_dir.join(format!("{}.jpg", stem));
        
        // Generate first edited version
        let edited1 = FilenameGenerator::generate_unique_edited_name(&original, "rotated");
        
        // Create the file to simulate it existing
        if let Err(_) = fs::write(&edited1, b"test") {
            fs::remove_dir_all(&temp_dir).ok();
            return TestResult::discard();
        }
        
        // Generate second edited version
        let edited2 = FilenameGenerator::generate_unique_edited_name(&original, "rotated");
        
        // Cleanup
        fs::remove_dir_all(&temp_dir).ok();
        
        // The two edited filenames should be different
        TestResult::from_bool(edited1 != edited2)
    }

}
