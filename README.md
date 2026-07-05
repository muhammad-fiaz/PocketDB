# PocketDB

[![Crates.io](https://img.shields.io/crates/v/pocketdb.svg)](https://crates.io/crates/pocketdb)
[![docs.rs](https://docs.rs/pocketdb/badge.svg)](https://docs.rs/pocketdb)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![CI](https://github.com/muhammad-fiaz/PocketDB/actions/workflows/ci.yml/badge.svg)](https://github.com/muhammad-fiaz/PocketDB/actions)

A fast, embedded, single-file NoSQL document database for Rust built entirely from scratch with zero dependencies on external database engines.

## Features

- **Embedded & Zero-Config** — single file, no server, open and go
- **Rich Query Operators** — `$eq`, `$gt`, `$in`, `$regex`, `$and`, `$or`, and more
- **ACID Transactions** — multi-collection atomic operations with commit and rollback
- **B+Tree Index** — sorted range queries with O(log n) lookups
- **Hash Index** — O(1) equality lookups
- **TTL Index** — automatic document expiration
- **WAL Crash Recovery** — Write-Ahead Log for durability and power-failure safety
- **Aggregation Pipeline** — `$match`, `$group`, `$sort`, `$limit`, `$skip`, `$project`, `$unwind`, `$count`
- **4 Join Types** — Inner, Left Outer, Right Outer, and Full Outer relationship lookups
- **Query Explain Plans** — see whether your query uses an index or full scan
- **Hot Backup & JSON Export/Import** — backup without downtime, export to JSON
- **LRU Document Cache** — fast repeated reads
- **Per-Collection Locking** — concurrent reads, exclusive writes

## Quick Start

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

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
pocketdb = "0.1"
```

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

## Benchmarks

Run the benchmarks:

```bash
cargo bench
```

## Documentation

Full documentation is available at [muhammad-fiaz.github.io/PocketDB](https://muhammad-fiaz.github.io/PocketDB).

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## Author

**Muhammad Fiaz** — [contact@muhammadfiaz.com](mailto:contact@muhammadfiaz.com) — [github.com/muhammad-fiaz](https://github.com/muhammad-fiaz)
