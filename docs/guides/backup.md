---
title: Backup & Export | PocketDB
description: Learn how to perform hot backups and export/import data in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, backup, restore, json export, json import, disaster recovery
---


# Backup & Export


PocketDB provides hot backup and JSON export/import utilities.

## Hot Backup

Create a consistent backup of the database while it's running:

```rust
use pocketdb::Database;

let db = Database::open("mydata.pdb")?;

// Create a hot backup
db.backup_to("mydata_backup.pdb")?;
```

The backup is a byte-for-byte copy of the database file, consistent at the time of the copy.

## JSON Export

Export a collection's documents to a JSON file:

```rust
db.export_collection_json("users", "users_export.json")?;
```

The output is a JSON array of documents:

```json
[
  {
    "_id": "507f1f77bcf86cd799439011",
    "name": "Alice",
    "age": 30,
    "email": "alice@example.com"
  },
  {
    "_id": "507f1f77bcf86cd799439012",
    "name": "Bob",
    "age": 25,
    "email": "bob@example.com"
  }
]
```

## JSON Import

Import documents from a JSON array into a collection:

```rust
let count = db.import_collection_json("users", "users_import.json")?;
println!("Imported {} documents", count);
```

The import reads a JSON array and creates documents from each element. The `_id` field is preserved if present; otherwise a new ObjectId is generated.

## Complete Backup Example

```rust
use pocketdb::{Database, doc};

fn main() -> pocketdb::Result<()> {
    let db = Database::open("production.pdb")?;

    // Hot backup (binary copy)
    db.backup_to("production_backup.pdb")?;

    // Export all collections as JSON
    for name in db.list_collections() {
        let filename = format!("{}_export.json", name);
        db.export_collection_json(&name, &filename)?;
        println!("Exported {} to {}", name, filename);
    }

    Ok(())
}
```

## Restore from Backup

### From Binary Backup

```rust
// Simply open the backup file
let db = Database::open("production_backup.pdb")?;
```

### From JSON Import

```rust
let db = Database::open("restored.pdb")?;

// Import each collection
let count = db.import_collection_json("users", "users_export.json")?;
println!("Restored {} users", count);
```

## Best Practices

1. **Regular backups** — schedule hot backups during low-traffic periods
2. **Test restores** — periodically verify backups can be restored
3. **Keep multiple backups** — maintain rolling backups for point-in-time recovery
4. **Export before migrating** — use JSON export as a safety net before schema changes
5. **Monitor file size** — check `db.stats().file_size` to plan storage
