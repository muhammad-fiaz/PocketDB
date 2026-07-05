//! Projection — selects which fields to include or exclude from query results.
use crate::document::Document;
use std::collections::HashSet;

/// Projection specification for controlling which fields appear in results.
#[derive(Debug, Clone)]
pub struct Projection {
    include_fields: HashSet<String>,
    exclude_fields: HashSet<String>,
    is_inclusion: bool,
}

impl Projection {
    /// Creates an inclusion projection that includes only the specified fields.
    pub fn include(fields: &[&str]) -> Self {
        Projection {
            include_fields: fields.iter().map(|s| s.to_string()).collect(),
            exclude_fields: HashSet::new(),
            is_inclusion: true,
        }
    }

    /// Creates an exclusion projection that excludes the specified fields.
    pub fn exclude(fields: &[&str]) -> Self {
        Projection {
            include_fields: HashSet::new(),
            exclude_fields: fields.iter().map(|s| s.to_string()).collect(),
            is_inclusion: false,
        }
    }

    /// Creates a no-op projection that returns the document as-is.
    pub fn none() -> Self {
        Projection {
            include_fields: HashSet::new(),
            exclude_fields: HashSet::new(),
            is_inclusion: false,
        }
    }

    /// Applies this projection to a document, returning a new document with only the selected fields.
    pub fn apply(&self, doc: &Document) -> Document {
        if self.is_inclusion {
            let mut result = Document::with_id(*doc.id());
            for field in &self.include_fields {
                if field == "_id" {
                    continue;
                }
                if let Some(value) = doc.get(field) {
                    result.set(field, value.clone());
                }
            }
            result
        } else {
            let mut result = Document::with_id(*doc.id());
            for (field, value) in doc.iter() {
                if !self.exclude_fields.contains(field) {
                    result.set(field, value.clone());
                }
            }
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PocketValue;

    #[test]
    fn test_projection_include() {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        doc.set("age", PocketValue::Int(30));
        doc.set("email", PocketValue::String("a@b.com".to_string()));
        let proj = Projection::include(&["name", "age"]);
        let projected = proj.apply(&doc);
        assert!(projected.contains("name"));
        assert!(projected.contains("age"));
        assert!(!projected.contains("email"));
    }

    #[test]
    fn test_projection_exclude() {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        doc.set("age", PocketValue::Int(30));
        doc.set("email", PocketValue::String("a@b.com".to_string()));
        let proj = Projection::exclude(&["email"]);
        let projected = proj.apply(&doc);
        assert!(projected.contains("name"));
        assert!(projected.contains("age"));
        assert!(!projected.contains("email"));
    }
}
