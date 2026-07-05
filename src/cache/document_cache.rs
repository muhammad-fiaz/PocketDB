//! Document hot cache — caches recently accessed documents.
use crate::cache::lru_cache::LruCache;
use crate::document::{Document, ObjectId};

/// Document hot cache — O(1) access to recently used documents.
pub struct DocumentCache {
    cache: LruCache<ObjectId, Document>,
}

impl DocumentCache {
    /// Creates a new document cache with the given capacity.
    pub fn new(capacity: usize) -> Self {
        DocumentCache {
            cache: LruCache::new(capacity),
        }
    }

    /// Retrieves a document by its ID, promoting it to most-recently-used.
    pub fn get(&mut self, id: &ObjectId) -> Option<Document> {
        self.cache.get(id)
    }
    /// Inserts a document into the cache, keyed by its ID.
    pub fn insert(&mut self, doc: &Document) {
        self.cache.put(*doc.id(), doc.clone());
    }
    /// Removes a document from the cache by its ID.
    pub fn remove(&mut self, id: &ObjectId) {
        self.cache.remove(id);
    }
    /// Removes all cached documents.
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    /// Returns a snapshot of the underlying LRU cache statistics.
    pub fn stats(&self) -> crate::cache::lru_cache::CacheStats {
        self.cache.stats()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PocketValue;

    #[test]
    fn test_document_cache_insert_and_get() {
        let mut cache = DocumentCache::new(10);
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("test".to_string()));
        let id = *doc.id();
        cache.insert(&doc);
        let cached = cache.get(&id);
        assert!(cached.is_some());
    }

    #[test]
    fn test_document_cache_miss() {
        let mut cache = DocumentCache::new(10);
        let id = ObjectId::new();
        assert!(cache.get(&id).is_none());
    }
}
