//! ACID transactions — multi-document, multi-collection atomic operations.
mod snapshot_isolation;
mod transaction;
pub use snapshot_isolation::Snapshot;
pub use transaction::Transaction;
