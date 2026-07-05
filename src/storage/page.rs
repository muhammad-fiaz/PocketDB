//! Fixed-size database pages — the fundamental I/O unit.

use crate::error::{PocketError, Result};
use crate::shared::compute_checksum;

/// Default page size in bytes.
pub const PAGE_SIZE: usize = 4096;

/// Size of the page header in bytes.
pub(crate) const PAGE_HEADER_SIZE: usize = 16;

/// Maximum usable payload per page.
#[allow(dead_code)]
pub(crate) const MAX_PAYLOAD: usize = PAGE_SIZE - PAGE_HEADER_SIZE;

/// Page type identifier stored in the page header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum PageType {
    /// File header page (first page of the database).
    FileHeader = 0,
    /// B-tree internal node page.
    BTreeInternal = 1,
    /// B-tree leaf node page.
    BTreeLeaf = 2,
    /// Freelist tracking page.
    Freelist = 3,
    /// Collection catalog page.
    Catalog = 4,
    /// Overflow page for large values.
    Overflow = 5,
}

impl PageType {
    /// Converts a raw byte to a `PageType`.
    pub fn from_byte(b: u8) -> Result<Self> {
        match b {
            0 => Ok(PageType::FileHeader),
            1 => Ok(PageType::BTreeInternal),
            2 => Ok(PageType::BTreeLeaf),
            3 => Ok(PageType::Freelist),
            4 => Ok(PageType::Catalog),
            5 => Ok(PageType::Overflow),
            _ => Err(PocketError::InvalidFileFormat(format!(
                "Unknown page type: {b}"
            ))),
        }
    }
}

/// A fixed-size database page with header and payload.
#[derive(Debug, Clone)]
pub struct Page {
    /// Zero-indexed page number within the database file.
    pub page_number: u64,
    /// The type of this page.
    pub(crate) page_type: PageType,
    /// Number of items stored in this page.
    pub(crate) item_count: u16,
    /// Page number of the next page in a chain (0 if none).
    pub(crate) next_page: u32,
    /// Byte offset where free space begins in the page.
    pub(crate) free_offset: u16,
    data: [u8; PAGE_SIZE],
}

impl Page {
    /// Creates a new page with the given number and type, initializing the header.
    pub fn new(page_number: u64, page_type: PageType) -> Self {
        let mut data = [0u8; PAGE_SIZE];
        data[0] = page_type as u8;
        data[1] = 0;
        data[2..4].copy_from_slice(&0u16.to_be_bytes());
        data[4..8].copy_from_slice(&0u32.to_be_bytes());
        data[8..12].copy_from_slice(&(PAGE_HEADER_SIZE as u32).to_be_bytes());
        let checksum = compute_checksum(&data[0..12]);
        data[12..16].copy_from_slice(&checksum.to_be_bytes());

        Page {
            page_number,
            page_type,
            item_count: 0,
            next_page: 0,
            free_offset: PAGE_HEADER_SIZE as u16,
            data,
        }
    }

    /// Returns a reference to the full raw page data.
    pub fn data(&self) -> &[u8; PAGE_SIZE] {
        &self.data
    }
    /// Returns a mutable reference to the full raw page data.
    pub fn data_mut(&mut self) -> &mut [u8; PAGE_SIZE] {
        &mut self.data
    }
    /// Returns a slice of the payload region (after the header).
    pub fn payload(&self) -> &[u8] {
        &self.data[PAGE_HEADER_SIZE..]
    }
    /// Returns a mutable slice of the payload region.
    pub fn payload_mut(&mut self) -> &mut [u8] {
        &mut self.data[PAGE_HEADER_SIZE..]
    }
    /// Returns the number of free bytes remaining in the page.
    pub fn free_space(&self) -> usize {
        PAGE_SIZE - self.free_offset as usize
    }
    /// Returns true if at least `n` bytes of free space remain.
    pub fn has_space(&self, n: usize) -> bool {
        self.free_space() >= n
    }

    /// Appends `bytes` to the page's payload area.
    /// Returns the offset where the data was written, or `None` if insufficient space.
    pub fn alloc_payload(&mut self, bytes: &[u8]) -> Option<u16> {
        if !self.has_space(bytes.len()) {
            return None;
        }
        let offset = self.free_offset;
        let end = offset as usize + bytes.len();
        self.data[offset as usize..end].copy_from_slice(bytes);
        self.free_offset = end as u16;
        self.item_count += 1;
        self.data[2..4].copy_from_slice(&self.item_count.to_be_bytes());
        self.data[8..12].copy_from_slice(&(self.free_offset as u32).to_be_bytes());
        Some(offset)
    }

    /// Recomputes and stores the checksum over the page header.
    pub fn update_checksum(&mut self) {
        let checksum = compute_checksum(&self.data[0..12]);
        self.data[12..16].copy_from_slice(&checksum.to_be_bytes());
    }

    /// Returns true if the stored checksum matches the computed checksum.
    pub fn verify_checksum(&self) -> bool {
        let stored =
            u32::from_be_bytes([self.data[12], self.data[13], self.data[14], self.data[15]]);
        let computed = compute_checksum(&self.data[0..12]);
        stored == computed
    }

    /// Writes the in-memory header fields back into the raw data buffer and updates the checksum.
    pub fn sync_header_to_data(&mut self) {
        self.data[0] = self.page_type as u8;
        self.data[2..4].copy_from_slice(&self.item_count.to_be_bytes());
        self.data[4..8].copy_from_slice(&self.next_page.to_be_bytes());
        self.data[8..12].copy_from_slice(&(self.free_offset as u32).to_be_bytes());
        self.update_checksum();
    }

    /// Parses the raw data buffer and populates the in-memory header fields.
    pub fn load_header_from_data(&mut self) -> Result<()> {
        self.page_type = PageType::from_byte(self.data[0])?;
        self.item_count = u16::from_be_bytes([self.data[2], self.data[3]]);
        self.next_page =
            u32::from_be_bytes([self.data[4], self.data[5], self.data[6], self.data[7]]);
        self.free_offset = u16::from_be_bytes([self.data[8], self.data[9]]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_new() {
        let page = Page::new(5, PageType::BTreeLeaf);
        assert_eq!(page.page_number, 5);
        assert_eq!(page.page_type, PageType::BTreeLeaf);
        assert_eq!(page.item_count, 0);
        assert!(page.verify_checksum());
    }

    #[test]
    fn test_page_alloc_payload() {
        let mut page = Page::new(0, PageType::BTreeLeaf);
        let offset = page.alloc_payload(b"hello").unwrap();
        assert_eq!(offset, PAGE_HEADER_SIZE as u16);
    }

    #[test]
    fn test_page_free_space() {
        let mut page = Page::new(0, PageType::BTreeLeaf);
        assert_eq!(page.free_space(), MAX_PAYLOAD);
        page.alloc_payload(&[0u8; 100]).unwrap();
        assert_eq!(page.free_space(), MAX_PAYLOAD - 100);
    }

    #[test]
    fn test_page_checksum_roundtrip() {
        let mut page = Page::new(0, PageType::BTreeLeaf);
        page.alloc_payload(b"test data");
        page.sync_header_to_data();
        assert!(page.verify_checksum());
    }

    #[test]
    fn test_page_type_from_byte() {
        assert_eq!(PageType::from_byte(0).unwrap(), PageType::FileHeader);
        assert_eq!(PageType::from_byte(2).unwrap(), PageType::BTreeLeaf);
        assert!(PageType::from_byte(99).is_err());
    }

    #[test]
    fn test_page_full_no_alloc() {
        let mut page = Page::new(0, PageType::BTreeLeaf);
        let big = vec![0u8; MAX_PAYLOAD + 1];
        assert!(page.alloc_payload(&big).is_none());
    }
}
