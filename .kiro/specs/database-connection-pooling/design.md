# Design Document

## Overview

This design implements a database connection pooling system for Picasero to eliminate the performance bottleneck caused by creating new database connections on every operation. The current implementation calls `Database::new()` for each thumbnail check, taking 2-3ms per call and accumulating to 2.5+ seconds of delay. The solution uses Rust's `lazy_static` pattern to create a global, thread-safe connection pool that is initialized once and reused throughout the application lifecycle.

## Architecture

### Current Architecture (Problem)

```
Thumbnail Check Request
    ↓
get_cached_thumbnail()
    ↓
Database::new()  ← Creates new connection (2-3ms)
    ↓
Open SQLite file
    ↓
Execute query
    ↓
Close connection
    ↓
Return result
```

**Problem**: Each operation pays the 2-3ms connection overhead.

### New Architecture (Solution)

```
Application Startup
    ↓
lazy_static initialization (on first use)
    ↓
Create DatabasePool
    ↓
Open single SQLite connection
    ↓
Store in Mutex<Connection>

---

Thumbnail Check Request
    ↓
get_cached_thumbnail()
    ↓
DatabasePool::get_connection()  ← Reuses existing connection (<0.1ms)
    ↓
Lock mutex
    ↓
Execute query
    ↓
Unlock mutex
    ↓
Return result
```

**Benefit**: Connection overhead paid once, all subsequent operations are fast.

## Components and Interfaces

### 1. DatabasePool

A global singleton that manages a single SQLite connection with thread-safe access.

```rust
pub struct DatabasePool {
    connection: Mutex<Connection>,
}

impl DatabasePool {
    /// Creates a new database pool with a single connection
    fn new() -> Result<Self, String>;
    
    /// Gets a reference to the pooled connection (locks mutex)
    pub fn get_connection(&self) -> Result<MutexGuard<Connection>, String>;
    
    /// Executes a query with automatic connection management
    pub fn execute<F, T>(&self, f: F) -> Result<T, String>
    where F: FnOnce(&Connection) -> Result<T, String>;
}
```

### 2. Global Pool Instance

```rust
lazy_static! {
    static ref DB_POOL: DatabasePool = DatabasePool::new()
        .expect("Failed to initialize database pool");
}
```

### 3. Updated Database Module

The existing `Database` struct will be refactored to use the pool:

```rust
pub struct Database;

impl Database {
    /// Gets a connection from the pool (fast, reuses existing connection)
    pub fn connection() -> Result<MutexGuard<'static, Connection>, String> {
        DB_POOL.get_connection()
    }
    
    /// Convenience method for executing queries
    pub fn execute<F, T>(f: F) -> Result<T, String>
    where F: FnOnce(&Connection) -> Result<T, String> {
        DB_POOL.execute(f)
    }
}
```

### 4. Updated Thumbnail Cache

```rust
pub fn get_cached_thumbnail(photo_path: &str) -> Result<Option<String>, String> {
    // Use pooled connection - no Database::new() overhead
    let conn = Database::connection()?;
    
    let cache_key: Option<String> = match conn
        .query_row(
            "SELECT cache_key FROM thumbnail_cache WHERE source_path = ?1",
            [photo_path],
            |row| row.get(0)
        ) {
        Ok(key) => Some(key),
        Err(rusqlite::Error::QueryReturnedNoRows) => None,
        Err(e) => return Err(format!("Database query failed: {}", e)),
    };
    
    // ... rest of implementation
}
```

## Data Models

No changes to existing data models. The database schema remains the same:

- `photos` table
- `albums` table
- `album_photos` table
- `thumbnail_cache` table
- `faces` table
- `people` table
- `face_tags` table

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Connection Reuse

*For any* sequence of database operations, the system should create at most one database connection during the application lifecycle.

**Validates: Requirements 1.3**

### Property 2: Thread Safety

*For any* concurrent database operations, the system should ensure that no two operations access the connection simultaneously, preventing data corruption.

**Validates: Requirements 1.5**

### Property 3: Database Lookup Performance

*For any* thumbnail lookup operation, the database connection acquisition time should be less than 1ms (excluding query execution time).

**Validates: Requirements 1.2**

## Error Handling

### Connection Initialization Errors

```rust
lazy_static! {
    static ref DB_POOL: DatabasePool = DatabasePool::new()
        .expect("Failed to initialize database pool");
}
```

If the database cannot be opened on first access, the application will panic with a clear error message. This is acceptable because the application cannot function without database access.

### Mutex Lock Errors

```rust
pub fn get_connection(&self) -> Result<MutexGuard<Connection>, String> {
    self.connection.lock()
        .map_err(|e| format!("Failed to acquire database lock: {}", e))
}
```

If a mutex is poisoned (a thread panicked while holding the lock), return an error. The calling code can decide whether to retry or propagate the error.

### Query Execution Errors

Query errors are handled the same as before - returned as `Result<T, String>` to the caller.

## Testing Strategy

### Unit Tests

- Test `DatabasePool::new()` creates a valid connection
- Test `get_connection()` returns a working connection
- Test multiple sequential operations reuse the same connection
- Test error handling when database file is missing or corrupted

### Property-Based Tests

We will use the `quickcheck` crate for property-based testing in Rust.

**Property Test 1: Connection Reuse**
- Generate random sequences of database operations
- Verify that only one connection is created (check connection ID or file handle)
- **Validates: Property 1**

**Property Test 2: Thread Safety**
- Generate random concurrent database operations
- Execute them in parallel using `rayon` or `tokio`
- Verify no data corruption occurs (check database integrity)
- **Validates: Property 2**

**Property Test 3: Performance**
- Generate random photo paths
- Measure time to acquire connection (should be <1ms)
- Verify 99th percentile is under threshold
- **Validates: Property 3**

### Integration Tests

- Test thumbnail cache operations with pooled connections
- Test photo indexing operations with pooled connections
- Test album operations with pooled connections
- Verify all operations complete successfully and data is persisted correctly

### Performance Tests

- Benchmark `Database::new()` vs `DatabasePool::get_connection()`
- Measure end-to-end thumbnail lookup time before and after
- Target: <10ms for thumbnail lookup (down from 2500ms)

## Implementation Notes

### Why Single Connection Instead of Pool?

SQLite has limited concurrency benefits from multiple connections:
- SQLite uses file-level locking
- Multiple connections can cause lock contention
- A single connection with mutex is simpler and sufficient for our use case
- If we need more concurrency later, we can upgrade to a proper pool (e.g., `r2d2`)

### Why lazy_static Instead of OnceCell?

- `lazy_static` is well-established and stable
- Provides clear initialization semantics
- Works well with Mutex for thread safety
- Alternative: `std::sync::OnceLock` (Rust 1.70+) could also work

### Migration Strategy

1. Add `DatabasePool` struct and global instance
2. Update `Database` module to use pool internally
3. No changes required to calling code (API remains compatible)
4. Remove old `Database::new()` implementation
5. Test thoroughly before deployment

### Performance Expectations

**Before:**
- Thumbnail check: 2500ms (mostly connection overhead)
- Database::new(): 2-3ms per call

**After:**
- Thumbnail check: <10ms (mostly query execution)
- DatabasePool::get_connection(): <0.1ms (mutex lock only)

**Expected improvement: 250x faster**

## Alternative Approaches Considered

### 1. Connection Pool with Multiple Connections

**Pros:**
- Better concurrency for read-heavy workloads
- Industry standard approach

**Cons:**
- More complex implementation
- SQLite doesn't benefit much from multiple connections
- Overkill for our use case

**Decision:** Use single connection for simplicity. Can upgrade later if needed.

### 2. Thread-Local Connections

**Pros:**
- No mutex contention
- Each thread has its own connection

**Cons:**
- More memory usage (one connection per thread)
- SQLite write operations still serialize
- Complexity in managing multiple connections

**Decision:** Single global connection is simpler and sufficient.

### 3. Keep Current Approach, Optimize Database::new()

**Pros:**
- Minimal code changes
- No architectural changes

**Cons:**
- Cannot eliminate connection overhead
- Still pays 2-3ms per operation
- Doesn't solve the root problem

**Decision:** Connection pooling is the proper solution.

## Dependencies

- `lazy_static = "1.4"` - For global static initialization
- `rusqlite` - Already in use, no changes needed
- `quickcheck` - For property-based testing (dev dependency)

## Security Considerations

- Database file permissions remain unchanged
- Mutex ensures thread-safe access
- No new attack surface introduced
- Connection pooling is a standard, well-understood pattern

## Future Enhancements

- Upgrade to `r2d2` connection pool if concurrency needs increase
- Add connection health checks and automatic reconnection
- Implement connection timeout and retry logic
- Add metrics for connection pool usage (wait times, contention, etc.)
