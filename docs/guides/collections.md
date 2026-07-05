---
title: Collections | PocketDB
description: Guide to managing document collections in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, collections, schemas, validation, document group
---


# Collections


A collection is a group of documents with a name. Collections are created lazily when you first request them.

## Getting a Collection

```rust
use pocketdb::Database;

let db = Database::open("data.pdb")?;

// Get or create a collection
let users = db.collection("users")?;

// Collections are automatically created when first accessed
let orders = db.collection("orders")?;
```

## Inserting Documents

### Single Insert

```rust
use pocketdb::doc;

let id = users.insert(doc! {
    "name" => "Alice",
    "age" => 30
})?;

println!("Inserted with ID: {}", id);
```

### Bulk Insert

```rust
use pocketdb::doc;

let docs = vec![
    doc! { "name" => "Alice", "age" => 30 },
    doc! { "name" => "Bob", "age" => 25 },
    doc! { "name" => "Charlie", "age" => 35 },
];

let ids = users.insert_many(docs)?;
println!("Inserted {} documents", ids.len());
```

## Querying Documents

### Find One

```rust
use pocketdb::{filter, PocketValue};

let user = users.find_one(&filter! { "name" => == "Alice" });

match user {
    Some(doc) => println!("Found: {}", doc),
    None => println!("Not found"),
}
```

### Find All

```rust
use pocketdb::filter;

let results = users.find(filter! { "age" => > 25 })
    .run(&users.all_documents())?;

for doc in &results {
    println!("{}", doc);
}
```

### Count Documents

```rust
use pocketdb::filter;

let count = users.count(&filter! { "age" => > 25 })?;
println!("Users over 25: {}", count);
```

### Distinct Values

```rust
use pocketdb::filter;

let colors = products.distinct("color", &filter::always_true())?;
for color in &colors {
    println!("Color: {}", color);
}
```

## Updating Documents

### Update One

```rust
use pocketdb::{filter, PocketValue};
use pocketdb::query::UpdateExpression;

let updated = users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().set("age", PocketValue::Int(31)),
)?;

println!("Updated: {}", updated);
```

### Update Many

```rust
let count = users.update_many(
    &filter! { "active" => == true },
    &UpdateExpression::new().set("verified", PocketValue::Bool(true)),
)?;

println!("Updated {} documents", count);
```

## Replacing Documents

```rust
use pocketdb::{filter, doc};

let replaced = users.replace_one(
    &filter! { "name" => == "Alice" },
    &doc! { "name" => "Alice", "age" => 31, "email" => "alice@new.com" },
)?;
```

## Upsert

Update if a match exists, otherwise insert:

```rust
use pocketdb::{filter, doc};

let id = users.upsert(
    &filter! { "email" => == "alice@example.com" },
    &doc! { "name" => "Alice", "email" => "alice@example.com", "age" => 30 },
)?;
```

## Deleting Documents

### Delete One

```rust
let deleted = users.delete_one(&filter! { "name" => == "Alice" })?;
```

### Delete Many

```rust
let count = users.delete_many(&filter! { "active" => == false })?;
println!("Deleted {} inactive users", count);
```

## Bulk Write Operations

Execute multiple operations atomically:

```rust
use pocketdb::collection::BulkOp;
use pocketdb::{filter, doc, PocketValue};
use pocketdb::query::UpdateExpression;

let ops = vec![
    BulkOp::Insert(doc! { "name" => "Dave", "age" => 28 }),
    BulkOp::UpdateOne(
        filter! { "name" => == "Alice" },
        UpdateExpression::new().inc("age", PocketValue::Int(1)),
    ),
    BulkOp::DeleteMany(filter! { "active" => == false }),
];

let affected = users.bulk_write(ops)?;
```

## Indexes

```rust
use pocketdb::index::IndexSpec;

// Create a B+Tree index on the "email" field
users.create_index(IndexSpec::single("email").unique(true))?;

// Create a hash index
users.create_index(IndexSpec::single("username").hash())?;

// List indexes
let indexes = users.list_indexes();

// Drop an index
users.drop_index("email_idx")?;
```

See [Indexes Guide](/guides/indexes) for more details.

## Query Plans

Use `explain` to see which index a query uses:

```rust
use pocketdb::{filter, PocketValue};

let plan = users.explain(&filter! { "email" => == "alice@example.com" });
println!("Scan type: {:?}", plan.scan_type);
println!("Used index: {:?}", plan.used_index);
```

## Collection Info

```rust
// Collection name
println!("Name: {}", users.name());

// Document count
println!("Count: {}", users.len());

// Check if empty
if users.is_empty() {
    println!("No documents yet");
}
```

## Listing and Dropping Collections

```rust
// List all collection names
let names = db.list_collections();
for name in &names {
    println!("Collection: {}", name);
}

// Drop a collection
db.drop_collection("old_collection")?;
```
