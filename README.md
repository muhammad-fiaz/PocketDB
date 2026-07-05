<div align="center">

# PocketDB

<a href="https://muhammad-fiaz.github.io/PocketDB/"><img src="https://img.shields.io/badge/docs-muhammad--fiaz.github.io-blue" alt="Documentation"></a>
<a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2024_Edition-orange.svg" alt="Rust Version"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB"><img src="https://img.shields.io/github/stars/muhammad-fiaz/PocketDB" alt="GitHub stars"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB/issues"><img src="https://img.shields.io/github/issues/muhammad-fiaz/PocketDB" alt="GitHub issues"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB/pulls"><img src="https://img.shields.io/github/issues-pr/muhammad-fiaz/PocketDB" alt="GitHub pull requests"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB"><img src="https://img.shields.io/github/last-commit/muhammad-fiaz/PocketDB" alt="GitHub last commit"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB"><img src="https://img.shields.io/github/license/muhammad-fiaz/PocketDB" alt="License"></a>
<a href="https://github.com/muhammad-fiaz/PocketDB/actions/workflows/ci.yml"><img src="https://github.com/muhammad-fiaz/PocketDB/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
<img src="https://img.shields.io/badge/platforms-linux%20%7C%20windows%20%7C%20macos-blue" alt="Supported Platforms">
<a href="https://github.com/muhammad-fiaz/PocketDB/releases/latest"><img src="https://img.shields.io/github/v/release/muhammad-fiaz/PocketDB?label=Latest%20Release&style=flat-square" alt="Latest Release"></a>
<a href="https://crates.io/crates/pocketdb"><img src="https://img.shields.io/crates/v/pocketdb.svg" alt="Crates.io"></a>
<a href="https://docs.rs/pocketdb"><img src="https://docs.rs/pocketdb/badge.svg" alt="docs.rs"></a>
<a href="https://pay.muhammadfiaz.com"><img src="https://img.shields.io/badge/Sponsor-pay.muhammadfiaz.com-ff69b4?style=flat&logo=heart" alt="Sponsor"></a>
<a href="https://github.com/sponsors/muhammad-fiaz"><img src="https://img.shields.io/badge/Sponsor-💖-pink?style=social&logo=github" alt="GitHub Sponsors"></a>

<p><em>A fast, embedded, single-file NoSQL document database for Rust built entirely from scratch.</em></p>

<b><a href="https://muhammad-fiaz.github.io/PocketDB/">Documentation</a> |
<a href="https://muhammad-fiaz.github.io/PocketDB/api-reference/database">API Reference</a> |
<a href="CONTRIBUTING.md">Contributing</a></b>

</div>

A Rust-powered, embedded NoSQL document database with a single-file storage model, ACID transactions, B+Tree/Hash/TTL indexes, WAL durability, and a rich aggregation pipeline. Built entirely from scratch with zero external database dependencies.

**If you love `PocketDB`, make sure to give it a star!**

> [!NOTE]
> This project is still in active development. APIs and features may change before the first stable release.

---

<details>
<summary><strong>Table of Contents</strong> (click to expand)</summary>

- [Prerequisites & Supported Platforms](#prerequisites--supported-platforms)
- [Features of PocketDB](#features-of-pocketdb)
- [Installation](#installation)
- [Library Usage](#library-usage)
- [Examples](#examples)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [Security](#security)
- [License](#license)

</details>

---

<details>
<summary><strong>Features of PocketDB</strong> (click to expand)</summary>

| Feature | Description |
|---------|-------------|
| **Embedded & Zero-Config** | Single `.pdb` file, no server, no configuration — just open and go. |
| **ACID Transactions** | Multi-collection atomic operations with commit and rollback. |
| **B+Tree Index** | Sorted range queries with O(log n) lookups. |
| **Hash Index** | O(1) equality lookups for high-performance key-value access. |
| **TTL Index** | Automatic document expiration for session/cache data. |
| **Rich Query Operators** | `$eq`, `$gt`, `$lt`, `$in`, `$regex`, `$and`, `$or`, `$exists`, and more. |
| **Update Operators** | `$set`, `$unset`, `$inc`, `$mul`, `$push`, `$pull`, `$addToSet`, `$min`, `$max`, and more. |
| **Aggregation Pipeline** | `$match`, `$group`, `$sort`, `$limit`, `$skip`, `$project`, `$unwind`, `$count`, `$lookup`, `$sample`. |
| **4 Join Types** | Inner, Left Outer, Right Outer, and Full Outer relationship lookups. |
| **WAL Crash Recovery** | Write-Ahead Log for durability and power-failure safety. |
| **Hot Backup & JSON Export** | Backup without downtime, export/import to JSON. |
| **LRU Document Cache** | Fast repeated reads with automatic cache invalidation. |
| **Per-Collection Locking** | Concurrent reads, exclusive writes for thread safety. |
| **Schema Validation** | Optional field-level validation on insert. |
| **Query Explain Plans** | See whether your query uses an index or full scan. |
| **Zero Unsafe Code** | `#![forbid(unsafe_code)]` — memory-safe by design. |

</details>

---

<details>
<summary><strong>Prerequisites & Supported Platforms</strong> (click to expand)</summary>

## Prerequisites

Before installing PocketDB, ensure you have:

- **Rust**: v1.85.0+ (Rust 2024 Edition). Install via [rustup](https://rustup.rs/):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **Cargo**: Comes bundled with Rust. Verify with `cargo --version`.

## Supported Platforms

PocketDB supports all major platforms:
- **Windows 10+ / 11+**
- **Linux**
- **macOS**

</details>

---

## Installation

### From crates.io

```bash
cargo add pocketdb
```

Or add to your `Cargo.toml`:

```toml
[dependencies]
pocketdb = "0.1"
```

### From GitHub (latest development)

```bash
cargo add pocketdb --git https://github.com/muhammad-fiaz/PocketDB
```

### Build from Source

```bash
git clone https://github.com/muhammad-fiaz/PocketDB.git
cd PocketDB
cargo build --release
```

---

## Library Usage

```rust
use pocketdb::{Database, doc, Filter, PocketValue, UpdateExpression};

fn main() {
    let db = Database::open("mydata.pdb").unwrap();
    let users = db.collection("users").unwrap();

    // Insert
    users.insert(doc! {
        "name" => "Alice",
        "age" => 30,
        "email" => "alice@example.com"
    }).unwrap();

    // Find
    let user = users.find_one(&Filter::eq("name", PocketValue::String("Alice".into()))).unwrap();

    // Update
    users.update_one(
        &Filter::eq("name", PocketValue::String("Alice".into())),
        &UpdateExpression::new().set("age", PocketValue::Int(31)),
    ).unwrap();

    // Delete
    users.delete_one(&Filter::eq("name", PocketValue::String("Alice".into()))).unwrap();

    // Transaction
    let mut tx = db.begin_transaction().unwrap();
    {
        let col = tx.collection("users").unwrap();
        col.insert(doc! { "name" => "Bob", "age" => 25 }).unwrap();
    }
    tx.commit().unwrap();
}
```

### File Structure

```text
your_project/
├── mydata.pdb              # Database (single file, all data lives here)
└── .pocketdb/              # Auto-created, optional (WAL for crash recovery)
    └── mydata.pdb-wal      # WAL file (can be deleted safely)
```

---

## Indexes

```rust
use pocketdb::{IndexSpec, doc};

let col = db.collection("users").unwrap();

// B+Tree index (sorted, range queries)
col.create_index(IndexSpec::single("email")).unwrap();

// Unique index
col.create_index(IndexSpec::single("email").unique(true)).unwrap();

// Hash index (O(1) equality)
col.create_index(IndexSpec::single("username").hash()).unwrap();

// TTL index (auto-expire after 1 hour)
col.create_index(IndexSpec::single("session_token").ttl(3_600_000)).unwrap();

// Compound index
col.create_index(IndexSpec::compound(&["country", "city"])).unwrap();
```

---

## Query Examples

```rust
use pocketdb::{Filter, PocketValue};

// Equality
col.find_one(&Filter::eq("status", PocketValue::String("active".into())));

// Range
col.find_one(&Filter::and(
    Filter::gte("age", PocketValue::Int(18)),
    Filter::lte("age", PocketValue::Int(65)),
));

// In-list
col.find_one(&Filter::in_list("color",
    vec![PocketValue::String("red".into()), PocketValue::String("blue".into())]
));

// Exists
col.find_one(&Filter::exists("email", true));

// String operators
col.find_one(&Filter::starts_with("name", "Al"));
col.find_one(&Filter::contains("bio", PocketValue::String("Rust".into())));
```

---

## Aggregation Pipeline

```rust
use pocketdb::AggregationPipeline;

let result = AggregationPipeline::new()
    .match_stage(Filter::gte("age", PocketValue::Int(18)))
    .group_stage("department", None, None)
    .sort_stage("count", SortDirection::Desc)
    .limit_stage(10)
    .execute(&col);
```

---

## Examples

Run any example to see PocketDB in action:

```bash
cargo run --example basic_crud
cargo run --example aggregation_pipeline
cargo run --example acid_transactions
cargo run --example index_usage
cargo run --example inner_join_example
cargo run --example hot_backup_restore
```

See the [examples](examples/) directory for all available examples.

---

## Documentation

Full documentation is available at [muhammad-fiaz.github.io/PocketDB](https://muhammad-fiaz.github.io/PocketDB).

- [Getting Started](https://muhammad-fiaz.github.io/PocketDB/getting-started)
- [API Reference](https://muhammad-fiaz.github.io/PocketDB/api-reference/database)
- [Guides](https://muhammad-fiaz.github.io/PocketDB/guides/documents)
- [Examples](https://muhammad-fiaz.github.io/PocketDB/examples/basic)

---

## Benchmarks

Run the benchmarks:

```bash
cargo bench
```

---

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

---

## Security

For reporting security vulnerabilities, please see [SECURITY.md](SECURITY.md).

---

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.
