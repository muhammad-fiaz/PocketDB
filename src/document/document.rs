//! The Document struct — the primary data unit stored in PocketDB collections.
//!
//! A Document wraps an `_id` (ObjectId) and a flat map of field names to PocketValues.
//! Documents are the unit of storage, retrieval, and querying in PocketDB.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{ObjectId, PocketValue};
use crate::error::Result;
use crate::shared::current_timestamp_millis;

/// A PocketDB document — an ordered map of fields with a unique `_id`.
///
/// Every document in a collection has a unique `ObjectId` stored in the `_id` field.
/// Documents also track creation and modification timestamps for TTL and auditing.
///
/// # Examples
///
/// ```
/// use pocketdb::document::Document;
/// use pocketdb::document::PocketValue;
///
/// let mut doc = Document::new();
/// doc.set("name", PocketValue::String("Alice".to_string()));
/// doc.set("age", PocketValue::Int(30));
/// assert_eq!(doc.get("name").and_then(|v| v.as_str()), Some("Alice"));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    /// The unique document identifier.
    _id: ObjectId,
    /// Document fields stored as an ordered map.
    fields: HashMap<String, PocketValue>,
    /// Creation timestamp in milliseconds since epoch.
    created_at: u64,
    /// Last modification timestamp in milliseconds since epoch.
    updated_at: u64,
}

impl Document {
    /// Creates a new Document with a fresh ObjectId and current timestamps.
    pub fn new() -> Self {
        let now = current_timestamp_millis();
        Document {
            _id: ObjectId::new(),
            fields: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Creates a new Document with the specified ObjectId and current timestamps.
    pub fn with_id(id: ObjectId) -> Self {
        let now = current_timestamp_millis();
        Document {
            _id: id,
            fields: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns a reference to the document's ObjectId.
    pub fn id(&self) -> &ObjectId {
        &self._id
    }

    /// Sets the document's ObjectId (used during replace_one to preserve ID).
    pub fn set_id(&mut self, id: ObjectId) {
        self._id = id;
    }

    /// Returns the document's ObjectId as a hex string.
    pub fn id_hex(&self) -> String {
        self._id.to_hex()
    }

    /// Returns the creation timestamp in milliseconds since epoch.
    pub fn created_at(&self) -> u64 {
        self.created_at
    }

    /// Returns the last modification timestamp in milliseconds since epoch.
    pub fn updated_at(&self) -> u64 {
        self.updated_at
    }

    /// Sets the `updated_at` timestamp to the current time.
    pub fn touch(&mut self) {
        self.updated_at = current_timestamp_millis();
    }

    /// Returns a reference to the field value, or None if the field doesn't exist.
    pub fn get(&self, field: &str) -> Option<&PocketValue> {
        self.fields.get(field)
    }

    /// Returns a mutable reference to the field value, or None if it doesn't exist.
    pub fn get_mut(&mut self, field: &str) -> Option<&mut PocketValue> {
        self.fields.get_mut(field)
    }

    /// Sets a field to the given value, updating the `updated_at` timestamp.
    /// Returns the previous value if the field existed.
    pub fn set<V: Into<PocketValue>>(&mut self, field: &str, value: V) -> Option<PocketValue> {
        self.touch();
        self.fields.insert(field.to_string(), value.into())
    }

    /// Removes a field from the document, updating the `updated_at` timestamp.
    /// Returns the removed value if it existed.
    pub fn remove(&mut self, field: &str) -> Option<PocketValue> {
        self.touch();
        self.fields.remove(field)
    }

    /// Returns true if the document contains the given field.
    pub fn contains(&self, field: &str) -> bool {
        self.fields.contains_key(field)
    }

    /// Returns an iterator over all (field_name, value) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &PocketValue)> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Returns the number of fields (excluding _id).
    pub fn field_count(&self) -> usize {
        self.fields.len()
    }

    /// Returns true if the document has no fields (besides _id).
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// Returns a reference to the underlying fields map.
    pub fn fields(&self) -> &HashMap<String, PocketValue> {
        &self.fields
    }

    /// Returns a mutable reference to the underlying fields map.
    pub fn fields_mut(&mut self) -> &mut HashMap<String, PocketValue> {
        self.touch();
        &mut self.fields
    }

    /// Returns an iterator over field names.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.fields.keys().map(|s| s.as_str())
    }

    /// Returns an iterator over field values.
    pub fn values(&self) -> impl Iterator<Item = &PocketValue> {
        self.fields.values()
    }

    /// Returns the number of fields (excluding _id).
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// Merges all fields from `other` into this document.
    /// Existing fields are overwritten. The `updated_at` timestamp is touched.
    pub fn merge(&mut self, other: &Document) {
        for (k, v) in &other.fields {
            self.fields.insert(k.clone(), v.clone());
        }
        self.touch();
    }

    /// Converts the document to a serde_json::Value for display/serialization.
    pub fn to_json(&self) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        map.insert("_id".to_string(), serde_json::json!(self._id.to_hex()));
        for (k, v) in &self.fields {
            map.insert(k.clone(), serde_json::Value::from(v.clone()));
        }
        serde_json::Value::Object(map)
    }

    /// Creates a Document from a serde_json::Value.
    /// The _id is extracted from the value if present, otherwise generated.
    pub fn from_json(val: serde_json::Value) -> Result<Self> {
        match val {
            serde_json::Value::Object(map) => {
                let id = if let Some(id_val) = map.get("_id") {
                    match id_val {
                        serde_json::Value::String(s) => ObjectId::from_hex(s)?,
                        _ => ObjectId::new(),
                    }
                } else {
                    ObjectId::new()
                };

                let mut doc = Document::with_id(id);
                for (k, v) in map {
                    if k == "_id" {
                        continue;
                    }
                    doc.fields.insert(k, PocketValue::from(v));
                }
                Ok(doc)
            }
            _ => Err(crate::error::PocketError::Serialization(
                "Cannot create Document from non-object JSON".to_string(),
            )),
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for Document {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_json())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_new() {
        let doc = Document::new();
        assert_eq!(doc.field_count(), 0);
        assert!(doc.is_empty());
    }

    #[test]
    fn test_document_set_get() {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        assert_eq!(
            doc.get("name"),
            Some(&PocketValue::String("Alice".to_string()))
        );
        assert_eq!(doc.field_count(), 1);
    }

    #[test]
    fn test_document_remove() {
        let mut doc = Document::new();
        doc.set("x", PocketValue::Int(1));
        let removed = doc.remove("x");
        assert_eq!(removed, Some(PocketValue::Int(1)));
        assert!(doc.is_empty());
    }

    #[test]
    fn test_document_contains() {
        let mut doc = Document::new();
        assert!(!doc.contains("foo"));
        doc.set("foo", PocketValue::Bool(true));
        assert!(doc.contains("foo"));
    }

    #[test]
    fn test_document_merge() {
        let mut d1 = Document::new();
        d1.set("a", PocketValue::Int(1));
        let mut d2 = Document::new();
        d2.set("b", PocketValue::Int(2));
        d1.merge(&d2);
        assert_eq!(d1.field_count(), 2);
        assert_eq!(d1.get("a"), Some(&PocketValue::Int(1)));
        assert_eq!(d1.get("b"), Some(&PocketValue::Int(2)));
    }

    #[test]
    fn test_document_json_roundtrip() {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("test".to_string()));
        doc.set("value", PocketValue::Int(42));
        let json = doc.to_json();
        let restored = Document::from_json(json).unwrap();
        assert_eq!(doc.id(), restored.id());
        assert_eq!(
            restored.get("name"),
            Some(&PocketValue::String("test".to_string()))
        );
        assert_eq!(restored.get("value"), Some(&PocketValue::Int(42)));
    }

    #[test]
    fn test_document_id_hex() {
        let doc = Document::new();
        let hex = doc.id_hex();
        assert_eq!(hex.len(), 24);
    }

    #[test]
    fn test_document_display() {
        let mut doc = Document::new();
        doc.set("key", PocketValue::Int(1));
        let s = doc.to_string();
        assert!(s.contains("key"));
    }
}
