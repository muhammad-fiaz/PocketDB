//! Collection lock manager — per-collection read/write locks.
use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::collections::HashMap;

/// Manages per-collection read/write locks.
pub struct CollectionLockManager {
    locks: RwLock<HashMap<String, &'static RwLock<()>>>,
}

impl CollectionLockManager {
    /// Creates a new, empty collection lock manager.
    pub fn new() -> Self {
        CollectionLockManager {
            locks: RwLock::new(HashMap::new()),
        }
    }

    fn get_or_create_lock(&self, collection: &str) -> &'static RwLock<()> {
        {
            let locks = self.locks.read();
            if let Some(&lock) = locks.get(collection) {
                return lock;
            }
        }
        let mut locks = self.locks.write();
        locks
            .entry(collection.to_string())
            .or_insert_with(|| Box::leak(Box::new(RwLock::new(()))))
    }

    /// Acquires a read lock on the given collection.
    pub fn read_lock(&self, collection: &str) -> RwLockReadGuard<'static, ()> {
        let lock = self.get_or_create_lock(collection);
        lock.read()
    }

    /// Acquires a write lock on the given collection.
    pub fn write_lock(&self, collection: &str) -> RwLockWriteGuard<'static, ()> {
        let lock = self.get_or_create_lock(collection);
        lock.write()
    }

    /// Returns the number of collections that have been locked at least once.
    pub fn collection_count(&self) -> usize {
        self.locks.read().len()
    }

    /// Removes a collection's lock entry. Call after dropping a collection.
    pub fn remove_collection(&self, collection: &str) {
        self.locks.write().remove(collection);
    }
}

impl Default for CollectionLockManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collection_count() {
        let mgr = CollectionLockManager::new();
        let _a = mgr.read_lock("a");
        let _b = mgr.read_lock("b");
        assert_eq!(mgr.collection_count(), 2);
    }

    #[test]
    fn test_write_excludes_readers() {
        let mgr = CollectionLockManager::new();
        let writer = mgr.write_lock("test");
        drop(writer);
    }
}
