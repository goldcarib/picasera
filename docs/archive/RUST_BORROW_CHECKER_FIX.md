# Rust Borrow Checker Fix - Complete ✅

## Problem

The `save_photo_tags` method in `database.rs` had a borrow checker issue when trying to call `get_or_create_tag_in_tx` within a transaction. The helper method required a mutable reference to `self`, but we already had an immutable borrow through the transaction.

## Error Message

```
error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
```

## Root Cause

The transaction (`tx`) held an immutable borrow of `self.conn`, and calling `get_or_create_tag_in_tx(&mut self, ...)` tried to take a mutable borrow of `self`, which violated Rust's borrowing rules.

## Solution

Inlined the `get_or_create_tag_in_tx` logic directly into the `save_photo_tags` method to avoid the conflicting borrows. The transaction object (`tx`) can be used directly for queries without needing to borrow `self`.

## Changes Made

**File**: `src-tauri/src/database.rs` (lines 1206-1229)

**Before:**
```rust
// Get or create tag
let tag_id = self.get_or_create_tag_in_tx(&tx, tag_name, categories.get(tag_name).map(|s| s.as_str()))?;
```

**After:**
```rust
// Get or create tag (inline to avoid borrow checker issues)
let category = categories.get(tag_name).map(|s| s.as_str());

// Check if tag exists
let tag_id: Option<String> = tx.query_row(
    "SELECT id FROM tags WHERE name = ?1",
    [tag_name],
    |row| row.get(0)
).ok();

let tag_id = if let Some(id) = tag_id {
    id
} else {
    // Create new tag
    let new_id = uuid::Uuid::new_v4().to_string();
    tx.execute(
        "INSERT INTO tags (id, name, category, usage_count, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
        rusqlite::params![&new_id, tag_name, category, now]
    ).map_err(|e| format!("Failed to create tag: {}", e))?;
    new_id
};
```

## Benefits

1. **Compiles successfully** - No more borrow checker errors
2. **Same functionality** - Logic is identical to the helper method
3. **Better performance** - Eliminates one function call per tag
4. **Clearer code** - All transaction logic is in one place

## Verification

Compilation successful with `cargo check`:
```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.80s
```

Only warnings remain (unused imports and dead code), no errors.

## Impact

This fix unblocks the manual photo tagging feature implementation. The backend is now ready for:
- Task 4: TypeScript types and store updates
- Task 5-17: Frontend UI components and integration

## Alternative Approaches Considered

1. **Pass transaction as parameter** - Would require changing method signature and all callers
2. **Use RefCell for interior mutability** - Adds runtime overhead and complexity
3. **Restructure database methods** - Would require extensive refactoring

The inline approach was chosen for its simplicity and zero runtime cost.

## Related Files

- `src-tauri/src/database.rs` - Fixed method
- `src-tauri/src/commands/tag_commands.rs` - Uses this method
- `.kiro/specs/manual-photo-tagging/tasks.md` - Task tracking

## Status

✅ **COMPLETE** - Backend compilation successful, ready for frontend implementation.
