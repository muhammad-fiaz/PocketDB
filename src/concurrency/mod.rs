//! Concurrency control — collection-level locking for multi-reader/single-writer.
mod collection_lock_manager;
pub use collection_lock_manager::CollectionLockManager;
