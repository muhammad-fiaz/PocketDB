---
title: Database API Reference | PocketDB
description: Complete API reference for the Database struct in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, database api, collection management, transactions, backup
---


# Database API Reference


The `Database` struct is the main entry point for all PocketDB operations.

## Import

```rust
use pocketdb::Database;
```

## Methods

### `Database::open`

```rust
pub fn open(path: impl AsRef<Path>) -> Result<Self>
```

Opens or creates a database at the given path with default settings. If the file exists, WAL recovery is performed automatically.

**Parameters:**
- `path` — Path to the database file (e.g., `"data.pdb"`)

**Returns:** `Result<Database>`

**Example:**
```rust
let db = Database::open("mydata.pdb")?;
```

---

### `Database::builder`

```rust
pub fn builder(path: impl AsRef<Path>) -> DatabaseConfig
```

Returns a `DatabaseConfig` builder for customizing database settings.

**Example:**
```rust
let db = Database::builder("mydata.pdb")
    .build()?;
```

---

### `Database::collection`

```rust
pub fn collection(&self, name: &str) -> Result<Arc<Collection>>
```

Returns a collection handle, creating it if it doesn't exist. Collections are created lazily on first access.

**Parameters:**
- `name` — The collection name

**Returns:** `Result<Arc<Collection>>`

**Example:**
```rust
let users = db.collection("users")?;
```

---

### `Database::begin_transaction`

```rust
pub fn begin_transaction(&self) -> Result<Transaction<'_>>
```

Begins a multi-collection ACID transaction. Operations within the transaction are buffered until `commit()` is called.

**Returns:** `Result<Transaction>`

**Example:**
```rust
let mut tx = db.begin_transaction()?;
{
    let mut col = tx.collection("users")?;
    col.insert(doc! { "name" => "Alice" })?;
}
tx.commit()?;
```

---

### `Database::list_collections`

```rust
pub fn list_collections(&self) -> Vec<String>
```

Returns the names of all collections in the database.

**Returns:** `Vec<String>`

**Example:**
```rust
let names = db.list_collections();
for name in &names {
    println!("Collection: {}", name);
}
```

---

### `Database::drop_collection`

```rust
pub fn drop_collection(&self, name: &str) -> Result<()>
```

Drops a collection, removing it from the database.

**Parameters:**
- `name` — The collection name to drop

**Returns:** `Result<()>`

---

### `Database::stats`

```rust
pub fn stats(&self) -> DatabaseStats
```

Returns database statistics.

**Returns:** `DatabaseStats` with fields:
- `page_count: u64` — Total pages in the database file
- `free_pages: u64` — Number of free (reusable) pages
- `collection_count: u64` — Number of collections
- `file_size: u64` — File size in bytes

**Example:**
```rust
let stats = db.stats();
println!("Pages: {}, Size: {} bytes", stats.page_count, stats.file_size);
```

---

### `Database::backup_to`

```rust
pub fn backup_to(&self, dest: impl AsRef<Path>) -> Result<()>
```

Creates a hot backup of the database to the given path.

**Parameters:**
- `dest` — Destination path for the backup file

**Returns:** `Result<()>`

---

### `Database::export_collection_json`

```rust
pub fn export_collection_json(&self, name: &str, dest: impl AsRef<Path>) -> Result<()>
```

Exports a collection's documents as a JSON array to a file.

**Parameters:**
- `name` — Collection name to export
- `dest` — Destination file path

**Returns:** `Result<()>`

---

### `Database::import_collection_json`

```rust
pub fn import_collection_json(&self, name: &str, src: impl AsRef<Path>) -> Result<usize>
```

Imports documents from a JSON array file into a collection.

**Parameters:**
- `name` — Target collection name
- `src` — Source JSON file path

**Returns:** `Result<usize>` — Number of documents imported

## DatabaseStats

```rust
pub struct DatabaseStats {
    pub page_count: u64,
    pub free_pages: u64,
    pub collection_count: u64,
    pub file_size: u64,
}
```

## Drop Behavior

When the `Database` is dropped, it automatically syncs all data to disk.
