//! Collection — the primary container for documents with CRUD operations.
mod collection;
mod collection_schema;
pub use collection::{BulkOp, Collection};
pub use collection_schema::CollectionSchema;
