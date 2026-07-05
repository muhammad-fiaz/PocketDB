//! Binary codec for encoding and decoding PocketDB internal structures.
//!
//! All serialization goes through this codec to ensure consistent encoding
//! across storage, WAL, and index structures.

use crate::document::{Document, PocketValue};
use crate::error::{PocketError, Result};

/// Current codec version. Incremented on format-breaking changes.
pub const CODEC_VERSION: u8 = 1;

/// The binary codec version identifier.
pub struct CodecVersion;

impl CodecVersion {
    /// Returns the current codec version byte.
    pub fn current() -> u8 {
        CODEC_VERSION
    }
}

/// Binary codec for encoding/decoding PocketDB structures.
///
/// Uses JSON bytes internally for compatible serialization with
/// serde_json::Value. All encoded data is prefixed with a version byte
/// for future compatibility.
pub struct BinaryCodec;

impl BinaryCodec {
    /// Encodes a Document into a byte vector.
    pub fn encode_document(doc: &Document) -> Result<Vec<u8>> {
        let json = doc.to_json();
        let mut bytes = serde_json::to_vec(&json)
            .map_err(|e| PocketError::Serialization(format!("Failed to encode document: {e}")))?;
        let mut result = vec![CODEC_VERSION];
        result.append(&mut bytes);
        Ok(result)
    }

    /// Decodes a byte vector into a Document.
    pub fn decode_document(bytes: &[u8]) -> Result<Document> {
        if bytes.is_empty() {
            return Err(PocketError::Deserialization(
                "Empty document bytes".to_string(),
            ));
        }
        let version = bytes[0];
        if version != CODEC_VERSION {
            return Err(PocketError::UnsupportedVersion(version as u32));
        }
        let json: serde_json::Value = serde_json::from_slice(&bytes[1..])
            .map_err(|e| PocketError::Deserialization(format!("Failed to decode document: {e}")))?;
        Document::from_json(json)
    }

    /// Encodes a PocketValue into a byte vector.
    pub fn encode_value(val: &PocketValue) -> Result<Vec<u8>> {
        let json: serde_json::Value = val.clone().into();
        serde_json::to_vec(&json)
            .map_err(|e| PocketError::Serialization(format!("Failed to encode value: {e}")))
    }

    /// Decodes a byte vector into a PocketValue.
    pub fn decode_value(bytes: &[u8]) -> Result<PocketValue> {
        let json: serde_json::Value = serde_json::from_slice(bytes)
            .map_err(|e| PocketError::Deserialization(format!("Failed to decode value: {e}")))?;
        Ok(PocketValue::from(json))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_roundtrip() {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("test".to_string()));
        doc.set("value", PocketValue::Int(42));

        let encoded = BinaryCodec::encode_document(&doc).unwrap();
        let decoded = BinaryCodec::decode_document(&encoded).unwrap();

        assert_eq!(doc.id(), decoded.id());
        assert_eq!(
            decoded.get("name"),
            Some(&PocketValue::String("test".to_string()))
        );
        assert_eq!(decoded.get("value"), Some(&PocketValue::Int(42)));
    }

    #[test]
    fn test_value_roundtrip() {
        let val = PocketValue::String("hello".to_string());
        let encoded = BinaryCodec::encode_value(&val).unwrap();
        let decoded = BinaryCodec::decode_value(&encoded).unwrap();
        assert_eq!(val, decoded);
    }

    #[test]
    fn test_empty_bytes_error() {
        assert!(BinaryCodec::decode_document(&[]).is_err());
    }

    #[test]
    fn test_codec_version() {
        assert_eq!(CodecVersion::current(), 1);
    }
}
