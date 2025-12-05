-- Picasero Database Schema
-- Optimized for 100,000+ photos with face and object detection
-- Version: 1.0

-- Enable foreign key constraints
PRAGMA foreign_keys = ON;

-- Schema version tracking for migrations
CREATE TABLE IF NOT EXISTS schema_version (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

-- Main photos table
CREATE TABLE IF NOT EXISTS photos (
    path TEXT PRIMARY KEY,
    date_created INTEGER NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    size INTEGER NOT NULL,
    year INTEGER,
    month INTEGER,
    is_raw BOOLEAN NOT NULL DEFAULT 0,
    raw_format TEXT,
    country TEXT,
    country_name TEXT,
    aspect_ratio REAL NOT NULL DEFAULT 1.0,
    rating INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- EXIF metadata (one-to-one with photos)
CREATE TABLE IF NOT EXISTS exif_data (
    photo_path TEXT PRIMARY KEY,
    camera_make TEXT,
    camera_model TEXT,
    iso TEXT,
    aperture TEXT,
    shutter_speed TEXT,
    focal_length TEXT,
    gps_latitude TEXT,
    gps_longitude TEXT,
    gps_latitude_ref TEXT,
    gps_longitude_ref TEXT,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Dominant colors (one-to-many with photos)
CREATE TABLE IF NOT EXISTS photo_colors (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    photo_path TEXT NOT NULL,
    r INTEGER NOT NULL CHECK(r >= 0 AND r <= 255),
    g INTEGER NOT NULL CHECK(g >= 0 AND g <= 255),
    b INTEGER NOT NULL CHECK(b >= 0 AND b <= 255),
    position INTEGER NOT NULL CHECK(position >= 0 AND position < 5),
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Albums (with hierarchical support)
CREATE TABLE IF NOT EXISTS albums (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    parent_id TEXT,
    folder_path TEXT,
    is_manual BOOLEAN NOT NULL DEFAULT 1,
    is_orphaned BOOLEAN NOT NULL DEFAULT 0,
    FOREIGN KEY (parent_id) REFERENCES albums(id) ON DELETE SET NULL
);

-- Album-Photo junction table (many-to-many)
CREATE TABLE IF NOT EXISTS album_photos (
    album_id TEXT NOT NULL,
    photo_path TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (album_id, photo_path),
    FOREIGN KEY (album_id) REFERENCES albums(id) ON DELETE CASCADE,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- People (for face tagging)
CREATE TABLE IF NOT EXISTS people (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    face_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Face detections
CREATE TABLE IF NOT EXISTS face_detections (
    id TEXT PRIMARY KEY,
    photo_path TEXT NOT NULL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL CHECK(bbox_width > 0),
    bbox_height REAL NOT NULL CHECK(bbox_height > 0),
    confidence REAL NOT NULL CHECK(confidence >= 0 AND confidence <= 1),
    embedding BLOB,
    person_id TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people(id) ON DELETE SET NULL
);

-- Object detections
CREATE TABLE IF NOT EXISTS object_detections (
    id TEXT PRIMARY KEY,
    photo_path TEXT NOT NULL,
    class_name TEXT NOT NULL,
    class_id INTEGER NOT NULL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL CHECK(bbox_width > 0),
    bbox_height REAL NOT NULL CHECK(bbox_height > 0),
    confidence REAL NOT NULL CHECK(confidence >= 0 AND confidence <= 1),
    is_manual BOOLEAN NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Activity tags
CREATE TABLE IF NOT EXISTS activity_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    photo_path TEXT NOT NULL,
    activity_name TEXT NOT NULL,
    confidence REAL CHECK(confidence IS NULL OR (confidence >= 0 AND confidence <= 1)),
    is_manual BOOLEAN NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    UNIQUE(photo_path, activity_name)
);

-- Manual photo tags
CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    category TEXT,
    usage_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL
);

-- Photo-tag associations (many-to-many)
CREATE TABLE IF NOT EXISTS photo_tags (
    photo_path TEXT NOT NULL,
    tag_id TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    PRIMARY KEY (photo_path, tag_id),
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
);

-- ============================================================================
-- INDEXES FOR OPTIMAL QUERY PERFORMANCE
-- ============================================================================

-- Photo indexes (most common queries)
CREATE INDEX IF NOT EXISTS idx_photos_date ON photos(year DESC, month DESC);
CREATE INDEX IF NOT EXISTS idx_photos_year ON photos(year DESC);
CREATE INDEX IF NOT EXISTS idx_photos_month ON photos(month);
CREATE INDEX IF NOT EXISTS idx_photos_country ON photos(country);
CREATE INDEX IF NOT EXISTS idx_photos_is_raw ON photos(is_raw);
CREATE INDEX IF NOT EXISTS idx_photos_created_at ON photos(created_at DESC);
-- Note: idx_photos_rating is created by migration 3

-- EXIF indexes (camera and location queries)
CREATE INDEX IF NOT EXISTS idx_exif_camera_make ON exif_data(camera_make);
CREATE INDEX IF NOT EXISTS idx_exif_camera_model ON exif_data(camera_model);
CREATE INDEX IF NOT EXISTS idx_exif_camera_both ON exif_data(camera_make, camera_model);
CREATE INDEX IF NOT EXISTS idx_exif_gps ON exif_data(gps_latitude, gps_longitude) WHERE gps_latitude IS NOT NULL;

-- Color indexes (color filtering)
CREATE INDEX IF NOT EXISTS idx_colors_photo ON photo_colors(photo_path);
CREATE INDEX IF NOT EXISTS idx_colors_rgb ON photo_colors(r, g, b);

-- Album indexes (album queries and photo-album lookups)
CREATE INDEX IF NOT EXISTS idx_albums_name ON albums(name);
CREATE INDEX IF NOT EXISTS idx_albums_parent ON albums(parent_id);
CREATE INDEX IF NOT EXISTS idx_albums_folder_path ON albums(folder_path);
CREATE INDEX IF NOT EXISTS idx_album_photos_album ON album_photos(album_id);
CREATE INDEX IF NOT EXISTS idx_album_photos_photo ON album_photos(photo_path);
CREATE INDEX IF NOT EXISTS idx_album_photos_added ON album_photos(added_at DESC);

-- People indexes (person queries)
CREATE INDEX IF NOT EXISTS idx_people_name ON people(name);
CREATE INDEX IF NOT EXISTS idx_people_face_count ON people(face_count DESC);

-- Face detection indexes (face queries and person lookups)
CREATE INDEX IF NOT EXISTS idx_faces_photo ON face_detections(photo_path);
CREATE INDEX IF NOT EXISTS idx_faces_person ON face_detections(person_id);
CREATE INDEX IF NOT EXISTS idx_faces_confidence ON face_detections(confidence DESC);
CREATE INDEX IF NOT EXISTS idx_faces_person_confidence ON face_detections(person_id, confidence DESC);

-- Object detection indexes (object filtering and class queries)
CREATE INDEX IF NOT EXISTS idx_objects_photo ON object_detections(photo_path);
CREATE INDEX IF NOT EXISTS idx_objects_class ON object_detections(class_name);
CREATE INDEX IF NOT EXISTS idx_objects_class_id ON object_detections(class_id);
CREATE INDEX IF NOT EXISTS idx_objects_manual ON object_detections(is_manual);
CREATE INDEX IF NOT EXISTS idx_objects_confidence ON object_detections(confidence DESC);
CREATE INDEX IF NOT EXISTS idx_objects_class_confidence ON object_detections(class_name, confidence DESC);

-- Activity tag indexes (activity filtering)
CREATE INDEX IF NOT EXISTS idx_activities_photo ON activity_tags(photo_path);
CREATE INDEX IF NOT EXISTS idx_activities_name ON activity_tags(activity_name);
CREATE INDEX IF NOT EXISTS idx_activities_manual ON activity_tags(is_manual);

-- Tag indexes (tag queries and photo-tag lookups)
CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name);
CREATE INDEX IF NOT EXISTS idx_tags_category ON tags(category);
CREATE INDEX IF NOT EXISTS idx_tags_usage ON tags(usage_count DESC);
CREATE INDEX IF NOT EXISTS idx_photo_tags_photo ON photo_tags(photo_path);
CREATE INDEX IF NOT EXISTS idx_photo_tags_tag ON photo_tags(tag_id);

-- Thumbnail cache (for fast thumbnail lookups and LRU eviction)
CREATE TABLE IF NOT EXISTS thumbnail_cache (
    cache_key TEXT PRIMARY KEY,
    source_path TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    last_accessed INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

-- Thumbnail cache indexes (LRU eviction and source path lookups)
CREATE INDEX IF NOT EXISTS idx_thumbnail_last_accessed ON thumbnail_cache(last_accessed ASC);
CREATE INDEX IF NOT EXISTS idx_thumbnail_source_path ON thumbnail_cache(source_path);

-- Insert initial schema version
INSERT OR IGNORE INTO schema_version (version, applied_at) VALUES (1, strftime('%s', 'now'));


-- Extension settings table
CREATE TABLE IF NOT EXISTS extension_settings (
    extension_id TEXT PRIMARY KEY,
    settings TEXT NOT NULL,
    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
);

-- Index for extension settings lookup
CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id);
