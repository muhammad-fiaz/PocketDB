//! Hash index — O(1) average-case equality lookups.
use crate::document::{ObjectId, PocketValue};
use crate::error::Result;
use crate::index::IndexEntry;
use std::collections::HashMap;

/// Hash index for O(1) equality lookups.
pub struct HashIndex {
    /// Name of this index.
    pub name: String,
    /// Field this index is built on.
    pub field: String,
    /// Whether this index enforces uniqueness.
    pub unique: bool,
    entries: HashMap<PocketValue, Vec<ObjectId>>,
}

impl HashIndex {
    /// Creates a new hash index with the given name, field, and uniqueness flag.
    pub fn new(name: &str, field: &str, unique: bool) -> Self {
        HashIndex {
            name: name.to_string(),
            field: field.to_string(),
            unique,
            entries: HashMap::new(),
        }
    }

    /// Inserts a key-document pair into the index.
    ///
    /// Returns an error if the index is unique and the key already exists.
    pub fn insert(&mut self, key: PocketValue, doc_id: ObjectId) -> Result<()> {
        if self.unique
            && let Some(existing) = self.entries.get(&key)
            && !existing.is_empty()
        {
            return Err(crate::error::PocketError::DuplicateKey {
                index: self.name.clone(),
                document: doc_id.to_hex(),
            });
        }
        self.entries.entry(key).or_default().push(doc_id);
        Ok(())
    }

    /// Removes a document ID from the given key.
    ///
    /// If the key has no remaining document IDs after removal, the key is deleted.
    pub fn remove(&mut self, key: &PocketValue, doc_id: &ObjectId) -> Result<()> {
        if let Some(ids) = self.entries.get_mut(key) {
            ids.retain(|id| id != doc_id);
            if ids.is_empty() {
                self.entries.remove(key);
            }
        }
        Ok(())
    }

    /// Looks up all document IDs matching the given key.
    pub fn lookup(&self, key: &PocketValue) -> Vec<ObjectId> {
        self.entries.get(key).cloned().unwrap_or_default()
    }

    /// Returns all entries in the index.
    pub fn all_entries(&self) -> Vec<IndexEntry> {
        self.entries
            .iter()
            .flat_map(|(key, ids)| {
                ids.iter().map(|id| IndexEntry {
                    key: key.clone(),
                    document_id: *id,
                })
            })
            .collect()
    }

    /// Returns the number of distinct keys in the index.
    pub fn key_count(&self) -> usize {
        self.entries.len()
    }
    /// Returns the total number of document entries across all keys.
    pub fn entry_count(&self) -> usize {
        self.entries.values().map(|ids| ids.len()).sum()
    }
    /// Removes all entries from the index.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_insert_and_lookup() {
        let mut idx = HashIndex::new("email_idx", "email", true);
        let id = ObjectId::new();
        idx.insert(PocketValue::String("test@test.com".to_string()), id)
            .unwrap();
        let results = idx.lookup(&PocketValue::String("test@test.com".to_string()));
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_hash_unique_constraint() {
        let mut idx = HashIndex::new("email_idx", "email", true);
        let id1 = ObjectId::new();
        let id2 = ObjectId::new();
        idx.insert(PocketValue::String("a@test.com".to_string()), id1)
            .unwrap();
        assert!(
            idx.insert(PocketValue::String("a@test.com".to_string()), id2)
                .is_err()
        );
    }

    #[test]
    fn test_hash_remove() {
        let mut idx = HashIndex::new("test_idx", "field", false);
        let id = ObjectId::new();
        idx.insert(PocketValue::Int(42), id).unwrap();
        idx.remove(&PocketValue::Int(42), &id).unwrap();
        assert!(idx.lookup(&PocketValue::Int(42)).is_empty());
    }

    #[test]
    fn test_hash_lookup_miss() {
        let idx = HashIndex::new("test_idx", "field", false);
        assert!(idx.lookup(&PocketValue::Int(999)).is_empty());
    }
}
