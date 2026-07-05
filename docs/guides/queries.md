---
title: Queries & Filters | PocketDB
description: Comprehensive guide to querying and filtering documents in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, queries, filters, logical operators, regex, comparison operators
---


# Queries & Filters


PocketDB provides a comprehensive set of filter operators for querying documents.

## Basic Comparison Operators

### Equality

```rust
use pocketdb::{filter, PocketValue};

// Exact match
let f = filter! { "name" => == "Alice" };

// Programmatic construction
let f = PocketDB::query::Filter::eq("name", PocketValue::String("Alice".to_string()));
```

### Inequality

```rust
let f = filter! { "status" => != "inactive" };
```

### Greater Than / Less Than

```rust
let f = filter! { "age" => > 18 };        // Greater than
let f = filter! { "age" => >= 18 };       // Greater than or equal
let f = filter! { "price" => < 100.0 };   // Less than
let f = filter! { "price" => <= 100.0 };  // Less than or equal
```

### Range Queries

Combine operators for range queries:

```rust
use pocketdb::{filter, PocketValue};

let f = Filter::and(
    filter! { "age" => >= 18 },
    filter! { "age" => <= 65 },
);
```

## List Operators

### `$in` — Match Any Value in List

```rust
use pocketdb::{filter, PocketValue};

let f = filter! { "color" => == "red" };

// Or programmatically:
let f = Filter::in_list("color", vec![
    PocketValue::String("red".to_string()),
    PocketValue::String("blue".to_string()),
    PocketValue::String("green".to_string()),
]);
```

### `$nin` — Match None of the Values

```rust
let f = Filter::nin("status", vec![
    PocketValue::String("banned".to_string()),
    PocketValue::String("deleted".to_string()),
]);
```

## Logical Operators

### `$and` — Both Conditions Must Match

```rust
use pocketdb::{filter, PocketValue};

// Using filter! macro (implicit AND)
let f = filter! { "age" => > 18, "active" => == true };

// Explicit AND
let f = Filter::and(
    filter! { "age" => > 18 },
    filter! { "active" => == true },
);
```

### `$or` — At Least One Condition Must Match

```rust
let f = Filter::or(
    filter! { "role" => == "admin" },
    filter! { "role" => == "superadmin" },
);
```

### `$not` — Negate a Condition

```rust
let f = Filter::not(filter! { "status" => == "banned" });
```

### `$nor` — Neither Condition Matches

```rust
let f = Filter::nor(
    filter! { "status" => == "banned" },
    filter! { "status" => == "deleted" },
);
```

## Element Operators

### `$exists` — Check Field Existence

```rust
let f = Filter::exists("email", true);   // Field must exist
let f = Filter::exists("phone", false);  // Field must NOT exist
```

### `$typeIs` — Check Field Type

```rust
let f = Filter::type_is("age", "int");
```

## String Operators

### `$regex` — Regular Expression Match

```rust
let f = Filter::regex("email", r"^alice@.*\.com$");
```

### `$startsWith`

```rust
let f = Filter::starts_with("name", "Al");
```

### `$endsWith`

```rust
let f = Filter::ends_with("email", "@example.com");
```

### `$contains` — Substring Match

```rust
let f = Filter::contains("bio", PocketValue::String("Rust".to_string()));
```

## Array Operators

### `$all` — Array Contains All Values

```rust
use pocketdb::{filter, PocketValue};

let f = Filter::all("tags", vec![
    PocketValue::String("rust".to_string()),
    PocketValue::String("database".to_string()),
]);
```

### `$size` — Array Length

```rust
let f = Filter::size("tags", 3);
```

### `$contains` — Array Contains Element

```rust
let f = Filter::contains("tags", PocketValue::String("rust".to_string()));
```

## Always-True Filter

Match all documents:

```rust
let f = Filter::always_true();
```

## Query Builder

The `find` method returns a `QueryBuilder` for fluent query construction:

```rust
use pocketdb::{filter, PocketValue};
use pocketdb::query::{SortDirection, Projection};

let results = users
    .find(filter! { "age" => > 18 })
    .sort("age", SortDirection::Asc)
    .skip(10)
    .limit(20)
    .project(Projection::include(&["name", "email"]))
    .run(&users.all_documents())?;
```

### Sort

```rust
use pocketdb::query::{SortField, SortDirection};

// Single field sort
let f = filter! { "age" => > 0 };
let results = users.find(f)
    .sort("age", SortDirection::Asc)
    .run(&users.all_documents())?;
```

### Skip & Limit

```rust
// Pagination: page 2, 10 items per page
let results = users
    .find(Filter::always_true())
    .skip(10)
    .limit(10)
    .run(&users.all_documents())?;
```

### Projection

```rust
use pocketdb::query::Projection;

// Include only specific fields
let proj = Projection::include(&["name", "email"]);

// Exclude specific fields
let proj = Projection::exclude(&["password", "internal_id"]);
```

## Combining Filters

Filters are composable — build complex queries by combining simpler ones:

```rust
use pocketdb::query::Filter;

// Complex query: active users who are either admins or over 25
let f = Filter::and(
    Filter::eq("active", PocketValue::Bool(true)),
    Filter::or(
        Filter::eq("role", PocketValue::String("admin".to_string())),
        Filter::gt("age", PocketValue::Int(25)),
    ),
);
```

## Query Plans

Use `explain` to see which index a query will use:

```rust
use pocketdb::filter;

let plan = users.explain(&filter! { "email" => == "alice@example.com" });
println!("Scan: {:?}", plan.scan_type);       // IndexLookup or FullScan
println!("Index: {:?}", plan.used_index);     // Some("email_idx") or None
println!("Examined: {}", plan.examined);       // Documents examined
```
