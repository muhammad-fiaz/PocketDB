//! Unique document identifier generation.
//!
//! `ObjectId` generates 12-byte unique identifiers for documents.
//! composed of a 4-byte timestamp, 4-byte random component, and 4-byte counter.
//! This provides monotonic ordering, collision resistance, and easy extraction
//! of creation time.

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

use crate::shared::current_timestamp_millis;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A 12-byte unique document identifier.
///
/// Format: `[4-byte timestamp][4-byte random][4-byte counter]`
///
/// The timestamp prefix ensures IDs are roughly time-ordered.
/// The random component ensures uniqueness across process restarts.
/// The counter ensures uniqueness within a single process even for
/// simultaneous insertions.
///
/// # Examples
///
/// ```
/// use pocketdb::document::ObjectId;
///
/// let id1 = ObjectId::new();
/// let id2 = ObjectId::new();
/// assert_ne!(id1, id2);
/// assert_eq!(id1.to_hex().len(), 24);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ObjectId {
    bytes: [u8; 12],
}

impl ObjectId {
    /// Generates a new unique ObjectId using the current timestamp, a random
    /// component, and an atomic counter for thread-safety.
    /// Uses seconds since 2024-01-01 for the 4-byte timestamp.
    pub fn new() -> Self {
        let now_ms = current_timestamp_millis();
        // Use seconds since 2024-01-01 for better range
        let epoch_ms: u64 = 1704067200000;
        let seconds = (now_ms.saturating_sub(epoch_ms) / 1000) as u32;
        let random_part: u32 = rand_u32();
        let counter = COUNTER.fetch_add(1, Ordering::Relaxed);

        let mut bytes = [0u8; 12];
        bytes[0..4].copy_from_slice(&seconds.to_be_bytes());
        bytes[4..8].copy_from_slice(&random_part.to_be_bytes());
        bytes[8..12].copy_from_slice(&counter.to_be_bytes());

        ObjectId { bytes }
    }

    /// Creates an ObjectId from raw 12 bytes.
    pub fn from_bytes(bytes: [u8; 12]) -> Self {
        ObjectId { bytes }
    }

    /// Returns the raw 12-byte representation.
    pub fn as_bytes(&self) -> &[u8; 12] {
        &self.bytes
    }

    /// Returns the ObjectId as a 24-character hexadecimal string.
    pub fn to_hex(&self) -> String {
        self.bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Parses a 24-character hex string into an ObjectId.
    pub fn from_hex(hex: &str) -> Result<Self, crate::error::PocketError> {
        if hex.len() != 24 {
            return Err(crate::error::PocketError::Serialization(format!(
                "ObjectId hex string must be 24 characters, got {}",
                hex.len()
            )));
        }
        let mut bytes = [0u8; 12];
        for i in 0..12 {
            bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|e| {
                crate::error::PocketError::Serialization(format!("Invalid hex in ObjectId: {e}"))
            })?;
        }
        Ok(ObjectId { bytes })
    }

    /// Extracts the timestamp component (first 4 bytes) as milliseconds since epoch.
    pub fn timestamp_ms(&self) -> u64 {
        let ts_bytes = [self.bytes[0], self.bytes[1], self.bytes[2], self.bytes[3]];
        u32::from_be_bytes(ts_bytes) as u64
    }
}

impl Default for ObjectId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

impl Ord for ObjectId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl PartialOrd for ObjectId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Simple non-cryptographic random u32 for the random component of ObjectId.
/// Uses a simple xorshift to avoid pulling in the `rand` crate.
fn rand_u32() -> u32 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let s = RandomState::new();
    let mut hasher = s.build_hasher();
    hasher.write_u64(current_timestamp_millis());
    hasher.finish() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_object_id_unique() {
        let id1 = ObjectId::new();
        let id2 = ObjectId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_object_id_hex_roundtrip() {
        let id = ObjectId::new();
        let hex = id.to_hex();
        assert_eq!(hex.len(), 24);
        let parsed = ObjectId::from_hex(&hex).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn test_object_id_from_hex_invalid_length() {
        assert!(ObjectId::from_hex("abc").is_err());
    }

    #[test]
    fn test_object_id_from_hex_invalid_char() {
        assert!(ObjectId::from_hex("zzzzzzzzzzzzzzzzzzzzzzzz").is_err());
    }

    #[test]
    fn test_object_id_display() {
        let id = ObjectId::new();
        let s = id.to_string();
        assert_eq!(s.len(), 24);
    }

    #[test]
    fn test_object_id_ordering() {
        let id1 = ObjectId::from_bytes([0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let id2 = ObjectId::from_bytes([0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(id1 < id2);
    }

    #[test]
    fn test_object_id_from_bytes_roundtrip() {
        let bytes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let id = ObjectId::from_bytes(bytes);
        assert_eq!(*id.as_bytes(), bytes);
    }

    #[test]
    fn test_object_id_default() {
        let id = ObjectId::default();
        assert_eq!(id.to_hex().len(), 24);
    }
}
