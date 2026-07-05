//! Index structures — B+Tree, Hash, and TTL indexes for fast lookups.
mod btree_index;
mod hash_index;
mod index_manager;
mod ttl_index;
pub use btree_index::BTreeIndex;
pub use hash_index::HashIndex;
pub use index_manager::{IndexManager, IndexSpec, IndexType};
pub use ttl_index::TtlIndex;

/// A single entry in an index.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IndexEntry {
    /// The indexed key value.
    pub key: crate::document::PocketValue,
    /// The identifier of the document associated with this key.
    pub document_id: crate::document::ObjectId,
}
