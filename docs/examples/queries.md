---
title: Query Examples | PocketDB
description: Practical examples showing advanced querying and filtering in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, query examples, filter query, logical and, logical or
---


# Query Examples


This guide demonstrates various query patterns using PocketDB's filter system.

## Setup

```rust
use pocketdb::{Database, doc, filter, PocketValue};
use pocketdb::query::{Filter, SortDirection};

fn main() -> pocketdb::Result<()> {
    let db = Database::open("queries_example.pdb")?;
    let products = db.collection("products")?;

    // Insert sample data
    products.insert(doc! { "name" => "Laptop", "price" => 999.99, "category" => "electronics", "stock" => 50, "tags" => ["computer", "portable"] })?;
    products.insert(doc! { "name" => "Mouse", "price" => 29.99, "category" => "electronics", "stock" => 200, "tags" => ["accessory"] })?;
    products.insert(doc! { "name" => "Book", "price" => 19.99, "category" => "books", "stock" => 100, "tags" => ["education"] })?;
    products.insert(doc! { "name" => "Desk", "price" => 299.99, "category" => "furniture", "stock" => 15, "tags" => ["office"] })?;
    products.insert(doc! { "name" => "Chair", "price" => 199.99, "category" => "furniture", "stock" => 30, "tags" => ["office", "ergonomic"] })?;

    // ... examples ...

    Ok(())
}
```

## Comparison Operators

### Equality

```rust
let results = products.find(filter! { "category" => == "electronics" })
    .run(&products.all_documents())?;
```

### Range Queries

```rust
// Products under $100
let cheap = products.find(filter! { "price" => < 100.0 })
    .run(&products.all_documents())?;

// Products between $50 and $300
let mid_range = products.find(
    Filter::and(
        filter! { "price" => >= 50.0 },
        filter! { "price" => <= 300.0 },
    )
).run(&products.all_documents())?;

// Products with more than 50 in stock
let well_stocked = products.find(filter! { "stock" => > 50 })
    .run(&products.all_documents())?;
```

### In List

```rust
let results = products.find(
    Filter::in_list("category", vec![
        PocketValue::String("electronics".to_string()),
        PocketValue::String("furniture".to_string()),
    ])
).run(&products.all_documents())?;
```

## Logical Operators

### AND (Implicit via `filter!`)

```rust
// Electronics with stock > 100
let results = products.find(
    filter! { "category" => == "electronics", "stock" => > 100 }
).run(&products.all_documents())?;
```

### OR

```rust
// Electronics or furniture
let results = products.find(
    Filter::or(
        filter! { "category" => == "electronics" },
        filter! { "category" => == "furniture" },
    )
).run(&products.all_documents())?;
```

### NOT

```rust
// Not electronics
let results = products.find(
    Filter::not(filter! { "category" => == "electronics" })
).run(&products.all_documents())?;
```

### NOR

```rust
// Neither electronics nor books
let results = products.find(
    Filter::nor(
        filter! { "category" => == "electronics" },
        filter! { "category" => == "books" },
    )
).run(&products.all_documents())?;
```

## String Operators

### Starts With

```rust
let results = products.find(
    Filter::starts_with("name", "L")
).run(&products.all_documents())?;
// Matches: "Laptop"
```

### Ends With

```rust
let results = products.find(
    Filter::ends_with("name", "e")
).run(&products.all_documents())?;
// Matches: "Laptop", "Mouse", "Book", "Desk"
```

### Contains (Substring)

```rust
let results = products.find(
    Filter::contains("name", PocketValue::String("o".to_string()))
).run(&products.all_documents())?;
// Matches: "Laptop", "Mouse", "Book", "Chair"
```

### Regex

```rust
let results = products.find(
    Filter::regex("name", r"^L.*p$")
).run(&products.all_documents())?;
// Matches: "Laptop"
```

## Element Operators

### Field Exists

```rust
// Products with a "discount" field
let discounted = products.find(
    Filter::exists("discount", true)
).run(&products.all_documents())?;

// Products without a "discount" field
let full_price = products.find(
    Filter::exists("discount", false)
).run(&products.all_documents())?;
```

## Array Operators

### Array Contains Element

```rust
// Products tagged "office"
let office = products.find(
    Filter::contains("tags", PocketValue::String("office".to_string()))
).run(&products.all_documents())?;
// Matches: "Desk", "Chair"
```

### Array Size

```rust
// Products with exactly 2 tags
let two_tags = products.find(
    Filter::size("tags", 2)
).run(&products.all_documents())?;
```

### Array Contains All

```rust
let results = products.find(
    Filter::all("tags", vec![
        PocketValue::String("office".to_string()),
        PocketValue::String("ergonomic".to_string()),
    ])
).run(&products.all_documents())?;
```

## Sorting

```rust
use pocketdb::query::SortField;

// Sort by price ascending
let results = products.find(filter::always_true())
    .sort("price", SortDirection::Asc)
    .run(&products.all_documents())?;

// Sort by price descending
let results = products.find(filter::always_true())
    .sort("price", SortDirection::Desc)
    .run(&products.all_documents())?;
```

## Pagination

```rust
// Page 1: items 1-10
let page1 = products.find(filter::always_true())
    .sort("price", SortDirection::Asc)
    .skip(0)
    .limit(10)
    .run(&products.all_documents())?;

// Page 2: items 11-20
let page2 = products.find(filter::always_true())
    .sort("price", SortDirection::Asc)
    .skip(10)
    .limit(10)
    .run(&products.all_documents())?;
```

## Complex Queries

### Electronics Under $100 OR Furniture Over $200

```rust
let results = products.find(
    Filter::or(
        Filter::and(
            filter! { "category" => == "electronics" },
            filter! { "price" => < 100.0 },
        ),
        Filter::and(
            filter! { "category" => == "furniture" },
            filter! { "price" => > 200.0 },
        ),
    )
).run(&products.all_documents())?;
```

### Active Products With Stock

```rust
let results = products.find(
    Filter::and(
        filter! { "active" => == true },
        filter! { "stock" => > 0 },
    )
).run(&products.all_documents())?;
```

## Query Plans

Check which index is used:

```rust
let plan = products.explain(&filter! { "name" => == "Laptop" });
println!("Scan: {:?}", plan.scan_type);
println!("Index: {:?}", plan.used_index);
```
