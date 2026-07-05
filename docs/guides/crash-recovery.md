---
title: Crash Recovery | PocketDB
description: Under the hood of WAL and crash recovery mechanisms in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, crash recovery, write ahead log, wal, durability, reliability
---


# WAL & Crash Recovery


PocketDB uses a Write-Ahead Log (WAL) to ensure durability and enable automatic crash recovery.

## How WAL Works

The WAL records all write operations before they're applied to the main database file:

1. A write operation is first appended to the WAL file (`.pdb-wal`)
2. The operation is then applied to the main database file
3. Once applied, the WAL record can be cleaned up

This ensures that if the process crashes mid-operation, the WAL contains enough information to either complete or roll back the operation.

## Automatic Recovery

When you open a database, WAL recovery is performed automatically:

```rust
use pocketdb::Database;

// Recovery happens automatically on open
let db = Database::open("mydata.pdb")?;
// Any incomplete transactions in the WAL are rolled back
// Committed transactions that weren't applied are replayed
```

### Recovery Process

1. **Open the WAL file** — read any existing WAL records
2. **Replay committed transactions** — apply any operations that were committed but not yet written to the main file
3. **Roll back incomplete transactions** — discard any operations from transactions that weren't committed
4. **Clean up the WAL** — truncate the WAL file after successful recovery

## WAL File

The WAL file is stored alongside your database:

```
mydata.pdb       # Main database file
mydata.pdb-wal   # Write-Ahead Log file
```

The WAL file is automatically managed — you don't need to interact with it directly.

## Durability Guarantees

With WAL enabled, PocketDB provides:

- **Crash Safety**: Committed data is never lost
- **Atomicity**: Each transaction is either fully applied or not at all
- **Durability**: Once `commit()` returns, data is persisted

## Sync on Close

When the `Database` is dropped, it automatically syncs to disk:

```rust
{
    let db = Database::open("mydata.pdb")?;
    let users = db.collection("users")?;
    users.insert(doc! { "name" => "Alice" })?;
    // db is dropped here, data is synced to disk
}
```

## Best Practices

1. **Let the WAL manage itself** — don't manually delete `.pdb-wal` files
2. **Use transactions** for multi-document atomicity
3. **Handle errors** — check return values from `insert`, `update`, `delete`
4. **Backup regularly** — see [Backup & Export](/guides/backup)

## File Format

PocketDB uses a custom binary file format:

- Magic bytes: `PKDB` (0x504B4442)
- Versioned format for forward compatibility
- CRC32 checksums on pages for integrity verification
- WAL records are also checksummed

```rust
// If a checksum mismatch is detected, PocketError::PageChecksumMismatch is returned
// This indicates file corruption — restore from backup
```
