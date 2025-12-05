# Design Document

## Overview

This design migrates Picasero's data storage from JSON files to SQLite database to support large photo libraries (100,000+ photos) with face detection, object detection, and activity tagging. The migration maintains data integrity, provides automatic migration from existing JSON data, and optimizes query performance through proper indexing.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                  Application Layer                       │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Commands        │  │  Frontend                    ││
│  │  (Tauri)         │  │  (React)                     ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                  Repository Layer                        │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  SQLite Repo     │  │  JSON Repo (Settings)        ││
│  │  (Photos, Faces, │  │  (Preferences, Config)       ││
│  │   Objects, etc.) │  │                              ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                  Storage Layer                           │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  picasera.db     │  │  settings.json               ││
│  │  (SQLite)        │  │  filter_presets.json         ││
│  │                  │  │  rejection_history.json      ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Database Schema

### Core Tables

```sql
-- Schema version tracking
CREATE TABLE schema_version (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

-- Photos table (main index)
CREATE TABLE photos (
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
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- EXIF data (one-to-one with photos)
CREATE TABLE exif_data (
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
CREATE TABLE photo_colors (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    photo_path TEXT NOT NULL,
    r INTEGER NOT NULL,
    g INTEGER NOT NULL,
    b INTEGER NOT NULL,
    position INTEGER NOT NULL, -- 0-4 for top 5 colors
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Albums
CREATE TABLE albums (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Album-Photo junction table (many-to-many)
CREATE TABLE album_photos (
    album_id TEXT NOT NULL,
    photo_path TEXT NOT NULL,
    added_at INTEGER NOT NULL,
    PRIMARY KEY (album_id, photo_path),
    FOREIGN KEY (album_id) REFERENCES albums(id) ON DELETE CASCADE,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- People (for face tagging)
CREATE TABLE people (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    face_count INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

-- Face detections
CREATE TABLE face_detections (
    id TEXT PRIMARY KEY,
    photo_path TEXT NOT NULL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL,
    bbox_height REAL NOT NULL,
    confidence REAL NOT NULL,
    embedding BLOB, -- Face embedding for similarity
    person_id TEXT,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    FOREIGN KEY (person_id) REFERENCES people(id) ON DELETE SET NULL
);

-- Object detections
CREATE TABLE object_detections (
    id TEXT PRIMARY KEY,
    photo_path TEXT NOT NULL,
    class_name TEXT NOT NULL,
    class_id INTEGER NOT NULL,
    bbox_x REAL NOT NULL,
    bbox_y REAL NOT NULL,
    bbox_width REAL NOT NULL,
    bbox_height REAL NOT NULL,
    confidence REAL NOT NULL,
    is_manual BOOLEAN NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE
);

-- Activity tags
CREATE TABLE activity_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    photo_path TEXT NOT NULL,
    activity_name TEXT NOT NULL,
    confidence REAL,
    is_manual BOOLEAN NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
    UNIQUE(photo_path, activity_name)
);

-- Indexes for performance
CREATE INDEX idx_photos_date ON photos(year, month);
CREATE INDEX idx_photos_country ON photos(country);
CREATE INDEX idx_photos_is_raw ON photos(is_raw);
CREATE INDEX idx_exif_camera ON exif_data(camera_make, camera_model);
CREATE INDEX idx_colors_photo ON photo_colors(photo_path);
CREATE INDEX idx_album_photos_album ON album_photos(album_id);
CREATE INDEX idx_album_photos_photo ON album_photos(photo_path);
CREATE INDEX idx_faces_photo ON face_detections(photo_path);
CREATE INDEX idx_faces_person ON face_detections(person_id);
CREATE INDEX idx_objects_photo ON object_detections(photo_path);
CREATE INDEX idx_objects_class ON object_detections(class_name);
CREATE INDEX idx_objects_manual ON object_detections(is_manual);
CREATE INDEX idx_activities_photo ON activity_tags(photo_path);
CREATE INDEX idx_activities_name ON activity_tags(activity_name);
```

### JSON Files (Keep Small Data)

```
%APPDATA%/picasero/
├── picasera.db                    # SQLite database (all large data)
├── settings.json                  # User preferences (~1-5 KB)
├── filter_presets.json            # Saved filter combinations (~5-20 KB)
├── activity_rejections.json       # Rejected activity suggestions (~10-50 KB)
└── backups/
    ├── photo_index.json.backup    # Pre-migration backup
    ├── albums.json.backup         # Pre-migration backup
    └── migration_log.txt          # Migration details
```

## Data Models

### Rust Structs

```rust
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

// Photo model (matches database schema)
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
    pub raw_format: Option<String>,
    pub dominant_colors: Option<Vec<RgbColor>>,
    pub country: Option<String>,
    pub country_name: Option<String>,
    pub aspect_ratio: f64,
}

// Database repository
pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self, String> {
        let db_path = get_database_path()?;
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open database: {}", e))?;
        
        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON", [])
            .map_err(|e| format!("Failed to enable foreign keys: {}", e))?;
        
        Ok(Database { conn })
    }
    
    pub fn initialize_schema(&self) -> Result<(), String> {
        // Create tables if they don't exist
        self.conn.execute_batch(include_str!("schema.sql"))
            .map_err(|e| format!("Failed to create schema: {}", e))?;
        Ok(())
    }
    
    pub fn insert_photo(&self, photo: &Photo) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        // Insert photo
        tx.execute(
            "INSERT INTO photos (path, date_created, width, height, size, year, month, 
                                is_raw, raw_format, country, country_name, aspect_ratio, 
                                created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                photo.path,
                photo.date_created,
                photo.width,
                photo.height,
                photo.size,
                photo.year,
                photo.month,
                photo.is_raw,
                photo.raw_format,
                photo.country,
                photo.country_name,
                photo.aspect_ratio,
                chrono::Utc::now().timestamp(),
                chrono::Utc::now().timestamp(),
            ],
        ).map_err(|e| format!("Failed to insert photo: {}", e))?;
        
        // Insert EXIF data if present
        if let Some(exif) = &photo.exif {
            self.insert_exif(&tx, &photo.path, exif)?;
        }
        
        // Insert colors if present
        if let Some(colors) = &photo.dominant_colors {
            self.insert_colors(&tx, &photo.path, colors)?;
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        
        Ok(())
    }
    
    pub fn get_photos(&self, filters: &PhotoFilters) -> Result<Vec<Photo>, String> {
        // Build dynamic query based on filters
        let mut query = String::from("SELECT * FROM photos WHERE 1=1");
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        
        if let Some(year) = filters.year {
            query.push_str(" AND year = ?");
            params.push(Box::new(year));
        }
        
        if let Some(month) = filters.month {
            query.push_str(" AND month = ?");
            params.push(Box::new(month));
        }
        
        if let Some(country) = &filters.country {
            query.push_str(" AND country = ?");
            params.push(Box::new(country.clone()));
        }
        
        // Execute query and map results
        // ... implementation
        
        Ok(photos)
    }
}
```

## Migration Strategy

### Phase 1: Automatic Migration on First Run

```rust
pub fn migrate_from_json() -> Result<(), String> {
    // 1. Check if migration is needed
    let db = Database::new()?;
    let json_exists = Path::new(&get_json_index_path()?).exists();
    let db_empty = db.is_empty()?;
    
    if !json_exists || !db_empty {
        return Ok(()); // No migration needed
    }
    
    // 2. Create backup
    backup_json_files()?;
    
    // 3. Load JSON data
    let photos = load_json_index()?;
    let albums = load_json_albums()?;
    
    // 4. Migrate to SQLite with progress tracking
    let total = photos.len() + albums.len();
    let mut processed = 0;
    
    for photo in photos {
        db.insert_photo(&photo)?;
        processed += 1;
        emit_progress(processed, total)?;
    }
    
    for album in albums {
        db.insert_album(&album)?;
        processed += 1;
        emit_progress(processed, total)?;
    }
    
    // 5. Verify migration
    verify_migration(&db, &photos, &albums)?;
    
    // 6. Keep JSON as backup
    // Don't delete JSON files - let user do it manually
    
    Ok(())
}

fn verify_migration(db: &Database, photos: &[Photo], albums: &[Album]) -> Result<(), String> {
    let db_photo_count = db.count_photos()?;
    let db_album_count = db.count_albums()?;
    
    if db_photo_count != photos.len() {
        return Err(format!(
            "Migration verification failed: expected {} photos, found {}",
            photos.len(),
            db_photo_count
        ));
    }
    
    if db_album_count != albums.len() {
        return Err(format!(
            "Migration verification failed: expected {} albums, found {}",
            albums.len(),
            db_album_count
        ));
    }
    
    Ok(())
}
```

### Phase 2: Schema Versioning

```rust
pub struct Migration {
    pub version: i32,
    pub description: String,
    pub up_sql: String,
    pub down_sql: String,
}

pub fn apply_migrations(db: &Database) -> Result<(), String> {
    let current_version = db.get_schema_version()?;
    let migrations = get_migrations();
    
    for migration in migrations {
        if migration.version > current_version {
            println!("Applying migration {}: {}", migration.version, migration.description);
            
            let tx = db.conn.transaction()
                .map_err(|e| format!("Failed to start migration transaction: {}", e))?;
            
            // Apply migration
            tx.execute_batch(&migration.up_sql)
                .map_err(|e| {
                    // Rollback on error
                    let _ = tx.rollback();
                    format!("Migration {} failed: {}", migration.version, e)
                })?;
            
            // Update version
            tx.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (?1, ?2)",
                params![migration.version, chrono::Utc::now().timestamp()],
            ).map_err(|e| format!("Failed to update schema version: {}", e))?;
            
            tx.commit()
                .map_err(|e| format!("Failed to commit migration: {}", e))?;
        }
    }
    
    Ok(())
}

fn get_migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            description: "Initial schema".to_string(),
            up_sql: include_str!("migrations/001_initial.sql").to_string(),
            down_sql: "DROP TABLE IF EXISTS photos; DROP TABLE IF EXISTS albums;".to_string(),
        },
        // Future migrations...
    ]
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Schema initialization creates correct structure
*For any* new database, initializing the schema should create all required tables with correct columns and constraints.
**Validates: Requirements 1.2**

### Property 2: Migration triggers when needed
*For any* system state with JSON data and empty SQLite, the migration process should automatically trigger.
**Validates: Requirements 1.3**

### Property 3: Migration includes verification
*For any* completed migration, the verification step should confirm record counts match between source and destination.
**Validates: Requirements 1.4, 7.3**

### Property 4: Migration failure preserves JSON
*For any* migration failure, the original JSON files should remain unchanged and intact.
**Validates: Requirements 1.5, 7.4**

### Property 5: Face foreign key integrity
*For any* face detection, it should have a valid foreign key reference to an existing photo.
**Validates: Requirements 3.1**

### Property 6: Photo deletion cascades to faces
*For any* photo with face detections, deleting the photo should automatically delete all associated face detections.
**Validates: Requirements 3.4**

### Property 7: Face data completeness
*For any* photo's face detections, loading them should include all metadata fields (bbox, confidence, person_id, etc.).
**Validates: Requirements 3.5**

### Property 8: Object foreign key integrity
*For any* object detection, it should have a valid foreign key reference to an existing photo.
**Validates: Requirements 4.1**

### Property 9: Photo deletion cascades to objects
*For any* photo with object detections, deleting the photo should automatically delete all associated object detections.
**Validates: Requirements 4.4**

### Property 10: Album storage in SQLite
*For any* created album, it should be stored in the SQLite database, not in JSON files.
**Validates: Requirements 5.1**

### Property 11: Album deletion preserves photos
*For any* album deletion, the photos that were in the album should remain in the photos table.
**Validates: Requirements 5.4**

### Property 12: Photo deletion removes from albums
*For any* photo that exists in albums, deleting the photo should remove all album-photo associations.
**Validates: Requirements 5.5**

### Property 13: ALTER TABLE preserves data
*For any* schema alteration using ALTER TABLE, existing data in the table should be preserved.
**Validates: Requirements 6.2**

### Property 14: Pending migrations apply on open
*For any* database with pending migrations, opening the database should apply all pending migrations.
**Validates: Requirements 6.4**

### Property 15: Migration rollback on failure
*For any* failed migration, the database schema should revert to the state before the migration attempt.
**Validates: Requirements 6.5**

### Property 16: Migration creates backup
*For any* migration start, backup copies of JSON files should be created before data modification.
**Validates: Requirements 7.1**

### Property 17: Migration emits progress
*For any* ongoing migration, progress events should be emitted to update the UI.
**Validates: Requirements 7.2**

### Property 18: Migration failure restores backup
*For any* migration failure, the system should restore data from the backup files.
**Validates: Requirements 7.4**

### Property 19: Migration retains JSON backup
*For any* completed migration, the original JSON files should still exist as backup.
**Validates: Requirements 7.5**

### Property 20: Settings persist to JSON
*For any* settings change, the data should be saved to JSON files, not to SQLite.
**Validates: Requirements 8.5**

### Property 21: Transaction rollback completeness
*For any* failed transaction, no partial changes should persist in the database.
**Validates: Requirements 9.2**

### Property 22: Photo insertion atomicity
*For any* photo with EXIF and colors, either all data (photo + EXIF + colors) is inserted or none is.
**Validates: Requirements 9.3**

### Property 23: Photo deletion atomicity
*For any* photo deletion, either all related data (photo + EXIF + colors + faces + objects) is removed or none is.
**Validates: Requirements 9.4**

## Performance Optimizations

### Query Optimization

1. **Use prepared statements** for repeated queries
2. **Batch inserts** in transactions (1000 at a time)
3. **Index all foreign keys** for join performance
4. **Composite indexes** for common filter combinations
5. **ANALYZE** command after bulk inserts

### Connection Pooling

```rust
use r2d2_sqlite::SqliteConnectionManager;
use r2d2::Pool;

pub struct DatabasePool {
    pool: Pool<SqliteConnectionManager>,
}

impl DatabasePool {
    pub fn new() -> Result<Self, String> {
        let manager = SqliteConnectionManager::file(get_database_path()?);
        let pool = Pool::builder()
            .max_size(5)
            .build(manager)
            .map_err(|e| format!("Failed to create connection pool: {}", e))?;
        
        Ok(DatabasePool { pool })
    }
    
    pub fn get_connection(&self) -> Result<PooledConnection<SqliteConnectionManager>, String> {
        self.pool.get()
            .map_err(|e| format!("Failed to get connection from pool: {}", e))
    }
}
```

### Batch Operations

```rust
pub fn batch_insert_photos(&self, photos: &[Photo]) -> Result<(), String> {
    const BATCH_SIZE: usize = 1000;
    
    for chunk in photos.chunks(BATCH_SIZE) {
        let tx = self.conn.transaction()?;
        
        for photo in chunk {
            // Insert photo
            tx.execute(/* ... */)?;
        }
        
        tx.commit()?;
    }
    
    // Optimize after bulk insert
    self.conn.execute("ANALYZE", [])?;
    
    Ok(())
}
```

## Error Handling

### Migration Errors

```rust
pub enum MigrationError {
    BackupFailed(String),
    JsonLoadFailed(String),
    DatabaseInsertFailed(String),
    VerificationFailed(String),
    RollbackFailed(String),
}

impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MigrationError::BackupFailed(e) => write!(f, "Failed to create backup: {}", e),
            MigrationError::JsonLoadFailed(e) => write!(f, "Failed to load JSON data: {}", e),
            MigrationError::DatabaseInsertFailed(e) => write!(f, "Failed to insert data: {}", e),
            MigrationError::VerificationFailed(e) => write!(f, "Migration verification failed: {}", e),
            MigrationError::RollbackFailed(e) => write!(f, "Failed to rollback migration: {}", e),
        }
    }
}
```

## Testing Strategy

### Unit Tests
- Test schema creation
- Test CRUD operations for each table
- Test foreign key constraints
- Test cascade deletions
- Test transaction rollback

### Property-Based Tests
- Test migration data integrity across random datasets
- Test foreign key integrity with random insertions/deletions
- Test cascade behavior with random photo deletions
- Test transaction atomicity with random failures
- Test schema versioning with random migration sequences

### Integration Tests
- Test full migration from JSON to SQLite
- Test concurrent database access
- Test backup and restore
- Test schema migrations
- Test performance with 100,000 photos

### Performance Tests
- Benchmark photo index loading (target: <100ms for 100k photos)
- Benchmark filtering operations (target: <50ms)
- Benchmark insertion speed (target: >1000 photos/second)
- Benchmark query performance with various indexes

## Implementation Details

### Dependencies

```toml
[dependencies]
rusqlite = { version = "0.31", features = ["bundled"] }
r2d2 = "0.8"
r2d2_sqlite = "0.24"
chrono = "0.4"
```

### Database Location

```rust
pub fn get_database_path() -> Result<PathBuf, String> {
    let app_data_dir = dirs::data_local_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let picasero_dir = app_data_dir.join("picasero");
    
    if !picasero_dir.exists() {
        fs::create_dir_all(&picasero_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    }
    
    Ok(picasero_dir.join("picasera.db"))
}
```

## Future Enhancements

1. **Full-text search** using SQLite FTS5 extension
2. **Database encryption** using SQLCipher
3. **Cloud sync** with conflict resolution
4. **Database compaction** (VACUUM) on schedule
5. **Query result caching** for frequently accessed data
6. **Read replicas** for improved concurrent read performance
7. **Export to other formats** (CSV, JSON, SQL dump)
