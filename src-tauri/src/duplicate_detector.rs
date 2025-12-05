use img_hash::{HasherConfig, ImageHash};
use std::collections::{HashMap, HashSet};
use std::path::Path;

pub struct DuplicateDetector;

impl DuplicateDetector {
    pub fn new() -> Self {
        Self
    }

    /// Hash a single image
    fn hash_image(&self, path: &Path) -> Result<ImageHash, String> {
        // img_hash uses its own image version, so we need to use that
        let img = img_hash::image::open(path)
            .map_err(|e| format!("Failed to open image: {}", e))?;
        
        let hasher = HasherConfig::new().hash_size(8, 8).to_hasher();
        Ok(hasher.hash_image(&img))
    }

    /// Find duplicate groups in a list of photos
    /// Returns groups of photo paths that are similar within the threshold
    pub fn find_duplicates(
        &self,
        photos: &[String],
        threshold: u32,
    ) -> Result<Vec<Vec<String>>, String> {
        eprintln!("Finding duplicates in {} photos with threshold {}...", photos.len(), threshold);
        
        // Hash all images sequentially (parallel processing has threading issues with img_hash)
        let mut hashes: HashMap<String, ImageHash> = HashMap::new();
        for path in photos {
            match self.hash_image(Path::new(path)) {
                Ok(hash) => {
                    hashes.insert(path.clone(), hash);
                }
                Err(e) => {
                    eprintln!("Failed to hash {}: {}", path, e);
                }
            }
        }

        eprintln!("Successfully hashed {} images", hashes.len());

        // Find similar images
        let mut groups: Vec<Vec<String>> = Vec::new();
        let mut processed: HashSet<String> = HashSet::new();

        for (path1, hash1) in &hashes {
            if processed.contains(path1) {
                continue;
            }

            let mut group = vec![path1.clone()];
            
            for (path2, hash2) in &hashes {
                if path1 == path2 || processed.contains(path2) {
                    continue;
                }

                let distance = hash1.dist(hash2);
                if distance <= threshold {
                    group.push(path2.clone());
                    processed.insert(path2.clone());
                }
            }

            if group.len() > 1 {
                groups.push(group);
            }
            processed.insert(path1.clone());
        }

        eprintln!("Found {} duplicate groups", groups.len());
        Ok(groups)
    }
}

impl Default for DuplicateDetector {
    fn default() -> Self {
        Self::new()
    }
}
