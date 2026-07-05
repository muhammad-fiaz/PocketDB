---
layout: home
title: PocketDB | A Simple, Fast, High-Performance Embedded NoSQL Database
description: PocketDB is a fast, embedded, single-file NoSQL document and key-value database for Rust.
keywords: pocketdb, rust, embedded, database, nosql, document database, key-value store
---

hero:
  name: PocketDB
  text: A fast, embedded, single-file NoSQL document database for Rust
  tagline: A fast, embedded NoSQL document database built entirely from scratch in Rust
  image:
    src: /PocketDB/logo.svg
    alt: PocketDB Logo
  actions:
    - theme: brand
      text: Get Started
      link: /getting-started
    - theme: alt
      text: API Reference
      link: /api-reference/database
    - theme: alt
      text: GitHub
      link: https://github.com/muhammad-fiaz/PocketDB
features:
  - icon: 🗄️
    title: Embedded
    details: Zero-config, single-file database. Just open a file and start querying. No server, no setup.
  - icon: 🔍
    title: Rich Query Operators
    details: Full filter support with $eq, $gt, $lt, $in, $regex, logical operators, and more.
  - icon: 🔒
    title: Full ACID Transactions
    details: Multi-collection, multi-document transactions with commit and rollback support.
  - icon: 📊
    title: B+Tree, Hash & TTL Indexes
    details: Create indexes for fast lookups. B+Tree for ranges, Hash for equality, TTL for auto-expiration.
  - icon: 🛡️
    title: WAL Crash Recovery
    details: Write-Ahead Logging ensures durability. Automatic recovery on database open.
  - icon: 📈
    title: Aggregation Pipelines
    details: Full aggregation support with $match, $group, $sort, $project, $unwind, and more.
  - icon: 🔗
    title: All 4 Join Types
    details: Inner, Left Outer, Right Outer, and Full Outer joins via $lookup.
---

## Quick Example

```rust
use pocketdb::{Database, doc, filter};

fn main() -> pocketdb::Result<()> {
    let db = Database::open("mydata.pdb")?;
    let users = db.collection("users")?;

    // Insert a document
    let id = users.insert(doc! {
        "name" => "Alice",
        "age" => 30,
        "active" => true
    })?;

    // Query with filters
    let filter = filter! { "age" => > 18, "active" => == true };
    let results = users.find(filter).run(&users.all_documents())?;

    println!("Found {} users", results.len());
    Ok(())
}
```

## Install

Add to your `Cargo.toml`:

```toml
[dependencies]
pocketdb = "0.1"
```
