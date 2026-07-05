//! B+Tree index — supports range queries, sorted retrieval, and equality lookups.
use crate::document::{ObjectId, PocketValue};
use crate::error::Result;
use crate::index::IndexEntry;
use std::collections::BTreeMap;

/// B+Tree index for a collection field.
pub struct BTreeIndex {
    /// Name of this index.
    pub name: String,
    /// Field this index is built on.
    pub field: String,
    /// Whether this index enforces uniqueness.
    pub unique: bool,
    entries: BTreeMap<PocketValue, Vec<ObjectId>>,
}

impl BTreeIndex {
    /// Creates a new B+Tree index with the given name, field, and uniqueness flag.
    pub fn new(name: &str, field: &str, unique: bool) -> Self {
        BTreeIndex {
            name: name.to_string(),
            field: field.to_string(),
            unique,
            entries: BTreeMap::new(),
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

    /// Returns all index entries within the inclusive range `[start, end]`.
    pub fn range(&self, start: &PocketValue, end: &PocketValue) -> Vec<IndexEntry> {
        self.entries
            .range(start.clone()..=end.clone())
            .flat_map(|(key, ids)| {
                ids.iter().map(move |id| IndexEntry {
                    key: key.clone(),
                    document_id: *id,
                })
            })
            .collect()
    }

    /// Returns all index entries with keys greater than or equal to `start`.
    pub fn range_from(&self, start: &PocketValue) -> Vec<IndexEntry> {
        self.entries
            .range(start.clone()..)
            .flat_map(|(key, ids)| {
                ids.iter().map(move |id| IndexEntry {
                    key: key.clone(),
                    document_id: *id,
                })
            })
            .collect()
    }

    /// Returns all index entries with keys less than or equal to `end`.
    pub fn range_to(&self, end: &PocketValue) -> Vec<IndexEntry> {
        self.entries
            .range(..=end.clone())
            .flat_map(|(key, ids)| {
                ids.iter().map(move |id| IndexEntry {
                    key: key.clone(),
                    document_id: *id,
                })
            })
            .collect()
    }

    /// Returns all entries in the index, sorted by key.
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
    fn test_btree_insert_and_lookup() {
        let mut idx = BTreeIndex::new("email_idx", "email", true);
        let id1 = ObjectId::new();
        let id2 = ObjectId::new();
        idx.insert(PocketValue::String("a@test.com".to_string()), id1)
            .unwrap();
        idx.insert(PocketValue::String("b@test.com".to_string()), id2)
            .unwrap();
        let results = idx.lookup(&PocketValue::String("a@test.com".to_string()));
        assert_eq!(results.len(), 1);
        assert_eq!(results[0], id1);
    }

    #[test]
    fn test_btree_unique_constraint() {
        let mut idx = BTreeIndex::new("email_idx", "email", true);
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
    fn test_btree_non_unique() {
        let mut idx = BTreeIndex::new("age_idx", "age", false);
        let id1 = ObjectId::new();
        let id2 = ObjectId::new();
        idx.insert(PocketValue::Int(25), id1).unwrap();
        idx.insert(PocketValue::Int(25), id2).unwrap();
        let results = idx.lookup(&PocketValue::Int(25));
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_btree_range() {
        let mut idx = BTreeIndex::new("age_idx", "age", false);
        for i in 10..20 {
            idx.insert(PocketValue::Int(i), ObjectId::new()).unwrap();
        }
        let results = idx.range(&PocketValue::Int(12), &PocketValue::Int(16));
        assert_eq!(results.len(), 5);
    }

    #[test]
    fn test_btree_remove() {
        let mut idx = BTreeIndex::new("test_idx", "field", false);
        let id = ObjectId::new();
        idx.insert(PocketValue::Int(1), id).unwrap();
        idx.remove(&PocketValue::Int(1), &id).unwrap();
        assert_eq!(idx.entry_count(), 0);
    }

    #[test]
    fn test_btree_all_entries_sorted() {
        let mut idx = BTreeIndex::new("test_idx", "field", false);
        let ids: Vec<ObjectId> = (0..5).map(|_| ObjectId::new()).collect();
        for (key, id) in [3, 1, 4, 1, 5].iter().zip(ids.iter()) {
            idx.insert(PocketValue::Int(*key), *id).unwrap();
        }
        let entries = idx.all_entries();
        let entry_keys: Vec<i64> = entries.iter().filter_map(|e| e.key.as_i64()).collect();
        assert_eq!(entry_keys, vec![1, 1, 3, 4, 5]);
    }
}
