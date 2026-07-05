//! Index manager — coordinates all indexes on a collection.
use crate::document::{ObjectId, PocketValue};
use crate::error::{PocketError, Result};
use crate::index::{BTreeIndex, HashIndex, TtlIndex};
use std::collections::HashMap;

/// Specification for creating a new index.
#[derive(Debug, Clone)]
pub struct IndexSpec {
    /// Name of the index.
    pub name: String,
    /// Fields the index covers.
    pub fields: Vec<String>,
    /// Type of index to create.
    pub index_type: IndexType,
    /// Whether the index enforces uniqueness.
    pub unique: bool,
}

/// Type specification for index creation.
#[derive(Debug, Clone)]
pub enum IndexType {
    /// B+Tree index for sorted and range queries.
    BTree,
    /// Hash index for O(1) equality lookups.
    Hash,
    /// TTL index with expiration in milliseconds.
    Ttl(u64),
}

impl IndexSpec {
    /// Creates a single-field B+Tree index spec with a default name.
    pub fn single(field: &str) -> Self {
        IndexSpec {
            name: format!("{field}_idx"),
            fields: vec![field.to_string()],
            index_type: IndexType::BTree,
            unique: false,
        }
    }

    /// Creates a compound B+Tree index spec covering multiple fields.
    pub fn compound(fields: &[&str]) -> Self {
        let name = fields.join("_") + "_idx";
        IndexSpec {
            name,
            fields: fields.iter().map(|s| s.to_string()).collect(),
            index_type: IndexType::BTree,
            unique: false,
        }
    }

    /// Sets the uniqueness constraint on the index.
    pub fn unique(mut self, unique: bool) -> Self {
        self.unique = unique;
        self
    }
    /// Changes the index type to a hash index.
    pub fn hash(mut self) -> Self {
        self.index_type = IndexType::Hash;
        self
    }
    /// Changes the index type to a TTL index with the given expiration.
    pub fn ttl(mut self, ttl_ms: u64) -> Self {
        self.index_type = IndexType::Ttl(ttl_ms);
        self
    }
    /// Overrides the default index name.
    pub fn name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }
}

/// Manages all indexes for a collection.
pub struct IndexManager {
    btree_indexes: HashMap<String, BTreeIndex>,
    hash_indexes: HashMap<String, HashIndex>,
    ttl_indexes: HashMap<String, TtlIndex>,
    field_to_index: HashMap<String, Vec<String>>,
}

impl IndexManager {
    /// Creates a new, empty index manager.
    pub fn new() -> Self {
        IndexManager {
            btree_indexes: HashMap::new(),
            hash_indexes: HashMap::new(),
            ttl_indexes: HashMap::new(),
            field_to_index: HashMap::new(),
        }
    }

    /// Creates an index from the given specification.
    ///
    /// Returns an error if an index with the same name already exists.
    pub fn create_index(&mut self, spec: IndexSpec) -> Result<()> {
        if self.btree_indexes.contains_key(&spec.name)
            || self.hash_indexes.contains_key(&spec.name)
            || self.ttl_indexes.contains_key(&spec.name)
        {
            return Err(PocketError::IndexAlreadyExists(spec.name));
        }
        match spec.index_type {
            IndexType::BTree => {
                let field = spec.fields.first().cloned().unwrap_or_default();
                self.btree_indexes.insert(
                    spec.name.clone(),
                    BTreeIndex::new(&spec.name, &field, spec.unique),
                );
            }
            IndexType::Hash => {
                let field = spec.fields.first().cloned().unwrap_or_default();
                self.hash_indexes.insert(
                    spec.name.clone(),
                    HashIndex::new(&spec.name, &field, spec.unique),
                );
            }
            IndexType::Ttl(ttl_ms) => {
                let field = spec.fields.first().cloned().unwrap_or_default();
                self.ttl_indexes
                    .insert(spec.name.clone(), TtlIndex::new(&spec.name, &field, ttl_ms));
            }
        }
        for field in &spec.fields {
            self.field_to_index
                .entry(field.clone())
                .or_default()
                .push(spec.name.clone());
        }
        Ok(())
    }

    /// Drops the index with the given name.
    ///
    /// Returns an error if no index with that name exists.
    pub fn drop_index(&mut self, name: &str) -> Result<()> {
        if self.btree_indexes.remove(name).is_some()
            || self.hash_indexes.remove(name).is_some()
            || self.ttl_indexes.remove(name).is_some()
        {
            self.remove_field_mapping(name);
            return Ok(());
        }
        Err(PocketError::IndexNotFound {
            collection: String::new(),
            name: name.to_string(),
        })
    }

    /// Returns the names of all indexes, sorted alphabetically.
    pub fn list_indexes(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        names.extend(self.btree_indexes.keys().cloned());
        names.extend(self.hash_indexes.keys().cloned());
        names.extend(self.ttl_indexes.keys().cloned());
        names.sort();
        names
    }

    /// Looks up document IDs matching `key` in any index on the given field.
    pub fn lookup(&self, field: &str, key: &PocketValue) -> Vec<ObjectId> {
        if let Some(index_names) = self.field_to_index.get(field) {
            for name in index_names {
                if let Some(idx) = self.btree_indexes.get(name) {
                    return idx.lookup(key);
                }
                if let Some(idx) = self.hash_indexes.get(name) {
                    return idx.lookup(key);
                }
            }
        }
        Vec::new()
    }

    /// Returns a reference to the B+Tree index with the given name, if it exists.
    pub fn btree_index(&self, name: &str) -> Option<&BTreeIndex> {
        self.btree_indexes.get(name)
    }
    /// Returns a mutable reference to the B+Tree index with the given name, if it exists.
    pub fn btree_index_mut(&mut self, name: &str) -> Option<&mut BTreeIndex> {
        self.btree_indexes.get_mut(name)
    }
    /// Returns a reference to the hash index with the given name, if it exists.
    pub fn hash_index(&self, name: &str) -> Option<&HashIndex> {
        self.hash_indexes.get(name)
    }
    /// Returns a mutable reference to the hash index with the given name, if it exists.
    pub fn hash_index_mut(&mut self, name: &str) -> Option<&mut HashIndex> {
        self.hash_indexes.get_mut(name)
    }
    /// Returns the total number of indexes managed.
    pub fn index_count(&self) -> usize {
        self.btree_indexes.len() + self.hash_indexes.len() + self.ttl_indexes.len()
    }

    /// Returns an iterator over all TTL indexes.
    pub fn ttl_indexes(&self) -> impl Iterator<Item = &TtlIndex> {
        self.ttl_indexes.values()
    }

    /// Returns a clone of all index specifications.
    pub fn list_index_specs(&self) -> Vec<IndexSpec> {
        let mut specs = Vec::new();
        for (name, idx) in &self.btree_indexes {
            specs.push(IndexSpec {
                name: name.clone(),
                fields: vec![idx.field.clone()],
                index_type: IndexType::BTree,
                unique: idx.unique,
            });
        }
        for (name, idx) in &self.hash_indexes {
            specs.push(IndexSpec {
                name: name.clone(),
                fields: vec![idx.field.clone()],
                index_type: IndexType::Hash,
                unique: idx.unique,
            });
        }
        specs
    }

    fn remove_field_mapping(&mut self, index_name: &str) {
        for (_field, names) in self.field_to_index.iter_mut() {
            names.retain(|n| n != index_name);
        }
        self.field_to_index.retain(|_, names| !names.is_empty());
    }
}

impl Default for IndexManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_btree_index() {
        let mut mgr = IndexManager::new();
        mgr.create_index(IndexSpec::single("email").unique(true))
            .unwrap();
        assert_eq!(mgr.index_count(), 1);
    }

    #[test]
    fn test_duplicate_index_name() {
        let mut mgr = IndexManager::new();
        mgr.create_index(IndexSpec::single("email")).unwrap();
        assert!(mgr.create_index(IndexSpec::single("email")).is_err());
    }

    #[test]
    fn test_drop_index() {
        let mut mgr = IndexManager::new();
        mgr.create_index(IndexSpec::single("email")).unwrap();
        mgr.drop_index("email_idx").unwrap();
        assert_eq!(mgr.index_count(), 0);
    }

    #[test]
    fn test_list_indexes() {
        let mut mgr = IndexManager::new();
        mgr.create_index(IndexSpec::single("email")).unwrap();
        mgr.create_index(IndexSpec::single("name")).unwrap();
        assert_eq!(mgr.list_indexes().len(), 2);
    }

    #[test]
    fn test_lookup() {
        let mut mgr = IndexManager::new();
        mgr.create_index(IndexSpec::single("email")).unwrap();
        let id = ObjectId::new();
        mgr.btree_index_mut("email_idx")
            .unwrap()
            .insert(PocketValue::String("test@test.com".to_string()), id)
            .unwrap();
        let results = mgr.lookup("email", &PocketValue::String("test@test.com".to_string()));
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_compound_index_spec() {
        let spec = IndexSpec::compound(&["student_id", "course_id"]);
        assert_eq!(spec.fields.len(), 2);
    }
}
