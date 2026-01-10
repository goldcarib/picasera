use crate::location_extractor;
use crate::models::Photo;
use crate::repository;
use rayon::prelude::*;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Window};

/// Statistics about location data in the photo library
#[derive(Debug, Clone, serde::Serialize)]
pub struct LocationStatistics {
    pub total_photos: usize,
    pub photos_with_location: usize,
    pub photos_without_location: usize,
    pub countries: Vec<CountryInfo>,
}

/// Information about a country in the photo library
#[derive(Debug, Clone, serde::Serialize)]
pub struct CountryInfo {
    pub code: String,
    pub name: String,
    pub photo_count: usize,
}

/// Progress tracking for parallel processing
#[derive(Debug, Clone)]
struct ProgressTracker {
    processed: usize,
    updated: usize,
    errors: usize,
}

/// Re-index all photos to extract location data from GPS coordinates
/// Uses parallel processing with rayon for better performance
/// Emits progress events during processing
#[tauri::command]
pub async fn reindex_locations(window: Window) -> Result<LocationStatistics, String> {
    // Load current photo index
    let mut photos = repository::load_index()
        .map_err(|e| format!("Failed to load photo index: {}", e))?;

    let total = photos.len();

    // Load location cache (shared across threads)
    let cache = Arc::new(Mutex::new(
        location_extractor::load_location_cache()
            .unwrap_or_else(|_| location_extractor::LocationCache::new()),
    ));

    // Progress tracking (shared across threads)
    let progress = Arc::new(Mutex::new(ProgressTracker {
        processed: 0,
        updated: 0,
        errors: 0,
    }));

    // Clone for progress emission thread
    let progress_clone = Arc::clone(&progress);
    let window_clone = window.clone();

    // Spawn a task to emit progress every 50 photos
    let progress_handle = tokio::spawn(async move {
        let mut last_processed = 0;
        loop {
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            let current = {
                let p = progress_clone.lock().unwrap();
                p.processed
            };

            // Emit progress if we've processed 50 more photos
            if current >= last_processed + 50 || current == total {
                let p = progress_clone.lock().unwrap();
                let _ = window_clone.emit(
                    "location-reindex-progress",
                    serde_json::json!({
                        "processed": p.processed,
                        "total": total,
                        "updated": p.updated,
                        "errors": p.errors,
                    }),
                );
                last_processed = current;
            }

            // Exit when all photos are processed
            if current >= total {
                break;
            }
        }
    });

    // Process photos in parallel using rayon
    // We process in chunks and save incrementally to avoid data loss
    const CHUNK_SIZE: usize = 500;
    let num_photos = photos.len();
    
    for chunk_start in (0..num_photos).step_by(CHUNK_SIZE) {
        let chunk_end = (chunk_start + CHUNK_SIZE).min(num_photos);
        
        // Process this chunk in parallel
        photos[chunk_start..chunk_end].par_iter_mut().for_each(|photo| {
            // Skip if already has location data
            if photo.country.is_some() {
                let mut p = progress.lock().unwrap();
                p.processed += 1;
                return;
            }

            // Try to extract location from EXIF GPS data
            let result = if let Some(ref exif) = photo.exif {
                if let (Some(ref lat_str), Some(ref lon_str), Some(ref lat_ref), Some(ref lon_ref)) = (
                    &exif.gps_latitude,
                    &exif.gps_longitude,
                    &exif.gps_latitude_ref,
                    &exif.gps_longitude_ref,
                ) {
                    // Extract country with caching
                    let mut cache_guard = cache.lock().unwrap();
                    location_extractor::extract_country_from_gps(
                        lat_str,
                        lon_str,
                        lat_ref,
                        lon_ref,
                        &mut cache_guard,
                    )
                } else {
                    Err("Missing GPS data".to_string())
                }
            } else {
                Err("No EXIF data".to_string())
            };

            // Update photo and progress based on result
            let mut p = progress.lock().unwrap();
            match result {
                Ok((code, name)) => {
                    photo.country = Some(code);
                    photo.country_name = Some(name);
                    p.updated += 1;
                }
                Err(e) => {
                    // Log error but continue processing
                    eprintln!("Failed to extract location for {}: {}", photo.path, e);
                    p.errors += 1;
                }
            }
            p.processed += 1;
        });

        // Save index incrementally after each chunk to avoid data loss
        if chunk_end < num_photos {
            // Not the last chunk, save incrementally
            if let Err(e) = repository::save_index(&photos) {
                eprintln!("Warning: Failed to save index incrementally: {}", e);
            }
        }
    }

    // Wait for progress emission to complete
    let _ = progress_handle.await;

    // Save updated cache
    {
        let cache_guard = cache.lock().unwrap();
        if let Err(e) = location_extractor::save_location_cache(&cache_guard) {
            eprintln!("Warning: Failed to save location cache: {}", e);
        }
    }

    // Save final photo index
    repository::save_index(&photos)
        .map_err(|e| format!("Failed to save photo index: {}", e))?;

    // Emit final progress
    let final_progress = progress.lock().unwrap();
    let _ = window.emit(
        "location-reindex-progress",
        serde_json::json!({
            "processed": final_progress.processed,
            "total": total,
            "updated": final_progress.updated,
            "errors": final_progress.errors,
        }),
    );

    // Calculate and return statistics
    get_country_statistics_internal(&photos)
}

/// Get statistics about countries in the photo library
#[tauri::command]
pub fn get_country_statistics() -> Result<LocationStatistics, String> {
    let photos = repository::load_index()
        .map_err(|e| format!("Failed to load photo index: {}", e))?;

    get_country_statistics_internal(&photos)
}

/// Internal helper to calculate country statistics
fn get_country_statistics_internal(photos: &[Photo]) -> Result<LocationStatistics, String> {
    use std::collections::HashMap;

    let total_photos = photos.len();
    let mut photos_with_location = 0;
    let mut country_counts: HashMap<String, (String, usize)> = HashMap::new();

    for photo in photos {
        if let (Some(ref code), Some(ref name)) = (&photo.country, &photo.country_name) {
            photos_with_location += 1;
            country_counts
                .entry(code.clone())
                .and_modify(|(_, count)| *count += 1)
                .or_insert((name.clone(), 1));
        }
    }

    let photos_without_location = total_photos - photos_with_location;

    // Convert to sorted list
    let mut countries: Vec<CountryInfo> = country_counts
        .into_iter()
        .map(|(code, (name, count))| CountryInfo {
            code,
            name,
            photo_count: count,
        })
        .collect();

    // Sort by photo count (descending), then by name
    countries.sort_by(|a, b| {
        b.photo_count
            .cmp(&a.photo_count)
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(LocationStatistics {
        total_photos,
        photos_with_location,
        photos_without_location,
        countries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ExifData;

    #[test]
    fn test_country_statistics_empty() {
        let photos = vec![];
        let stats = get_country_statistics_internal(&photos).unwrap();

        assert_eq!(stats.total_photos, 0);
        assert_eq!(stats.photos_with_location, 0);
        assert_eq!(stats.photos_without_location, 0);
        assert_eq!(stats.countries.len(), 0);
    }

    #[test]
    fn test_country_statistics_with_locations() {
        let photos = vec![
            Photo {
                path: "photo1.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: Some("US".to_string()),
                country_name: Some("United States".to_string()),
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
            Photo {
                path: "photo2.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: Some("US".to_string()),
                country_name: Some("United States".to_string()),
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
            Photo {
                path: "photo3.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: Some("FR".to_string()),
                country_name: Some("France".to_string()),
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
            Photo {
                path: "photo4.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: None,
                country_name: None,
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
        ];

        let stats = get_country_statistics_internal(&photos).unwrap();

        assert_eq!(stats.total_photos, 4);
        assert_eq!(stats.photos_with_location, 3);
        assert_eq!(stats.photos_without_location, 1);
        assert_eq!(stats.countries.len(), 2);

        // Check US is first (highest count)
        assert_eq!(stats.countries[0].code, "US");
        assert_eq!(stats.countries[0].photo_count, 2);

        // Check France is second
        assert_eq!(stats.countries[1].code, "FR");
        assert_eq!(stats.countries[1].photo_count, 1);
    }

    #[test]
    fn test_country_statistics_no_locations() {
        let photos = vec![
            Photo {
                path: "photo1.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: None,
                country_name: None,
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
            Photo {
                path: "photo2.jpg".to_string(),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: None,
                country_name: None,
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            },
        ];

        let stats = get_country_statistics_internal(&photos).unwrap();

        assert_eq!(stats.total_photos, 2);
        assert_eq!(stats.photos_with_location, 0);
        assert_eq!(stats.photos_without_location, 2);
        assert_eq!(stats.countries.len(), 0);
    }

    #[test]
    fn test_progress_tracker() {
        use std::sync::{Arc, Mutex};

        let progress = Arc::new(Mutex::new(ProgressTracker {
            processed: 0,
            updated: 0,
            errors: 0,
        }));

        // Simulate parallel updates
        let handles: Vec<_> = (0..10)
            .map(|_| {
                let progress_clone = Arc::clone(&progress);
                std::thread::spawn(move || {
                    let mut p = progress_clone.lock().unwrap();
                    p.processed += 1;
                    p.updated += 1;
                })
            })
            .collect();

        // Wait for all threads
        for handle in handles {
            handle.join().unwrap();
        }

        let final_progress = progress.lock().unwrap();
        assert_eq!(final_progress.processed, 10);
        assert_eq!(final_progress.updated, 10);
        assert_eq!(final_progress.errors, 0);
    }

    #[test]
    fn test_parallel_processing_thread_safety() {
        use rayon::prelude::*;
        use std::sync::{Arc, Mutex};

        // Create test data
        let mut photos: Vec<Photo> = (0..100)
            .map(|i| Photo {
                path: format!("photo{}.jpg", i),
                date_created: 0,
                width: 100,
                height: 100,
                size: 1000,
                year: None,
                month: None,
                exif: None,
                is_raw: false,
                raw_format: None,
                dominant_colors: None,
                country: None,
                country_name: None,
                aspect_ratio: 1.0,
                rating: 0,
                tags: None,
            })
            .collect();

        let counter = Arc::new(Mutex::new(0));

        // Process in parallel
        photos.par_iter_mut().for_each(|photo| {
            // Simulate processing
            photo.country = Some("US".to_string());
            photo.country_name = Some("United States".to_string());

            let mut count = counter.lock().unwrap();
            *count += 1;
        });

        // Verify all photos were processed
        let final_count = *counter.lock().unwrap();
        assert_eq!(final_count, 100);

        // Verify all photos have location data
        let with_location = photos.iter().filter(|p| p.country.is_some()).count();
        assert_eq!(with_location, 100);
    }
}
