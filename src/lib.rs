#![forbid(unsafe_code)]
#![deny(missing_docs, dead_code)]
#![allow(clippy::module_inception)]
//! # PocketDB
//!
//! A fast, embedded, single-file NoSQL document database for Rust.
//!
//! PocketDB stores all data in a single `.pdb` file. A `.pocketdb/` directory
//! is auto-created alongside it for WAL (crash recovery) — this is optional
//! and can be deleted without affecting your data.
//!
//! ## File Structure
//!
//! ```text
//! your_project/
//! ├── mydata.pdb              # Your database (single file, all data)
//! └── .pocketdb/              # Auto-created, optional (WAL for crash recovery)
//!     └── mydata.pdb-wal      # WAL file (can be deleted safely)
//! ```
//!
//! ## Quick Start
//!
//! ```no_run
//! use pocketdb::Database;
//!
//! // Opens/creates database in current directory
//! let db = Database::open("mydata.pdb").unwrap();
//!
//! // Or specify a custom path
//! let db = Database::open("/path/to/mydata.pdb").unwrap();
//!
//! let users = db.collection("users").unwrap();
//! let id = users.insert(pocketdb::Document::new()).unwrap();
//! ```

/// Hot backup and JSON export/import utilities.
pub mod backup;
/// LRU and document caching for fast repeated reads.
pub mod cache;
/// Collection CRUD, bulk writes, and aggregation.
pub mod collection;
/// Per-collection read/write lock management.
pub mod concurrency;
/// Database open, configuration, and lifecycle management.
pub mod database;
/// Document, PocketValue, and ObjectId types.
pub mod document;
/// Error types and the crate-level `Result` alias.
pub mod error;
/// B+Tree, Hash, and TTL index structures.
pub mod index;
/// Query engine — filters, updates, sorting, projections, aggregation, and joins.
pub mod query;
/// Binary codec for encoding/decoding database structures.
pub mod serialization;
/// Shared utilities — timestamps and checksums.
pub mod shared;
/// Storage engine, pager, pages, freelist, and file format.
pub mod storage;
/// ACID transactions — multi-document, multi-collection atomic operations.
pub mod transaction;
/// Write-Ahead Log for crash recovery and durability.
pub mod write_ahead_log;

pub use database::Database;
pub use document::{Document, ObjectId, PocketValue};
pub use error::{PocketError, Result};

/// Macro for creating a `Document` from field literals.
///
/// # Examples
///
/// ```
/// use pocketdb::doc;
/// let d = doc! { "name" => "Alice", "age" => 30, "active" => true };
/// ```
#[macro_export]
macro_rules! doc {
    ($($key:literal => $value:expr),* $(,)?) => {
        {
            let mut _doc = $crate::Document::new();
            $(
                _doc.set($key, $crate::PocketValue::from($value));
            )*
            _doc
        }
    };
}

/// Macro for creating a filter expression.
///
/// # Examples
///
/// ```
/// use pocketdb::filter;
/// let f = filter! { "age" => > 18, "active" => == true };
/// ```
#[macro_export]
macro_rules! filter {
    (@single $field:literal => == $value:expr) => {
        $crate::query::Filter::eq($field, $crate::PocketValue::from($value))
    };
    (@single $field:literal => != $value:expr) => {
        $crate::query::Filter::ne($field, $crate::PocketValue::from($value))
    };
    (@single $field:literal => > $value:expr) => {
        $crate::query::Filter::gt($field, $crate::PocketValue::from($value))
    };
    (@single $field:literal => >= $value:expr) => {
        $crate::query::Filter::gte($field, $crate::PocketValue::from($value))
    };
    (@single $field:literal => < $value:expr) => {
        $crate::query::Filter::lt($field, $crate::PocketValue::from($value))
    };
    (@single $field:literal => <= $value:expr) => {
        $crate::query::Filter::lte($field, $crate::PocketValue::from($value))
    };
    ($($field:literal => $op:tt $value:expr),* $(,)?) => {
        {
            let mut _filters = Vec::new();
            $(
                _filters.push(filter!(@single $field => $op $value));
            )*
            if _filters.len() == 1 {
                _filters.pop().unwrap()
            } else {
                let mut result = _filters.remove(0);
                for f in _filters {
                    result = $crate::query::Filter::and(result, f);
                }
                result
            }
        }
    };
}

/// Macro for creating an update expression.
///
/// # Examples
///
/// ```
/// use pocketdb::update;
/// let u = update! { "$set" => { "name" => "Bob" }, "$inc" => { "age" => 1 } };
/// ```
#[macro_export]
macro_rules! update {
    ($($op:literal => { $($field:literal => $value:expr),* $(,)? }),* $(,)?) => {
        {
            let mut _ops = Vec::new();
            $(
                {
                    let mut _fields = std::collections::HashMap::new();
                    $(
                        _fields.insert($field.to_string(), $crate::PocketValue::from($value));
                    )*
                    _ops.push($crate::query::UpdateOperation {
                        operator: $op.to_string(),
                        fields: _fields,
                    });
                }
            )*
            $crate::query::UpdateExpression { operations: _ops }
        }
    };
}

/// Prelude module — import everything you need with a single `use`.
pub mod prelude {
    pub use crate::collection::CollectionSchema;
    pub use crate::collection::{BulkOp, Collection};
    pub use crate::database::Database;
    pub use crate::database::DatabaseConfig;
    pub use crate::database::DatabaseStats;
    pub use crate::document::{Document, ObjectId, PocketValue};
    pub use crate::error::{PocketError, Result};
    pub use crate::index::{IndexSpec, IndexType};
    pub use crate::query::{
        AccumulatorOp, AggregationPipeline, Filter, JoinType, LookupStage, Order, Projection,
        SortDirection, SortField, UpdateExpression, UpdateOperation,
    };
    pub use crate::transaction::Transaction;
}
