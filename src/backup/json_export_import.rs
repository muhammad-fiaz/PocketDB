//! JSON export/import — exports collections as JSON arrays.
use crate::document::Document;
use crate::error::Result;
use std::path::Path;

/// JSON export/import utility.
pub struct JsonExportImport;

impl JsonExportImport {
    /// Exports a list of documents as a JSON array to a file.
    pub fn export(docs: &[Document], dest: &Path) -> Result<()> {
        let json_docs: Vec<serde_json::Value> = docs.iter().map(|d| d.to_json()).collect();
        let json = serde_json::to_string_pretty(&json_docs)
            .map_err(|e| crate::error::PocketError::Serialization(e.to_string()))?;
        std::fs::write(dest, json)?;
        Ok(())
    }

    /// Imports documents from a JSON array file.
    pub fn import(src: &Path) -> Result<Vec<Document>> {
        let json_str = std::fs::read_to_string(src)?;
        let json_docs: Vec<serde_json::Value> = serde_json::from_str(&json_str)
            .map_err(|e| crate::error::PocketError::Deserialization(e.to_string()))?;
        json_docs.into_iter().map(Document::from_json).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PocketValue;
    use tempfile::tempdir;

    #[test]
    fn test_json_export_import() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("export.json");

        let mut doc = Document::new();
        doc.set("name", PocketValue::String("test".to_string()));
        doc.set("value", PocketValue::Int(42));

        JsonExportImport::export(&[doc], &path).unwrap();
        let imported = JsonExportImport::import(&path).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(
            imported[0].get("name"),
            Some(&PocketValue::String("test".to_string()))
        );
    }
}
