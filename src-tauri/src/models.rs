use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Photo {
    pub path: String,
    pub date_created: i64,
    pub width: u32,
    pub height: u32,
    pub size: u64,
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub exif: Option<ExifData>,
    pub is_raw: bool,
    pub raw_format: Option<String>, // e.g., "Canon RAW", "Nikon RAW"
    pub dominant_colors: Option<Vec<RgbColor>>, // Top 3-5 dominant colors
    pub country: Option<String>, // ISO 3166-1 alpha-2 country code (e.g., "US", "FR")
    pub country_name: Option<String>, // Full country name (e.g., "United States")
    #[serde(default)]
    pub aspect_ratio: f64, // width / height (e.g., 1.5 for 3:2, 1.33 for 4:3)
    #[serde(default)]
    pub rating: i32, // 0 = unrated, 1-5 = star rating
    #[serde(default)]
    pub tags: Option<Vec<Tag>>, // Manual tags applied to this photo
}

#[derive(Debug, Clone, Serialize, Deserialize, Eq, Hash, PartialEq)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifData {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub iso: Option<String>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub focal_length: Option<String>,
    pub gps_latitude: Option<String>,
    pub gps_longitude: Option<String>,
    pub gps_latitude_ref: Option<String>,  // N or S
    pub gps_longitude_ref: Option<String>, // E or W
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub photo_paths: Vec<String>,
    pub created_at: i64,
    pub parent_id: Option<String>,      // Parent album ID for hierarchy
    pub folder_path: Option<String>,    // Source folder path for folder-based albums
    pub is_manual: bool,                // true = manually created, false = from folder
    pub is_orphaned: bool,              // true = source folder was deleted
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub thumbnail_size: u32,
    pub slideshow_speed: String,
    pub grid_columns: Option<u32>,
    pub theme: String,
    pub auto_generate_thumbnails: bool,
    pub cache_max_size_mb: u32,
    #[serde(default = "default_gallery_layout")]
    pub gallery_layout: String, // "grid" or "masonry"
}

fn default_gallery_layout() -> String {
    "grid".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            thumbnail_size: 400,
            slideshow_speed: "normal".to_string(),
            grid_columns: None, // Auto
            theme: "dark".to_string(),
            auto_generate_thumbnails: true,
            cache_max_size_mb: 1000,
            gallery_layout: "grid".to_string(), // Default to grid
        }
    }
}

// Face Detection Models

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Face {
    pub id: String,
    pub photo_path: String,
    pub bbox: BoundingBox,
    pub confidence: f32,
    pub embedding: Vec<f32>,
    pub person_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub face_count: usize,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceDatabase {
    pub faces: Vec<Face>,
    pub people: Vec<Person>,
}

impl Default for FaceDatabase {
    fn default() -> Self {
        Self {
            faces: Vec::new(),
            people: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaceDetection {
    pub photo_path: String,
    pub faces: Vec<Face>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingStats {
    pub unrated: i32,
    pub one_star: i32,
    pub two_star: i32,
    pub three_star: i32,
    pub four_star: i32,
    pub five_star: i32,
    pub total: i32,
}

// Manual Photo Tagging Models

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub usage_count: i32,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoTag {
    pub photo_path: String,
    pub tag_id: String,
    pub created_at: i64,
}
