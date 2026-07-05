//! File header — the first page of every `.pdb` file.

use crate::error::{PocketError, Result};
use crate::shared::compute_checksum;

/// Magic bytes identifying a PocketDB file: "PKDB".
pub(crate) const MAGIC: &[u8; 4] = b"PKDB";
/// Current file format version.
pub(crate) const FORMAT_VERSION: u32 = 1;
/// Default page size in bytes.
pub(crate) const DEFAULT_PAGE_SIZE: u32 = 4096;

/// The file header occupies the first PAGE_SIZE bytes of the file.
#[derive(Debug, Clone)]
pub struct FileHeader {
    /// Magic bytes identifying a PocketDB file.
    pub magic: [u8; 4],
    /// File format version number.
    pub version: u32,
    /// Page size in bytes.
    pub page_size: u32,
    /// Total number of pages in the database file.
    pub total_pages: u32,
    /// Page number of the freelist head (0 if no freelist).
    pub freelist_head: u32,
    /// Page number of the catalog root page.
    pub catalog_root: u32,
    /// Monotonically increasing checkpoint sequence number.
    pub(crate) checkpoint_sequence: u32,
}

impl FileHeader {
    /// Creates a default file header with the current format version and page size.
    pub fn new() -> Self {
        FileHeader {
            magic: *MAGIC,
            version: FORMAT_VERSION,
            page_size: DEFAULT_PAGE_SIZE,
            total_pages: 0,
            freelist_head: 0,
            catalog_root: 0,
            checkpoint_sequence: 0,
        }
    }

    /// Serializes the header to a byte vector of `page_size` bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = vec![0u8; self.page_size as usize];
        buf[0..4].copy_from_slice(&self.magic);
        buf[4..8].copy_from_slice(&self.version.to_be_bytes());
        buf[8..12].copy_from_slice(&self.page_size.to_be_bytes());
        buf[12..16].copy_from_slice(&self.total_pages.to_be_bytes());
        buf[16..20].copy_from_slice(&self.freelist_head.to_be_bytes());
        buf[20..24].copy_from_slice(&self.catalog_root.to_be_bytes());
        buf[24..28].copy_from_slice(&self.checkpoint_sequence.to_be_bytes());
        buf[28..32].copy_from_slice(&0u32.to_be_bytes());
        let checksum = compute_checksum(&buf[0..32]);
        buf[32..36].copy_from_slice(&checksum.to_be_bytes());
        buf
    }

    /// Deserializes a header from a byte slice, validating magic, version, and checksum.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 36 {
            return Err(PocketError::InvalidFileFormat(
                "Header too short".to_string(),
            ));
        }
        let mut magic = [0u8; 4];
        magic.copy_from_slice(&bytes[0..4]);
        if &magic != MAGIC {
            return Err(PocketError::InvalidMagic(magic));
        }
        let version = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if version != FORMAT_VERSION {
            return Err(PocketError::UnsupportedVersion(version));
        }
        let page_size = u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        if !(512..=65536).contains(&page_size) {
            return Err(PocketError::InvalidFileFormat(format!(
                "Invalid page size: {page_size} (must be 512..=65536)"
            )));
        }
        let total_pages = u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        let freelist_head = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let catalog_root = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        let checkpoint_sequence = u32::from_be_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
        let stored_checksum = u32::from_be_bytes([bytes[32], bytes[33], bytes[34], bytes[35]]);
        let computed_checksum = compute_checksum(&bytes[0..32]);
        if stored_checksum != computed_checksum {
            return Err(PocketError::HeaderChecksumMismatch);
        }
        Ok(FileHeader {
            magic,
            version,
            page_size,
            total_pages,
            freelist_head,
            catalog_root,
            checkpoint_sequence,
        })
    }
}

impl Default for FileHeader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_roundtrip() {
        let mut header = FileHeader::new();
        header.total_pages = 42;
        header.catalog_root = 1;
        let bytes = header.to_bytes();
        let decoded = FileHeader::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.total_pages, 42);
        assert_eq!(decoded.catalog_root, 1);
    }

    #[test]
    fn test_header_bad_magic() {
        let mut bytes = vec![0u8; 4096];
        bytes[0..4].copy_from_slice(b"XXXX");
        assert!(FileHeader::from_bytes(&bytes).is_err());
    }

    #[test]
    fn test_header_bad_checksum() {
        let header = FileHeader::new();
        let mut bytes = header.to_bytes();
        bytes[32] ^= 0xFF;
        assert!(matches!(
            FileHeader::from_bytes(&bytes),
            Err(PocketError::HeaderChecksumMismatch)
        ));
    }

    #[test]
    fn test_header_too_short() {
        assert!(FileHeader::from_bytes(&[0u8; 10]).is_err());
    }
}
