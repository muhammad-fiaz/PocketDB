//! Optional per-collection schema validation.

/// Schema definition for validating documents on insert/update.
#[derive(Debug, Clone, Default)]
pub struct CollectionSchema {
    /// Required fields and their type names.
    pub required_fields: Vec<(String, String)>,
}

impl CollectionSchema {
    /// Creates an empty schema with no required fields.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a required field with the expected type name.
    pub fn require_field(mut self, field: &str, type_name: &str) -> Self {
        self.required_fields
            .push((field.to_string(), type_name.to_string()));
        self
    }

    /// Validates a document against this schema.
    pub fn validate(&self, doc: &crate::document::Document) -> crate::error::Result<()> {
        for (field, type_name) in &self.required_fields {
            match doc.get(field) {
                None => {
                    return Err(crate::error::PocketError::SchemaValidation(format!(
                        "Missing required field: {field}"
                    )));
                }
                Some(val) if val.type_name() != type_name.as_str() => {
                    return Err(crate::error::PocketError::SchemaValidation(format!(
                        "Field '{field}' expected type '{type_name}', got '{}'",
                        val.type_name()
                    )));
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Document, PocketValue};

    #[test]
    fn test_schema_validation_pass() {
        let schema = CollectionSchema::new()
            .require_field("name", "string")
            .require_field("age", "int");
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        doc.set("age", PocketValue::Int(30));
        assert!(schema.validate(&doc).is_ok());
    }

    #[test]
    fn test_schema_validation_missing_field() {
        let schema = CollectionSchema::new().require_field("name", "string");
        let doc = Document::new();
        assert!(schema.validate(&doc).is_err());
    }

    #[test]
    fn test_schema_validation_wrong_type() {
        let schema = CollectionSchema::new().require_field("name", "string");
        let mut doc = Document::new();
        doc.set("name", PocketValue::Int(42));
        assert!(schema.validate(&doc).is_err());
    }
}
