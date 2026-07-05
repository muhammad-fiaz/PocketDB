---
title: Aggregation Pipelines | PocketDB
description: Guide to analyzing and grouping data using aggregation pipelines in PocketDB, a fast embedded NoSQL database.
keywords: pocketdb, rust, embedded, database, aggregation pipeline, match, group, project, unwind, nosql analytics
---


# Aggregation Pipelines


PocketDB supports aggregation pipelines for data analysis and transformation.

## Basic Usage

```rust
use pocketdb::query::{AggregationPipeline, PipelineStage};
use pocketdb::query::filter::Filter;
use pocketdb::query::sort::SortField;

let results = collection.aggregate()
    .match_(Filter::gte("age", PocketValue::Int(18)))
    .sort(vec![SortField::asc("name")])
    .limit(10)
    .execute(&collection.all_documents());
```

## Pipeline Stages

### `$match` — Filter Documents

Filters documents using a `Filter` expression:

```rust
use pocketdb::query::{AggregationPipeline, PipelineStage};
use pocketdb::{filter, PocketValue};

let results = collection.aggregate()
    .match_(filter! { "age" => >= 18, "active" => == true })
    .execute(&collection.all_documents());
```

### `$sort` — Order Documents

Sort by one or more fields:

```rust
use pocketdb::query::{AggregationPipeline, SortField, SortDirection};

let results = collection.aggregate()
    .sort(vec![
        SortField::asc("name"),
        SortField::desc("age"),
    ])
    .execute(&collection.all_documents());
```

### `$limit` — Limit Results

```rust
let results = collection.aggregate()
    .limit(5)
    .execute(&collection.all_documents());
```

### `$skip` — Skip Documents

```rust
let results = collection.aggregate()
    .skip(10)
    .limit(10) // Pagination: page 2 with 10 items per page
    .execute(&collection.all_documents());
```

### `$project` — Select Fields

Control which fields appear in results:

```rust
use pocketdb::query::Projection;

// Include only specific fields
let results = collection.aggregate()
    .project(Projection::include(&["name", "email"]))
    .execute(&collection.all_documents());

// Exclude specific fields
let results = collection.aggregate()
    .project(Projection::exclude(&["password", "internal_id"]))
    .execute(&collection.all_documents());
```

### `$unwind` — Deconstruct Arrays

Creates one document per array element:

```rust
let results = collection.aggregate()
    .unwind("tags")
    .execute(&collection.all_documents());

// Input:  { "name": "Alice", "tags": ["rust", "db"] }
// Output: { "name": "Alice", "tags": "rust", "tags_index": 0 }
//         { "name": "Alice", "tags": "db", "tags_index": 1 }
```

### `$count` — Count Documents

```rust
let results = collection.aggregate()
    .count("total")
    .execute(&collection.all_documents());
// Returns: [{ "total": 42 }]
```

## Grouping

### `$group` — Group by Field

Group documents by a field and apply accumulators:

```rust
use pocketdb::query::{Accumulator, AccumulatorOp};

let results = collection.aggregate()
    .add_stage(PipelineStage::Group {
        id: Some("department".to_string()),
        accumulators: vec![
            Accumulator {
                field: "avg_age".to_string(),
                op: AccumulatorOp::Avg,
                input_field: "age".to_string(),
            },
            Accumulator {
                field: "count".to_string(),
                op: AccumulatorOp::Count,
                input_field: "age".to_string(),
            },
        ],
    })
    .execute(&collection.all_documents());
```

### Accumulator Operations

| Operation | Description |
|-----------|-------------|
| `Sum` | Sum of numeric values |
| `Avg` | Average of numeric values |
| `Min` | Minimum value |
| `Max` | Maximum value |
| `Push` | Collect values into an array |
| `First` | First value in the group |
| `Last` | Last value in the group |
| `Count` | Count of documents |

### Global Group (No ID)

Group all documents into a single result:

```rust
let results = collection.aggregate()
    .add_stage(PipelineStage::Group {
        id: None, // No grouping field = global group
        accumulators: vec![
            Accumulator {
                field: "total".to_string(),
                op: AccumulatorOp::Count,
                input_field: "_id".to_string(),
            },
        ],
    })
    .execute(&collection.all_documents());
```

## Complete Example

```rust
use pocketdb::{Database, doc, filter, PocketValue};
use pocketdb::query::{AggregationPipeline, SortField, Accumulator, AccumulatorOp, PipelineStage};

fn analyze_sales(db: &Database) -> pocketdb::Result<()> {
    let sales = db.collection("sales")?;

    // Insert sample data
    sales.insert(doc! { "region" => "US", "product" => "A", "amount" => 100 })?;
    sales.insert(doc! { "region" => "US", "product" => "B", "amount" => 200 })?;
    sales.insert(doc! { "region" => "EU", "product" => "A", "amount" => 150 })?;
    sales.insert(doc! { "region" => "EU", "product" => "B", "amount" => 250 })?;

    // Group by region, sum amounts, sort by total descending
    let results = sales.aggregate()
        .add_stage(PipelineStage::Group {
            id: Some("region".to_string()),
            accumulators: vec![
                Accumulator {
                    field: "total_sales".to_string(),
                    op: AccumulatorOp::Sum,
                    input_field: "amount".to_string(),
                },
                Accumulator {
                    field: "deal_count".to_string(),
                    op: AccumulatorOp::Count,
                    input_field: "amount".to_string(),
                },
            ],
        })
        .sort(vec![SortField::desc("total_sales")])
        .execute(&sales.all_documents());

    for doc in &results {
        println!("{}", doc);
    }

    Ok(())
}
```

## Chaining Stages

Pipeline stages are executed in order — each stage's output becomes the next stage's input:

```rust
let results = collection.aggregate()
    .match_(filter! { "status" => == "active" })  // 1. Filter
    .unwind("tags")                                // 2. Unwind arrays
    .add_stage(PipelineStage::Group {              // 3. Group
        id: Some("tags".to_string()),
        accumulators: vec![
            Accumulator {
                field: "count".to_string(),
                op: AccumulatorOp::Count,
                input_field: "tags".to_string(),
            },
        ],
    })
    .sort(vec![SortField::desc("count")])          // 4. Sort
    .limit(10)                                      // 5. Limit
    .execute(&collection.all_documents());
```
