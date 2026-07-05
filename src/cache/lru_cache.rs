//! Generic LRU (Least Recently Used) cache.
use std::collections::HashMap;
use std::hash::Hash;

/// An LRU cache that evicts the least recently used entry when capacity is reached.
pub struct LruCache<K, V> {
    capacity: usize,
    entries: Vec<(K, V)>,
    index: HashMap<K, usize>,
    hits: u64,
    misses: u64,
}

impl<K: Eq + Hash + Clone, V: Clone> LruCache<K, V> {
    /// Creates a new LRU cache with the given capacity.
    pub fn new(capacity: usize) -> Self {
        LruCache {
            capacity,
            entries: Vec::with_capacity(capacity),
            index: HashMap::with_capacity(capacity),
            hits: 0,
            misses: 0,
        }
    }

    /// Retrieves a value by key, promoting it to most-recently-used.
    ///
    /// Returns `None` if the key is not in the cache.
    pub fn get(&mut self, key: &K) -> Option<V> {
        if let Some(&pos) = self.index.get(key) {
            self.hits += 1;
            let entry = self.entries.remove(pos);
            self.reindex_from(pos);
            let val = entry.1.clone();
            self.index.insert(key.clone(), self.entries.len());
            self.entries.push((key.clone(), val.clone()));
            Some(val)
        } else {
            self.misses += 1;
            None
        }
    }

    /// Inserts a key-value pair, evicting the least recently used entry if at capacity.
    pub fn put(&mut self, key: K, value: V) {
        if let Some(&pos) = self.index.get(&key) {
            self.entries.remove(pos);
            self.reindex_from(pos);
        } else if self.entries.len() >= self.capacity && self.capacity > 0 {
            let (evicted_key, _) = self.entries.remove(0);
            self.index.remove(&evicted_key);
            self.reindex_from(0);
        }
        self.index.insert(key.clone(), self.entries.len());
        self.entries.push((key, value));
    }

    /// Removes a key-value pair from the cache, returning the value if it existed.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(pos) = self.index.remove(key) {
            let (_, val) = self.entries.remove(pos);
            self.reindex_from(pos);
            Some(val)
        } else {
            None
        }
    }

    /// Returns the number of entries currently in the cache.
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// Returns `true` if the cache contains no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the cache hit rate as a value between 0.0 and 1.0.
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }

    /// Returns a snapshot of the cache statistics.
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            capacity: self.capacity,
            size: self.entries.len(),
            hits: self.hits,
            misses: self.misses,
            hit_rate: self.hit_rate(),
        }
    }

    /// Removes all entries and resets hit/miss counters.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
        self.hits = 0;
        self.misses = 0;
    }

    fn reindex_from(&mut self, start: usize) {
        for i in start..self.entries.len() {
            self.index.insert(self.entries[i].0.clone(), i);
        }
    }
}

/// Cache statistics.
#[derive(Debug, Clone)]
pub struct CacheStats {
    /// Maximum number of entries the cache can hold.
    pub capacity: usize,
    /// Current number of entries in the cache.
    pub size: usize,
    /// Total number of cache hits.
    pub hits: u64,
    /// Total number of cache misses.
    pub misses: u64,
    /// Hit rate as a value between 0.0 and 1.0.
    pub hit_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lru_put_and_get() {
        let mut cache = LruCache::new(3);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("c", 3);
        assert_eq!(cache.get(&"a"), Some(1));
        assert_eq!(cache.get(&"b"), Some(2));
    }

    #[test]
    fn test_lru_eviction() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.put("c", 3);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(2));
    }

    #[test]
    fn test_lru_promotes_on_get() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        cache.get(&"a");
        cache.put("c", 3);
        assert_eq!(cache.get(&"a"), Some(1));
        assert_eq!(cache.get(&"b"), None);
    }

    #[test]
    fn test_lru_update_existing() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("a", 2);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get(&"a"), Some(2));
    }
}
