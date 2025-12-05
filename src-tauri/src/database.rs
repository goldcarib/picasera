use rusqlite::Connection;
use std::path::PathBuf;
use std::fs;

/// Database wrapper for Picasera
pub struct Database {
    pub conn: Connection,
}

impl Database {
    /// Creates a new database connection
    /// Opens existing database or creates new one if it doesn't exist
    pub fn new() -> Result<Self, String> {
        let db_path = Self::get_database_path()?;
        
        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create database directory: {}", e))?;
            }
        }
        
        // Open or create database
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open database at {:?}: {}", db_path, e))?;
        
        // Enable foreign key constraints (critical for data integrity)
        conn.execute("PRAGMA foreign_keys = ON", [])
            .map_err(|e| format!("Failed to enable foreign keys: {}", e))?;
        
        // Enable Write-Ahead Logging for better concurrency
        // Note: PRAGMA journal_mode returns a result, so we use query instead of execute
        let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))
            .map_err(|e| format!("Failed to enable WAL mode: {}", e))?;
        
        // Optimize for performance
        conn.execute("PRAGMA synchronous = NORMAL", [])
            .map_err(|e| format!("Failed to set synchronous mode: {}", e))?;
        
        conn.execute("PRAGMA cache_size = -64000", []) // 64MB cache
            .map_err(|e| format!("Failed to set cache size: {}", e))?;
        
        conn.execute("PRAGMA temp_store = MEMORY", [])
            .map_err(|e| format!("Failed to set temp store: {}", e))?;
        
        let db = Database { conn };
        
        // Check if this is a new database (no photos table)
        let is_new_db = db.conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='photos'",
                [],
                |row| row.get::<_, i32>(0)
            )
            .unwrap_or(0) == 0;
        
        if is_new_db {
            // New database - initialize full schema
            eprintln!("New database detected, initializing schema...");
            db.initialize_schema()
                .map_err(|e| {
                    eprintln!("ERROR: Failed to initialize schema: {}", e);
                    e
                })?;
            
            eprintln!("Database ready at: {:?}", Self::get_database_path()?);
        }
        
        // Always run migrations for both new and existing databases
        // This ensures new migrations are applied to existing databases
        db.migrate_to_latest()
            .map_err(|e| {
                eprintln!("ERROR: Failed to run migrations: {}", e);
                e
            })?;
        
        Ok(db)
    }
    
    /// Gets the path to the database file
    pub fn get_database_path() -> Result<PathBuf, String> {
        let app_data_dir = dirs::data_local_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        
        let picasera_dir = app_data_dir.join("picasera");
        Ok(picasera_dir.join("picasera.db"))
    }
    
    /// Initializes the database schema
    /// Creates all tables and indexes if they don't exist
    /// Note: This may fail on existing databases with old schemas - migrations handle updates
    pub fn initialize_schema(&self) -> Result<(), String> {
        let schema_sql = include_str!("schema.sql");
        
        // Try to execute the schema, but don't fail if tables already exist with different structure
        // The migration system will handle updating existing tables
        match self.conn.execute_batch(schema_sql) {
            Ok(_) => {
                eprintln!("Schema initialized successfully");
                Ok(())
            }
            Err(e) => {
                // If error is about existing columns/tables, that's okay - migrations will handle it
                let error_msg = e.to_string();
                if error_msg.contains("duplicate column") || error_msg.contains("already exists") {
                    eprintln!("Schema already exists (expected for existing databases)");
                    Ok(())
                } else {
                    Err(format!("Failed to initialize schema: {}", e))
                }
            }
        }
    }
    
    /// Checks if the database is empty (no photos)
    pub fn is_empty(&self) -> Result<bool, String> {
        let count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM photos", [], |row| row.get(0))
            .map_err(|e| format!("Failed to check if database is empty: {}", e))?;
        
        Ok(count == 0)
    }
    
    /// Gets the current schema version
    pub fn get_schema_version(&self) -> Result<i32, String> {
        // First check if schema_version table exists
        let table_exists: i32 = self.conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='schema_version'",
                [],
                |row| row.get(0)
            )
            .unwrap_or(0);
        
        if table_exists == 0 {
            return Ok(0);
        }
        
        let version: i32 = self.conn
            .query_row(
                "SELECT MAX(version) FROM schema_version",
                [],
                |row| row.get(0)
            )
            .unwrap_or(0);
        
        Ok(version)
    }
    
    /// Runs database migrations to bring schema up to date
    /// Only runs migrations that haven't been applied yet
    pub fn migrate_to_latest(&self) -> Result<(), String> {
        let current_version = self.get_schema_version()?;
        
        // If already at latest version, return early without logging
        if current_version >= 5 {
            return Ok(());
        }
        
        // Migration 1: Add hierarchical album columns (if not exists)
        if current_version < 2 {
            eprintln!("Running migration 1: Adding hierarchical album columns");
            
            // Check if parent_id column exists
            let has_parent_id: i32 = self.conn
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('albums') WHERE name='parent_id'",
                    [],
                    |row| row.get(0)
                )
                .unwrap_or(0);
            
            if has_parent_id == 0 {
                // Add new columns to albums table
                self.conn.execute("ALTER TABLE albums ADD COLUMN parent_id TEXT", [])
                    .map_err(|e| format!("Failed to add parent_id column: {}", e))?;
                self.conn.execute("ALTER TABLE albums ADD COLUMN folder_path TEXT", [])
                    .map_err(|e| format!("Failed to add folder_path column: {}", e))?;
                self.conn.execute("ALTER TABLE albums ADD COLUMN is_manual BOOLEAN NOT NULL DEFAULT 1", [])
                    .map_err(|e| format!("Failed to add is_manual column: {}", e))?;
                self.conn.execute("ALTER TABLE albums ADD COLUMN is_orphaned BOOLEAN NOT NULL DEFAULT 0", [])
                    .map_err(|e| format!("Failed to add is_orphaned column: {}", e))?;
                
                // Add indexes
                self.conn.execute("CREATE INDEX IF NOT EXISTS idx_albums_parent ON albums(parent_id)", [])
                    .map_err(|e| format!("Failed to create parent index: {}", e))?;
                self.conn.execute("CREATE INDEX IF NOT EXISTS idx_albums_folder_path ON albums(folder_path)", [])
                    .map_err(|e| format!("Failed to create folder_path index: {}", e))?;
                
                eprintln!("Migration 1 complete: Hierarchical album columns added");
            } else {
                eprintln!("Migration 1 skipped: Columns already exist");
            }
            
            // Update schema version
            self.conn.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (2, strftime('%s', 'now'))",
                [],
            ).map_err(|e| format!("Failed to update schema version: {}", e))?;
        }
        
        // Migration 2: Add extension_settings table (if not exists)
        if current_version < 3 {
            eprintln!("Running migration 2: Adding extension_settings table");
            
            self.conn.execute(
                "CREATE TABLE IF NOT EXISTS extension_settings (
                    extension_id TEXT PRIMARY KEY,
                    settings TEXT NOT NULL,
                    updated_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now'))
                )",
                [],
            ).map_err(|e| format!("Failed to create extension_settings table: {}", e))?;
            
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_extension_settings_id ON extension_settings(extension_id)",
                [],
            ).map_err(|e| format!("Failed to create extension_settings index: {}", e))?;
            
            // Update schema version
            self.conn.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (3, strftime('%s', 'now'))",
                [],
            ).map_err(|e| format!("Failed to update schema version: {}", e))?;
            
            eprintln!("Migration 2 complete: extension_settings table added");
        }
        
        // Migration 3: Add rating column to photos table
        if current_version < 4 {
            eprintln!("Running migration 3: Adding rating column to photos table");
            
            // Add rating column (will fail silently if already exists)
            self.conn.execute(
                "ALTER TABLE photos ADD COLUMN rating INTEGER DEFAULT 0",
                [],
            ).ok(); // Ignore error if column already exists
            
            // Create index for fast rating filtering
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_photos_rating ON photos(rating)",
                [],
            ).map_err(|e| format!("Failed to create rating index: {}", e))?;
            
            // Update schema version
            self.conn.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (4, strftime('%s', 'now'))",
                [],
            ).map_err(|e| format!("Failed to update schema version: {}", e))?;
            
            eprintln!("Migration 3 complete: rating column added");
        }
        
        // Migration 4: Add tags and photo_tags tables
        if current_version < 5 {
            eprintln!("Running migration 4: Adding tags and photo_tags tables");
            
            // Create tags table
            self.conn.execute(
                "CREATE TABLE IF NOT EXISTS tags (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    category TEXT,
                    usage_count INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                )",
                [],
            ).map_err(|e| format!("Failed to create tags table: {}", e))?;
            
            // Create photo_tags junction table
            self.conn.execute(
                "CREATE TABLE IF NOT EXISTS photo_tags (
                    photo_path TEXT NOT NULL,
                    tag_id TEXT NOT NULL,
                    created_at INTEGER NOT NULL,
                    PRIMARY KEY (photo_path, tag_id),
                    FOREIGN KEY (photo_path) REFERENCES photos(path) ON DELETE CASCADE,
                    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
                )",
                [],
            ).map_err(|e| format!("Failed to create photo_tags table: {}", e))?;
            
            // Create indexes for tags
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_tags_name ON tags(name)",
                [],
            ).map_err(|e| format!("Failed to create tags name index: {}", e))?;
            
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_tags_category ON tags(category)",
                [],
            ).map_err(|e| format!("Failed to create tags category index: {}", e))?;
            
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_tags_usage ON tags(usage_count DESC)",
                [],
            ).map_err(|e| format!("Failed to create tags usage index: {}", e))?;
            
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_photo_tags_photo ON photo_tags(photo_path)",
                [],
            ).map_err(|e| format!("Failed to create photo_tags photo index: {}", e))?;
            
            self.conn.execute(
                "CREATE INDEX IF NOT EXISTS idx_photo_tags_tag ON photo_tags(tag_id)",
                [],
            ).map_err(|e| format!("Failed to create photo_tags tag index: {}", e))?;
            
            // Update schema version
            self.conn.execute(
                "INSERT INTO schema_version (version, applied_at) VALUES (5, strftime('%s', 'now'))",
                [],
            ).map_err(|e| format!("Failed to update schema version: {}", e))?;
            
            eprintln!("Migration 4 complete: tags and photo_tags tables added");
        }
        
        // Only log if we actually ran migrations
        if current_version < 5 {
            eprintln!("All migrations complete. Current schema version: {}", self.get_schema_version()?);
        }
        
        Ok(())
    }
    
    /// Counts the number of photos in the database
    pub fn count_photos(&self) -> Result<usize, String> {
        let count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM photos", [], |row| row.get(0))
            .map_err(|e| format!("Failed to count photos: {}", e))?;
        
        Ok(count as usize)
    }
    
    /// Counts the number of albums in the database
    pub fn count_albums(&self) -> Result<usize, String> {
        let count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM albums", [], |row| row.get(0))
            .map_err(|e| format!("Failed to count albums: {}", e))?;
        
        Ok(count as usize)
    }
    
    /// Executes a SQL statement and returns the number of affected rows
    /// Used for migrations and bulk updates
    pub fn execute(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> Result<usize, String> {
        self.conn.execute(sql, params)
            .map_err(|e| format!("Failed to execute SQL: {}", e))
    }
    
    /// Queries a single row and returns a result
    /// Used for migrations and checks
    pub fn query_row<T, F>(&self, sql: &str, params: &[&dyn rusqlite::ToSql], f: F) -> Result<T, String>
    where
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        self.conn.query_row(sql, params, f)
            .map_err(|e| format!("Failed to query row: {}", e))
    }
    
    /// Optimizes the database (runs ANALYZE)
    /// Should be called after bulk inserts
    pub fn optimize(&self) -> Result<(), String> {
        self.conn.execute("ANALYZE", [])
            .map_err(|e| format!("Failed to optimize database: {}", e))?;
        
        Ok(())
    }
    
    /// Vacuums the database to reclaim space
    /// Should be called periodically or after large deletions
    pub fn vacuum(&self) -> Result<(), String> {
        self.conn.execute("VACUUM", [])
            .map_err(|e| format!("Failed to vacuum database: {}", e))?;
        
        Ok(())
    }
    
    /// Clears all data from the database (photos, albums, faces, objects, etc.)
    /// This is a destructive operation that cannot be undone
    pub fn clear_all_data(&self) -> Result<(), String> {
        // Delete all data from all tables in reverse dependency order
        self.conn.execute("DELETE FROM album_photos", [])
            .map_err(|e| format!("Failed to clear album_photos: {}", e))?;
        
        self.conn.execute("DELETE FROM albums", [])
            .map_err(|e| format!("Failed to clear albums: {}", e))?;
        
        self.conn.execute("DELETE FROM face_detections", [])
            .map_err(|e| format!("Failed to clear face_detections: {}", e))?;
        
        self.conn.execute("DELETE FROM people", [])
            .map_err(|e| format!("Failed to clear people: {}", e))?;
        
        self.conn.execute("DELETE FROM object_detections", [])
            .map_err(|e| format!("Failed to clear object_detections: {}", e))?;
        
        self.conn.execute("DELETE FROM photos", [])
            .map_err(|e| format!("Failed to clear photos: {}", e))?;
        
        // Vacuum to reclaim space
        self.vacuum()?;
        
        Ok(())
    }
    
    /// Gets database statistics
    pub fn get_stats(&self) -> Result<DatabaseStats, String> {
        let photo_count = self.count_photos()?;
        let album_count = self.count_albums()?;
        
        let face_count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM face_detections", [], |row| row.get(0))
            .unwrap_or(0);
        
        let object_count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM object_detections", [], |row| row.get(0))
            .unwrap_or(0);
        
        let people_count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM people", [], |row| row.get(0))
            .unwrap_or(0);
        
        // Get database file size
        let db_path = Self::get_database_path()?;
        let file_size = fs::metadata(&db_path)
            .map(|m| m.len())
            .unwrap_or(0);
        
        Ok(DatabaseStats {
            photo_count,
            album_count,
            face_count: face_count as usize,
            object_count: object_count as usize,
            people_count: people_count as usize,
            file_size_bytes: file_size,
        })
    }
    
    /// Gets a reference to the underlying connection
    /// Use with caution - prefer using the Database methods
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
    
    /// Gets a mutable reference to the underlying connection
    /// Use with caution - prefer using the Database methods
    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
    
    // ============================================================================
    // PHOTO CRUD OPERATIONS
    // ============================================================================
    
    /// Inserts a photo into the database with all related data (EXIF, colors)
    /// Uses a transaction to ensure atomicity
    /// IMPORTANT: Only inserts NEW photos. Use update_photo() to modify existing photos.
    pub fn insert_photo(&mut self, photo: &crate::models::Photo) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        let now = chrono::Utc::now().timestamp();
        
        // Use INSERT OR IGNORE to skip existing photos entirely
        // This preserves ratings and tags that were set by the user
        tx.execute(
            "INSERT OR IGNORE INTO photos (path, date_created, width, height, size, year, month, 
                                is_raw, raw_format, country, country_name, aspect_ratio, rating,
                                created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            rusqlite::params![
                photo.path,
                photo.date_created,
                photo.width,
                photo.height,
                photo.size as i64,
                photo.year,
                photo.month,
                photo.is_raw,
                photo.raw_format,
                photo.country,
                photo.country_name,
                photo.aspect_ratio,
                photo.rating,
                now,
                now,
            ],
        ).map_err(|e| format!("Failed to insert photo: {}", e))?;
        
        // Insert EXIF data if present (or replace if exists)
        if let Some(exif) = &photo.exif {
            tx.execute(
                "INSERT OR REPLACE INTO exif_data (photo_path, camera_make, camera_model, iso, aperture, 
                                       shutter_speed, focal_length, gps_latitude, gps_longitude, 
                                       gps_latitude_ref, gps_longitude_ref)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    photo.path,
                    exif.camera_make,
                    exif.camera_model,
                    exif.iso,
                    exif.aperture,
                    exif.shutter_speed,
                    exif.focal_length,
                    exif.gps_latitude,
                    exif.gps_longitude,
                    exif.gps_latitude_ref,
                    exif.gps_longitude_ref,
                ],
            ).map_err(|e| format!("Failed to insert EXIF data: {}", e))?;
        }
        
        // Only update colors if the photo has color data
        // This preserves existing colors during re-scan when colors aren't extracted
        if let Some(colors) = &photo.dominant_colors {
            // Delete existing colors first
            tx.execute(
                "DELETE FROM photo_colors WHERE photo_path = ?1",
                rusqlite::params![photo.path],
            ).map_err(|e| format!("Failed to delete existing colors: {}", e))?;
            
            // Insert new colors
            for (position, color) in colors.iter().enumerate() {
                tx.execute(
                    "INSERT INTO photo_colors (photo_path, r, g, b, position)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        photo.path,
                        color.r,
                        color.g,
                        color.b,
                        position as i32,
                    ],
                ).map_err(|e| format!("Failed to insert color: {}", e))?;
            }
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Gets a single photo by path
    pub fn get_photo(&self, path: &str) -> Result<Option<crate::models::Photo>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT path, date_created, width, height, size, year, month, is_raw, 
                    raw_format, country, country_name, aspect_ratio, rating
             FROM photos WHERE path = ?1"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let photo = stmt.query_row([path], |row| {
            Ok(crate::models::Photo {
                path: row.get(0)?,
                date_created: row.get(1)?,
                width: row.get(2)?,
                height: row.get(3)?,
                size: row.get::<_, i64>(4)? as u64,
                year: row.get(5)?,
                month: row.get(6)?,
                is_raw: row.get(7)?,
                raw_format: row.get(8)?,
                country: row.get(9)?,
                country_name: row.get(10)?,
                aspect_ratio: row.get(11)?,
                rating: row.get(12).unwrap_or(0), // Default to 0 if column doesn't exist yet
                exif: None, // Will be loaded separately
                dominant_colors: None, // Will be loaded separately
                tags: None, // Will be loaded separately
            })
        });
        
        match photo {
            Ok(mut photo) => {
                // Load EXIF data
                photo.exif = self.get_exif(&photo.path)?;
                // Load colors
                photo.dominant_colors = self.get_colors(&photo.path)?;
                // Load tags
                photo.tags = Some(self.get_photo_tags(&photo.path)?);
                Ok(Some(photo))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(format!("Failed to get photo: {}", e)),
        }
    }
    
    /// Gets all photos with optional filters
    /// Uses bulk queries for colors and tags to avoid N+1 query problem
    pub fn get_photos(&self, filters: &PhotoFilters) -> Result<Vec<crate::models::Photo>, String> {
        use std::collections::HashMap;
        
        let mut query = String::from(
            "SELECT path, date_created, width, height, size, year, month, is_raw, 
                    raw_format, country, country_name, aspect_ratio, rating
             FROM photos WHERE 1=1"
        );
        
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
        
        if filters.is_raw.is_some() {
            query.push_str(" AND is_raw = ?");
            params.push(Box::new(filters.is_raw.unwrap()));
        }
        
        // Add ordering
        query.push_str(" ORDER BY date_created DESC");
        
        // Add limit if specified
        if let Some(limit) = filters.limit {
            query.push_str(" LIMIT ?");
            params.push(Box::new(limit as i64));
        }
        
        let mut stmt = self.conn.prepare(&query)
            .map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
        
        let mut photos = stmt.query_map(param_refs.as_slice(), |row| {
            Ok(crate::models::Photo {
                path: row.get(0)?,
                date_created: row.get(1)?,
                width: row.get(2)?,
                height: row.get(3)?,
                size: row.get::<_, i64>(4)? as u64,
                year: row.get(5)?,
                month: row.get(6)?,
                is_raw: row.get(7)?,
                raw_format: row.get(8)?,
                country: row.get(9)?,
                country_name: row.get(10)?,
                aspect_ratio: row.get(11)?,
                rating: row.get(12).unwrap_or(0),
                exif: None,
                dominant_colors: None,
                tags: None,
            })
        })
        .map_err(|e| format!("Failed to query photos: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect photos: {}", e))?;
        
        // OPTIMIZATION: Load ALL colors in a single query instead of N queries
        let mut colors_map: HashMap<String, Vec<crate::models::RgbColor>> = HashMap::new();
        {
            let mut color_stmt = self.conn.prepare(
                "SELECT photo_path, r, g, b FROM photo_colors ORDER BY photo_path, position"
            ).map_err(|e| format!("Failed to prepare colors statement: {}", e))?;
            
            let color_rows = color_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    crate::models::RgbColor {
                        r: row.get(1)?,
                        g: row.get(2)?,
                        b: row.get(3)?,
                    }
                ))
            }).map_err(|e| format!("Failed to query colors: {}", e))?;
            
            for row in color_rows {
                let (path, color) = row.map_err(|e| format!("Failed to read color row: {}", e))?;
                colors_map.entry(path).or_insert_with(Vec::new).push(color);
            }
        }
        
        // OPTIMIZATION: Load ALL tags in a single query instead of N queries
        let mut tags_map: HashMap<String, Vec<crate::models::Tag>> = HashMap::new();
        {
            let mut tag_stmt = self.conn.prepare(
                "SELECT pt.photo_path, t.id, t.name, t.category, t.usage_count, t.created_at
                 FROM photo_tags pt
                 JOIN tags t ON pt.tag_id = t.id
                 ORDER BY pt.photo_path"
            ).map_err(|e| format!("Failed to prepare tags statement: {}", e))?;
            
            let tag_rows = tag_stmt.query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    crate::models::Tag {
                        id: row.get(1)?,
                        name: row.get(2)?,
                        category: row.get(3)?,
                        usage_count: row.get(4)?,
                        created_at: row.get(5)?,
                    }
                ))
            }).map_err(|e| format!("Failed to query tags: {}", e))?;
            
            for row in tag_rows {
                let (path, tag) = row.map_err(|e| format!("Failed to read tag row: {}", e))?;
                tags_map.entry(path).or_insert_with(Vec::new).push(tag);
            }
        }
        
        // Apply colors and tags to photos using the pre-loaded maps
        for photo in &mut photos {
            photo.dominant_colors = colors_map.remove(&photo.path);
            photo.tags = Some(tags_map.remove(&photo.path).unwrap_or_default());
        }
        
        Ok(photos)
    }
    
    /// Updates a photo's metadata
    pub fn update_photo(&self, photo: &crate::models::Photo) -> Result<(), String> {
        let now = chrono::Utc::now().timestamp();
        
        self.conn.execute(
            "UPDATE photos 
             SET date_created = ?2, width = ?3, height = ?4, size = ?5, year = ?6, month = ?7,
                 is_raw = ?8, raw_format = ?9, country = ?10, country_name = ?11, 
                 aspect_ratio = ?12, updated_at = ?13
             WHERE path = ?1",
            rusqlite::params![
                photo.path,
                photo.date_created,
                photo.width,
                photo.height,
                photo.size as i64,
                photo.year,
                photo.month,
                photo.is_raw,
                photo.raw_format,
                photo.country,
                photo.country_name,
                photo.aspect_ratio,
                now,
            ],
        ).map_err(|e| format!("Failed to update photo: {}", e))?;
        
        Ok(())
    }
    
    /// Deletes a photo and all related data (cascade delete)
    pub fn delete_photo(&mut self, path: &str) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        // Delete photo (cascade will handle related data)
        let rows_affected = tx.execute("DELETE FROM photos WHERE path = ?1", [path])
            .map_err(|e| format!("Failed to delete photo: {}", e))?;
        
        if rows_affected == 0 {
            return Err(format!("Photo not found: {}", path));
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Gets EXIF data for a photo
    fn get_exif(&self, photo_path: &str) -> Result<Option<crate::models::ExifData>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT camera_make, camera_model, iso, aperture, shutter_speed, focal_length,
                    gps_latitude, gps_longitude, gps_latitude_ref, gps_longitude_ref
             FROM exif_data WHERE photo_path = ?1"
        ).map_err(|e| format!("Failed to prepare EXIF statement: {}", e))?;
        
        let exif = stmt.query_row([photo_path], |row| {
            Ok(crate::models::ExifData {
                camera_make: row.get(0)?,
                camera_model: row.get(1)?,
                iso: row.get(2)?,
                aperture: row.get(3)?,
                shutter_speed: row.get(4)?,
                focal_length: row.get(5)?,
                gps_latitude: row.get(6)?,
                gps_longitude: row.get(7)?,
                gps_latitude_ref: row.get(8)?,
                gps_longitude_ref: row.get(9)?,
            })
        });
        
        match exif {
            Ok(exif) => Ok(Some(exif)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(format!("Failed to get EXIF data: {}", e)),
        }
    }
    
    /// Gets dominant colors for a photo
    fn get_colors(&self, photo_path: &str) -> Result<Option<Vec<crate::models::RgbColor>>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT r, g, b FROM photo_colors WHERE photo_path = ?1 ORDER BY position"
        ).map_err(|e| format!("Failed to prepare colors statement: {}", e))?;
        
        let colors = stmt.query_map([photo_path], |row| {
            Ok(crate::models::RgbColor {
                r: row.get(0)?,
                g: row.get(1)?,
                b: row.get(2)?,
            })
        })
        .map_err(|e| format!("Failed to query colors: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect colors: {}", e))?;
        
        if colors.is_empty() {
            Ok(None)
        } else {
            Ok(Some(colors))
        }
    }
    
    /// Batch inserts photos for better performance
    /// IMPORTANT: Only inserts NEW photos. Does NOT update existing photos to preserve ratings/tags.
    pub fn batch_insert_photos(&mut self, photos: &[crate::models::Photo]) -> Result<(), String> {
        const BATCH_SIZE: usize = 1000;
        
        for chunk in photos.chunks(BATCH_SIZE) {
            let tx = self.conn.transaction()
                .map_err(|e| format!("Failed to start transaction: {}", e))?;
            
            for photo in chunk {
                let now = chrono::Utc::now().timestamp();
                
                // Use INSERT OR IGNORE to skip existing photos entirely
                // This preserves ratings and tags that were set by the user
                tx.execute(
                    "INSERT OR IGNORE INTO photos (path, date_created, width, height, size, year, month, 
                                        is_raw, raw_format, country, country_name, aspect_ratio, rating,
                                        created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                    rusqlite::params![
                        photo.path,
                        photo.date_created,
                        photo.width,
                        photo.height,
                        photo.size as i64,
                        photo.year,
                        photo.month,
                        photo.is_raw,
                        photo.raw_format,
                        photo.country,
                        photo.country_name,
                        photo.aspect_ratio,
                        photo.rating,
                        now,
                        now,
                    ],
                ).map_err(|e| format!("Failed to insert photo in batch: {}", e))?;
                
                // Insert EXIF and colors if present
                if let Some(exif) = &photo.exif {
                    tx.execute(
                        "INSERT OR REPLACE INTO exif_data (photo_path, camera_make, camera_model, iso, aperture, 
                                               shutter_speed, focal_length, gps_latitude, gps_longitude, 
                                               gps_latitude_ref, gps_longitude_ref)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        rusqlite::params![
                            photo.path,
                            exif.camera_make,
                            exif.camera_model,
                            exif.iso,
                            exif.aperture,
                            exif.shutter_speed,
                            exif.focal_length,
                            exif.gps_latitude,
                            exif.gps_longitude,
                            exif.gps_latitude_ref,
                            exif.gps_longitude_ref,
                        ],
                    ).map_err(|e| format!("Failed to insert EXIF in batch: {}", e))?;
                }
                
                // Only update colors if the photo has color data
                // This preserves existing colors during re-scan when colors aren't extracted
                if let Some(colors) = &photo.dominant_colors {
                    // Delete existing colors for this photo first
                    tx.execute(
                        "DELETE FROM photo_colors WHERE photo_path = ?1",
                        rusqlite::params![photo.path],
                    ).map_err(|e| format!("Failed to delete existing colors: {}", e))?;
                    
                    // Insert new colors
                    for (position, color) in colors.iter().enumerate() {
                        tx.execute(
                            "INSERT INTO photo_colors (photo_path, r, g, b, position)
                             VALUES (?1, ?2, ?3, ?4, ?5)",
                            rusqlite::params![
                                photo.path,
                                color.r,
                                color.g,
                                color.b,
                                position as i32,
                            ],
                        ).map_err(|e| format!("Failed to insert color in batch: {}", e))?;
                    }
                }
            }
            
            tx.commit()
                .map_err(|e| format!("Failed to commit batch transaction: {}", e))?;
        }
        
        // Optimize after bulk insert
        self.optimize()?;
        
        Ok(())
    }
    
    // ============================================================================
    // ALBUM OPERATIONS
    // ============================================================================
    
    /// Clears all albums and their photo associations
    pub fn clear_albums(&self) -> Result<(), String> {
        self.conn.execute("DELETE FROM album_photos", [])
            .map_err(|e| format!("Failed to clear album_photos: {}", e))?;
        self.conn.execute("DELETE FROM albums", [])
            .map_err(|e| format!("Failed to clear albums: {}", e))?;
        Ok(())
    }
    
    /// Inserts an album with its photo associations
    pub fn insert_album(&mut self, album: &crate::models::Album) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        let now = chrono::Utc::now().timestamp();
        
        // Insert album
        tx.execute(
            "INSERT INTO albums (id, name, created_at, updated_at, parent_id, folder_path, is_manual, is_orphaned) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                album.id, 
                album.name, 
                now, 
                now,
                album.parent_id,
                album.folder_path,
                album.is_manual,
                album.is_orphaned
            ],
        ).map_err(|e| format!("Failed to insert album: {}", e))?;
        
        // Insert album-photo associations
        for photo_path in &album.photo_paths {
            tx.execute(
                "INSERT INTO album_photos (album_id, photo_path, added_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![album.id, photo_path, now],
            ).map_err(|e| format!("Failed to insert album-photo association: {}", e))?;
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit album transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Updates an existing album with its photo associations
    pub fn update_album(&mut self, album: &crate::models::Album) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        let now = chrono::Utc::now().timestamp();
        
        // Update album metadata
        tx.execute(
            "UPDATE albums SET name = ?1, updated_at = ?2, parent_id = ?3, folder_path = ?4, is_manual = ?5, is_orphaned = ?6 
             WHERE id = ?7",
            rusqlite::params![
                album.name,
                now,
                album.parent_id,
                album.folder_path,
                album.is_manual,
                album.is_orphaned,
                album.id
            ],
        ).map_err(|e| format!("Failed to update album: {}", e))?;
        
        // Delete existing photo associations
        tx.execute(
            "DELETE FROM album_photos WHERE album_id = ?1",
            rusqlite::params![album.id],
        ).map_err(|e| format!("Failed to delete old album-photo associations: {}", e))?;
        
        // Insert new photo associations
        for photo_path in &album.photo_paths {
            tx.execute(
                "INSERT INTO album_photos (album_id, photo_path, added_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![album.id, photo_path, now],
            ).map_err(|e| format!("Failed to insert album-photo association: {}", e))?;
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit album update transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Gets all albums
    pub fn get_albums(&self) -> Result<Vec<crate::models::Album>, String> {
        use std::collections::HashMap;
        
        // First, get all albums
        let mut stmt = self.conn.prepare(
            "SELECT id, name, created_at, parent_id, folder_path, is_manual, is_orphaned 
             FROM albums ORDER BY name"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let albums = stmt.query_map([], |row| {
            let album_id: String = row.get(0)?;
            let name: String = row.get(1)?;
            let created_at: i64 = row.get(2)?;
            let parent_id: Option<String> = row.get(3)?;
            let folder_path: Option<String> = row.get(4)?;
            let is_manual: bool = row.get(5)?;
            let is_orphaned: bool = row.get(6)?;
            
            Ok((album_id, name, created_at, parent_id, folder_path, is_manual, is_orphaned))
        })
        .map_err(|e| format!("Failed to query albums: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect albums: {}", e))?;
        
        // Get all album-photo associations in one query
        let mut photo_stmt = self.conn.prepare(
            "SELECT album_id, photo_path FROM album_photos ORDER BY album_id, added_at"
        ).map_err(|e| format!("Failed to prepare photo statement: {}", e))?;
        
        let mut album_photos: HashMap<String, Vec<String>> = HashMap::new();
        let rows = photo_stmt.query_map([], |row| {
            let album_id: String = row.get(0)?;
            let photo_path: String = row.get(1)?;
            Ok((album_id, photo_path))
        })
        .map_err(|e| format!("Failed to query album photos: {}", e))?;
        
        for row in rows {
            let (album_id, photo_path) = row.map_err(|e| format!("Failed to read row: {}", e))?;
            album_photos.entry(album_id).or_insert_with(Vec::new).push(photo_path);
        }
        
        // Build final result
        let mut result = Vec::new();
        for (album_id, name, created_at, parent_id, folder_path, is_manual, is_orphaned) in albums {
            let photo_paths = album_photos.remove(&album_id).unwrap_or_else(Vec::new);
            result.push(crate::models::Album {
                id: album_id,
                name,
                photo_paths,
                created_at,
                parent_id,
                folder_path,
                is_manual,
                is_orphaned,
            });
        }
        
        Ok(result)
    }
    
    /// Gets photo paths for an album
    fn get_album_photos(&self, album_id: &str) -> Result<Vec<String>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT photo_path FROM album_photos WHERE album_id = ?1 ORDER BY added_at"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let paths = stmt.query_map([album_id], |row| row.get(0))
            .map_err(|e| format!("Failed to query album photos: {}", e))?
            .collect::<Result<Vec<String>, _>>()
            .map_err(|e| format!("Failed to collect album photos: {}", e))?;
        
        Ok(paths)
    }
    
    /// Gets all photos that don't have color data
    pub fn get_photos_without_colors(&self) -> Result<Vec<crate::models::Photo>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT * FROM photos 
             WHERE path NOT IN (SELECT DISTINCT photo_path FROM photo_colors)
             ORDER BY date_created DESC"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let photos = stmt.query_map([], |row| {
            Ok(crate::models::Photo {
                path: row.get(0)?,
                date_created: row.get(1)?,
                width: row.get(2)?,
                height: row.get(3)?,
                size: row.get(4)?,
                year: row.get(5)?,
                month: row.get(6)?,
                exif: None, // EXIF data not needed for color extraction
                is_raw: row.get(7)?,
                raw_format: row.get(8)?,
                dominant_colors: None, // Will be populated after extraction
                country: row.get(9)?,
                country_name: row.get(10)?,
                aspect_ratio: row.get(11)?,
                rating: row.get(12).unwrap_or(0), // Default to 0 if not present
                tags: None, // Tags not needed for color extraction
            })
        })
        .map_err(|e| format!("Failed to query photos: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect photos: {}", e))?;
        
        Ok(photos)
    }
    
    /// Checks if a photo has color data
    pub fn has_color_data(&self, photo_path: &str) -> Result<bool, String> {
        let count: i64 = self.conn
            .query_row(
                "SELECT COUNT(*) FROM photo_colors WHERE photo_path = ?1",
                [photo_path],
                |row| row.get(0)
            )
            .map_err(|e| format!("Failed to check color data: {}", e))?;
        
        Ok(count > 0)
    }
    
    /// Saves color data for a single photo
    pub fn save_photo_colors(&mut self, photo_path: &str, colors: &[crate::models::RgbColor]) -> Result<(), String> {
        // Validate color count (max 5 colors)
        if colors.len() > 5 {
            return Err(format!("Too many colors: {} (max 5)", colors.len()));
        }
        
        // Validate RGB values are in range 0-255
        for (i, color) in colors.iter().enumerate() {
            if color.r > 255 {
                return Err(format!("Color {} red value out of range: {} (max 255)", i, color.r));
            }
            if color.g > 255 {
                return Err(format!("Color {} green value out of range: {} (max 255)", i, color.g));
            }
            if color.b > 255 {
                return Err(format!("Color {} blue value out of range: {} (max 255)", i, color.b));
            }
        }
        
        // Start transaction for atomic operation
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        // Delete existing colors for this photo (if any)
        tx.execute(
            "DELETE FROM photo_colors WHERE photo_path = ?1",
            [photo_path]
        ).map_err(|e| format!("Failed to delete existing colors: {}", e))?;
        
        // Insert new colors
        for (position, color) in colors.iter().enumerate() {
            tx.execute(
                "INSERT INTO photo_colors (photo_path, r, g, b, position) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![photo_path, color.r, color.g, color.b, position as i32]
            ).map_err(|e| format!("Failed to insert color: {}", e))?;
        }
        
        // Commit transaction
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Clears all color data from the database
    /// This is used for re-extracting all colors
    pub fn clear_all_colors(&mut self) -> Result<usize, String> {
        let count: i64 = self.conn
            .query_row("SELECT COUNT(*) FROM photo_colors", [], |row| row.get(0))
            .map_err(|e| format!("Failed to count colors: {}", e))?;
        
        self.conn.execute("DELETE FROM photo_colors", [])
            .map_err(|e| format!("Failed to clear colors: {}", e))?;
        
        Ok(count as usize)
    }
    
    // ============================================================================
    // EXTENSION SETTINGS OPERATIONS
    // ============================================================================
    
    /// Saves extension settings to the database
    pub fn save_extension_settings(
        &self,
        extension_id: &str,
        settings: serde_json::Value,
    ) -> Result<(), String> {
        let settings_json = serde_json::to_string(&settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;
        
        let now = chrono::Utc::now().timestamp();
        
        self.conn.execute(
            "INSERT OR REPLACE INTO extension_settings (extension_id, settings, updated_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![extension_id, settings_json, now],
        )
        .map_err(|e| format!("Failed to save extension settings: {}", e))?;
        
        Ok(())
    }
    
    /// Loads extension settings from the database
    pub fn load_extension_settings(
        &self,
        extension_id: &str,
    ) -> Result<Option<serde_json::Value>, String> {
        let result = self.conn.query_row(
            "SELECT settings FROM extension_settings WHERE extension_id = ?1",
            rusqlite::params![extension_id],
            |row| {
                let settings_json: String = row.get(0)?;
                Ok(settings_json)
            },
        );
        
        match result {
            Ok(settings_json) => {
                let settings = serde_json::from_str(&settings_json)
                    .map_err(|e| format!("Failed to deserialize settings: {}", e))?;
                Ok(Some(settings))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(format!("Failed to load extension settings: {}", e)),
        }
    }
    
    /// Sets the rating for a single photo
    pub fn set_photo_rating(&mut self, photo_path: &str, rating: i32) -> Result<(), String> {
        // Validate rating (0-5)
        if rating < 0 || rating > 5 {
            return Err(format!("Invalid rating: {}. Must be between 0 and 5.", rating));
        }
        
        self.conn.execute(
            "UPDATE photos SET rating = ?1 WHERE path = ?2",
            rusqlite::params![rating, photo_path],
        ).map_err(|e| format!("Failed to set rating for {}: {}", photo_path, e))?;
        
        Ok(())
    }
    
    /// Gets rating statistics for all photos
    pub fn get_rating_statistics(&self) -> Result<crate::models::RatingStats, String> {
        let mut stmt = self.conn.prepare(
            "SELECT rating, COUNT(*) FROM photos GROUP BY rating"
        ).map_err(|e| format!("Failed to prepare rating stats query: {}", e))?;
        
        let mut stats = crate::models::RatingStats {
            unrated: 0,
            one_star: 0,
            two_star: 0,
            three_star: 0,
            four_star: 0,
            five_star: 0,
            total: 0,
        };
        
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, i32>(0)?, row.get::<_, i32>(1)?))
        }).map_err(|e| format!("Failed to execute rating stats query: {}", e))?;
        
        for row in rows {
            let (rating, count) = row.map_err(|e| format!("Failed to read rating stats row: {}", e))?;
            stats.total += count;
            
            match rating {
                0 => stats.unrated = count,
                1 => stats.one_star = count,
                2 => stats.two_star = count,
                3 => stats.three_star = count,
                4 => stats.four_star = count,
                5 => stats.five_star = count,
                _ => {} // Ignore invalid ratings
            }
        }
        
        Ok(stats)
    }
    
    // ============================================================================
    // TAG OPERATIONS
    // ============================================================================
    
    /// Saves or updates a tag in the database
    pub fn save_tag(&mut self, name: &str, category: Option<&str>) -> Result<String, String> {
        // Check if tag already exists
        let existing_tag: Option<String> = self.conn
            .query_row(
                "SELECT id FROM tags WHERE name = ?1",
                [name],
                |row| row.get(0)
            )
            .ok();
        
        if let Some(tag_id) = existing_tag {
            // Update existing tag
            if let Some(cat) = category {
                self.conn.execute(
                    "UPDATE tags SET category = ?1 WHERE id = ?2",
                    rusqlite::params![cat, &tag_id]
                ).map_err(|e| format!("Failed to update tag: {}", e))?;
            }
            Ok(tag_id)
        } else {
            // Create new tag
            let tag_id = uuid::Uuid::new_v4().to_string();
            let now = chrono::Utc::now().timestamp();
            
            self.conn.execute(
                "INSERT INTO tags (id, name, category, usage_count, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
                rusqlite::params![&tag_id, name, category, now]
            ).map_err(|e| format!("Failed to create tag: {}", e))?;
            
            Ok(tag_id)
        }
    }
    
    /// Gets all tags for a photo
    pub fn get_photo_tags(&self, photo_path: &str) -> Result<Vec<crate::models::Tag>, String> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.name, t.category, t.usage_count, t.created_at
             FROM tags t
             JOIN photo_tags pt ON t.id = pt.tag_id
             WHERE pt.photo_path = ?1
             ORDER BY t.name"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let tags = stmt.query_map([photo_path], |row| {
            Ok(crate::models::Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                category: row.get(2)?,
                usage_count: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| format!("Failed to query tags: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect tags: {}", e))?;
        
        Ok(tags)
    }
    
    /// Saves tags for a photo (replaces existing tags)
    pub fn save_photo_tags(&mut self, photo_path: &str, tag_names: &[String], categories: &std::collections::HashMap<String, String>) -> Result<(), String> {
        println!("🗄️  Database::save_photo_tags called");
        println!("   photo_path: {}", photo_path);
        println!("   tag_names: {:?}", tag_names);
        
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        println!("   ✅ Transaction started");
        
        // Delete existing photo_tags for this photo
        let deleted = tx.execute(
            "DELETE FROM photo_tags WHERE photo_path = ?1",
            [photo_path]
        ).map_err(|e| format!("Failed to delete existing tags: {}", e))?;
        println!("   🗑️  Deleted {} existing tag associations", deleted);
        
        let now = chrono::Utc::now().timestamp();
        
        // For each tag, ensure it exists and create association
        for tag_name in tag_names {
            let tag_name = tag_name.trim();
            if tag_name.is_empty() {
                continue;
            }
            
            // Get or create tag (inline to avoid borrow checker issues)
            let category = categories.get(tag_name).map(|s| s.as_str());
            
            // Check if tag exists
            let tag_id: Option<String> = tx.query_row(
                "SELECT id FROM tags WHERE name = ?1",
                [tag_name],
                |row| row.get(0)
            ).ok();
            
            let tag_id = if let Some(id) = tag_id {
                println!("   ♻️  Using existing tag: {} (id: {})", tag_name, id);
                id
            } else {
                // Create new tag
                let new_id = uuid::Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO tags (id, name, category, usage_count, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
                    rusqlite::params![&new_id, tag_name, category, now]
                ).map_err(|e| format!("Failed to create tag: {}", e))?;
                println!("   ➕ Created new tag: {} (id: {}, category: {:?})", tag_name, new_id, category);
                new_id
            };
            
            // Create photo-tag association
            tx.execute(
                "INSERT INTO photo_tags (photo_path, tag_id, created_at) VALUES (?1, ?2, ?3)",
                rusqlite::params![photo_path, &tag_id, now]
            ).map_err(|e| format!("Failed to create photo-tag association: {}", e))?;
            println!("   🔗 Created photo-tag association");
            
            // Increment usage count
            tx.execute(
                "UPDATE tags SET usage_count = usage_count + 1 WHERE id = ?1",
                [&tag_id]
            ).map_err(|e| format!("Failed to update usage count: {}", e))?;
            println!("   📊 Incremented usage count");
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        println!("   ✅ Transaction committed successfully");
        
        Ok(())
    }

    /// Deletes tags from a photo
    pub fn delete_photo_tags(&mut self, photo_path: &str, tag_ids: &[String]) -> Result<(), String> {
        let tx = self.conn.transaction()
            .map_err(|e| format!("Failed to start transaction: {}", e))?;
        
        for tag_id in tag_ids {
            tx.execute(
                "DELETE FROM photo_tags WHERE photo_path = ?1 AND tag_id = ?2",
                rusqlite::params![photo_path, tag_id]
            ).map_err(|e| format!("Failed to delete photo-tag: {}", e))?;
            
            // Decrement usage count
            tx.execute(
                "UPDATE tags SET usage_count = MAX(0, usage_count - 1) WHERE id = ?1",
                [tag_id]
            ).map_err(|e| format!("Failed to update usage count: {}", e))?;
        }
        
        tx.commit()
            .map_err(|e| format!("Failed to commit transaction: {}", e))?;
        
        Ok(())
    }
    
    /// Gets all tags, optionally filtered by search query
    pub fn get_all_tags(&self, search_query: Option<&str>) -> Result<Vec<crate::models::Tag>, String> {
        let query = if let Some(q) = search_query {
            format!(
                "SELECT id, name, category, usage_count, created_at 
                 FROM tags 
                 WHERE name LIKE '%{}%' 
                 ORDER BY usage_count DESC, name ASC 
                 LIMIT 20",
                q.replace("'", "''") // Escape single quotes
            )
        } else {
            "SELECT id, name, category, usage_count, created_at 
             FROM tags 
             ORDER BY usage_count DESC, name ASC".to_string()
        };
        
        let mut stmt = self.conn.prepare(&query)
            .map_err(|e| format!("Failed to prepare statement: {}", e))?;
        
        let tags = stmt.query_map([], |row| {
            Ok(crate::models::Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                category: row.get(2)?,
                usage_count: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| format!("Failed to query tags: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect tags: {}", e))?;
        
        Ok(tags)
    }
    
    /// Batch saves tags for multiple photos
    pub fn batch_save_tags(&mut self, photo_paths: &[String], tags_to_add: &[String], tags_to_remove: &[String], categories: &std::collections::HashMap<String, String>) -> Result<usize, String> {
        let mut updated_count = 0;
        
        for photo_path in photo_paths {
            // Get current tags
            let current_tags = self.get_photo_tags(photo_path)?;
            let mut tag_names: Vec<String> = current_tags.iter().map(|t| t.name.clone()).collect();
            
            // Remove tags
            tag_names.retain(|name| !tags_to_remove.contains(name));
            
            // Add new tags
            for tag in tags_to_add {
                if !tag_names.contains(tag) {
                    tag_names.push(tag.clone());
                }
            }
            
            // Save updated tags
            self.save_photo_tags(photo_path, &tag_names, categories)?;
            updated_count += 1;
        }
        
        Ok(updated_count)
    }
}


/// Photo query filters
#[derive(Debug, Clone, Default)]
pub struct PhotoFilters {
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub country: Option<String>,
    pub is_raw: Option<bool>,
    pub limit: Option<usize>,
}

/// Database statistics
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DatabaseStats {
    pub photo_count: usize,
    pub album_count: usize,
    pub face_count: usize,
    pub object_count: usize,
    pub people_count: usize,
    pub file_size_bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    
    fn get_test_db_path() -> PathBuf {
        let temp_dir = std::env::temp_dir();
        temp_dir.join(format!("picasera_test_{}.db", uuid::Uuid::new_v4()))
    }
    
    fn cleanup_test_db(path: &PathBuf) {
        let _ = fs::remove_file(path);
        let _ = fs::remove_file(path.with_extension("db-shm"));
        let _ = fs::remove_file(path.with_extension("db-wal"));
    }
    
    #[test]
    fn test_database_creation() {
        let db = Database::new();
        assert!(db.is_ok(), "Database creation should succeed");
    }
    
    #[test]
    fn test_schema_initialization() {
        let db = Database::new().expect("Failed to create database");
        let result = db.initialize_schema();
        assert!(result.is_ok(), "Schema initialization should succeed");
        
        // Verify schema version was set
        let version = db.get_schema_version().expect("Failed to get schema version");
        assert_eq!(version, 1, "Schema version should be 1");
    }
    
    #[test]
    fn test_foreign_keys_enabled() {
        let db = Database::new().expect("Failed to create database");
        
        // Check if foreign keys are enabled
        let fk_enabled: i32 = db.conn
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .expect("Failed to check foreign keys");
        
        assert_eq!(fk_enabled, 1, "Foreign keys should be enabled");
    }
    
    #[test]
    fn test_is_empty() {
        let db = Database::new().expect("Failed to create database");
        db.initialize_schema().expect("Failed to initialize schema");
        
        let is_empty = db.is_empty().expect("Failed to check if empty");
        assert!(is_empty, "New database should be empty");
    }
    
    #[test]
    fn test_count_photos() {
        let db = Database::new().expect("Failed to create database");
        db.initialize_schema().expect("Failed to initialize schema");
        
        let count = db.count_photos().expect("Failed to count photos");
        assert_eq!(count, 0, "New database should have 0 photos");
    }
    
    #[test]
    fn test_get_stats() {
        let db = Database::new().expect("Failed to create database");
        db.initialize_schema().expect("Failed to initialize schema");
        
        let stats = db.get_stats().expect("Failed to get stats");
        assert_eq!(stats.photo_count, 0);
        assert_eq!(stats.album_count, 0);
        assert_eq!(stats.face_count, 0);
        assert_eq!(stats.object_count, 0);
        assert!(stats.file_size_bytes > 0, "Database file should have size");
    }
}
