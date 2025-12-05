use picasera_extension_api::*;
use img_hash::{HasherConfig, ImageHash, Hasher};
use std::collections::HashMap;

fn main() {
    run_extension(|input| {
        // Get similarity threshold from settings (default 90%)
        let threshold = input
            .settings
            .get("threshold")
            .and_then(|v| v.as_u64())
            .unwrap_or(90) as u8;
        
        eprintln!("Finding duplicates with threshold: {}%", threshold);
        eprintln!("Processing {} photos", input.photos.len());
        
        // Compute hashes for all photos
        let mut hashes: Vec<(String, ImageHash)> = Vec::new();
        let hasher = HasherConfig::new().to_hasher();
        
        for photo in &input.photos {
            match compute_hash(&photo.path, &hasher) {
                Ok(hash) => {
                    hashes.push((photo.path.clone(), hash));
                }
                Err(e) => {
                    eprintln!("Failed to hash {}: {}", photo.path, e);
                }
            }
        }
        
        // Find duplicates
        let mut duplicates: HashMap<String, Vec<String>> = HashMap::new();
        let mut processed: Vec<String> = Vec::new();
        
        for i in 0..hashes.len() {
            if processed.contains(&hashes[i].0) {
                continue;
            }
            
            let mut group = vec![hashes[i].0.clone()];
            
            for j in (i + 1)..hashes.len() {
                if processed.contains(&hashes[j].0) {
                    continue;
                }
                
                let distance = hashes[i].1.dist(&hashes[j].1);
                let similarity = 100 - (distance as f32 / 64.0 * 100.0) as u8;
                
                if similarity >= threshold {
                    group.push(hashes[j].0.clone());
                    processed.push(hashes[j].0.clone());
                }
            }
            
            if group.len() > 1 {
                duplicates.insert(hashes[i].0.clone(), group);
            }
            
            processed.push(hashes[i].0.clone());
        }
        
        eprintln!("Found {} duplicate groups", duplicates.len());
        
        // Return results
        Ok(ExtensionOutput {
            success: true,
            message: Some(format!("Found {} groups of duplicates", duplicates.len())),
            created_files: vec![],
            modified_files: vec![],
            data: Some(serde_json::to_value(duplicates).unwrap()),
        })
    });
}

fn compute_hash(path: &str, hasher: &Hasher) -> Result<ImageHash, String> {
    // Load the image file using img_hash's re-exported image crate
    let img = img_hash::image::open(path)
        .map_err(|e| format!("Failed to open image: {}", e))?;
    
    // Hash the image using the hasher
    Ok(hasher.hash_image(&img))
}
