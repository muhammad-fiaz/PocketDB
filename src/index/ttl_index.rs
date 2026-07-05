//! TTL index — automatically expires documents after a specified duration.
use crate::document::ObjectId;
use crate::shared::current_timestamp_millis;
use std::collections::BTreeMap;

/// TTL index — documents are eligible for expiration.
pub struct TtlIndex {
    /// Name of this index.
    pub name: String,
    /// Field this index is built on.
    pub field: String,
    /// Time-to-live in milliseconds.
    pub ttl_ms: u64,
    entries: BTreeMap<u64, Vec<ObjectId>>,
}

impl TtlIndex {
    /// Creates a new TTL index with the given name, field, and TTL in milliseconds.
    pub fn new(name: &str, field: &str, ttl_ms: u64) -> Self {
        TtlIndex {
            name: name.to_string(),
            field: field.to_string(),
            ttl_ms,
            entries: BTreeMap::new(),
        }
    }

    /// Inserts a document with the given creation timestamp.
    pub fn insert(&mut self, timestamp_ms: u64, doc_id: ObjectId) {
        let expires_at = timestamp_ms.saturating_add(self.ttl_ms);
        self.entries.entry(expires_at).or_default().push(doc_id);
    }

    /// Removes a document from the entry with the given expiration time.
    pub fn remove(&mut self, expires_at: u64, doc_id: &ObjectId) {
        if let Some(ids) = self.entries.get_mut(&expires_at) {
            ids.retain(|id| id != doc_id);
            if ids.is_empty() {
                self.entries.remove(&expires_at);
            }
        }
    }

    /// Returns all document IDs that have expired (current time >= expiration).
    pub fn expired_documents(&self) -> Vec<ObjectId> {
        let now = current_timestamp_millis();
        self.entries
            .range(..=now)
            .flat_map(|(_, ids)| ids.clone())
            .collect()
    }

    /// Returns the count of documents that have expired.
    pub fn expired_count(&self) -> usize {
        let now = current_timestamp_millis();
        self.entries.range(..=now).map(|(_, ids)| ids.len()).sum()
    }

    /// Returns the total number of tracked document entries.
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
    fn test_ttl_expired() {
        let mut idx = TtlIndex::new("created_ttl", "created_at", 0);
        let id = ObjectId::new();
        idx.insert(current_timestamp_millis(), id);
        let expired = idx.expired_documents();
        assert_eq!(expired.len(), 1);
    }

    #[test]
    fn test_ttl_not_expired() {
        let mut idx = TtlIndex::new("created_ttl", "created_at", 60_000);
        let id = ObjectId::new();
        idx.insert(current_timestamp_millis(), id);
        let expired = idx.expired_documents();
        assert!(expired.is_empty());
    }
}
