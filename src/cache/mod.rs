//! Caching layer — LRU page cache and document hot cache.
mod document_cache;
mod lru_cache;
pub use document_cache::DocumentCache;
pub use lru_cache::LruCache;
