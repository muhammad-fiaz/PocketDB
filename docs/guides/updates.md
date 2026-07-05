---
title: Update Operators | PocketDB
description: Guide to modifying documents using update operators in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, update expression, set, unset, inc, push, document update
---


# Update Operators


Update operators modify documents in place. PocketDB provides a rich set of update operators via the `UpdateExpression` builder.

## Creating Update Expressions

```rust
use pocketdb::query::UpdateExpression;
use pocketdb::PocketValue;

// Builder pattern
let update = UpdateExpression::new()
    .set("name", PocketValue::String("Bob".to_string()))
    .inc("age", PocketValue::Int(1));
```

### Using the `update!` Macro

```rust
use pocketdb::update;

let u = update! {
    "$set" => { "name" => "Bob" },
    "$inc" => { "age" => 1 }
};
```

## `$set` — Set Field Value

Sets the value of a field. Creates the field if it doesn't exist.

```rust
use pocketdb::{filter, PocketValue};
use pocketdb::query::UpdateExpression;

users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new()
        .set("name", PocketValue::String("Alice Smith".to_string()))
        .set("email", PocketValue::String("alice@example.com".to_string())),
)?;
```

## `$unset` — Remove a Field

Removes a field from the document.

```rust
users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().unset("temp_field"),
)?;
```

## `$inc` — Increment a Numeric Field

Atomically increments a numeric field by the given amount.

```rust
// Increment age by 1
users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().inc("age", PocketValue::Int(1)),
)?;

// Decrement stock by 5
products.update_one(
    &filter! { "sku" => == "WIDGET-001" },
    &UpdateExpression::new().inc("stock", PocketValue::Int(-5)),
)?;

// Increment a float field
users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().inc("score", PocketValue::Float(10.5)),
)?;
```

## `$push` — Append to Array

Appends a value to an array field.

```rust
users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().push("tags", PocketValue::String("premium".to_string())),
)?;
```

If the field doesn't exist, it creates a new array with the value.

## `$pop` — Remove Last Array Element

Removes the last element from an array field.

```rust
users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new().unset("recent_actions"), // Using $pop via operations
)?;
```

## Additional Operators

### `$mul` — Multiply Field Value

```rust
use pocketdb::query::{UpdateExpression, UpdateOperation};
use std::collections::HashMap;

let mut fields = HashMap::new();
fields.insert("price".to_string(), PocketValue::Float(1.1)); // 10% increase
let update = UpdateExpression {
    operations: vec![UpdateOperation {
        operator: "$mul".to_string(),
        fields,
    }],
};
```

### `$rename` — Rename a Field

```rust
let mut fields = HashMap::new();
fields.insert("old_name".to_string(), PocketValue::String("new_name".to_string()));
let update = UpdateExpression {
    operations: vec![UpdateOperation {
        operator: "$rename".to_string(),
        fields,
    }],
};
```

### `$min` / `$max` — Set if Less/Greater

Only updates if the new value is less than (`$min`) or greater than (`$max`) the current value:

```rust
// Only update score if 90 is less than current value
let mut fields = HashMap::new();
fields.insert("score".to_string(), PocketValue::Int(90));
let update = UpdateExpression {
    operations: vec![UpdateOperation {
        operator: "$min".to_string(),
        fields,
    }],
};
```

### `$addToSet` — Add to Array if Not Present

```rust
// Only adds "rust" if not already in the array
let mut fields = HashMap::new();
fields.insert("tags".to_string(), PocketValue::String("rust".to_string()));
let update = UpdateExpression {
    operations: vec![UpdateOperation {
        operator: "$addToSet".to_string(),
        fields,
    }],
};
```

### `$pull` — Remove Matching Array Elements

```rust
// Remove all instances of "spam" from tags
let mut fields = HashMap::new();
fields.insert("tags".to_string(), PocketValue::String("spam".to_string()));
let update = UpdateExpression {
    operations: vec![UpdateOperation {
        operator: "$pull".to_string(),
        fields,
    }],
};
```

## Combining Multiple Operators

Chain multiple operators in a single update:

```rust
use pocketdb::{filter, PocketValue};
use pocketdb::query::UpdateExpression;

users.update_one(
    &filter! { "name" => == "Alice" },
    &UpdateExpression::new()
        .set("email", PocketValue::String("alice@new.com".to_string()))
        .inc("age", PocketValue::Int(1))
        .push("tags", PocketValue::String("birthday".to_string())),
)?;
```

## Update Many

Apply the same update to all matching documents:

```rust
// Give all active users a "verified" field
users.update_many(
    &filter! { "active" => == true },
    &UpdateExpression::new().set("verified", PocketValue::Bool(true)),
)?;
```
