//! High-level storage engine — coordinates pager, freelist, and page management.

use super::file_format::FileHeader;
use super::freelist::Freelist;
use super::page::{Page, PageType};
use super::pager::Pager;
use crate::error::Result;
use std::path::Path;
use std::sync::Arc;

/// The storage engine — central coordinator for all disk I/O.
pub struct StorageEngine {
    pub(crate) pager: Arc<Pager>,
    pub(crate) freelist: Freelist,
    pub(crate) header: parking_lot::RwLock<FileHeader>,
}

impl StorageEngine {
    /// Opens or creates a database at the given path.
    /// Initializes the file header, pager, and freelist.
    pub fn open(path: impl AsRef<Path>) -> Result<Arc<Self>> {
        let pager = Pager::open(path)?;
        let page_count = pager.page_count();

        let header = if page_count == 0 {
            let mut hdr = FileHeader::new();
            pager.allocate_page()?;
            pager.allocate_page()?;
            hdr.total_pages = 2;
            hdr.catalog_root = 1;
            // Write file header into the PAYLOAD region of page 0 (after the 16-byte page header)
            // This avoids collision with sync_header_to_data() which owns bytes 0–15.
            let header_bytes = hdr.to_bytes();
            let mut header_page = Page::new(0, PageType::FileHeader);
            let payload = header_page.payload_mut();
            let len = header_bytes.len().min(payload.len());
            payload[..len].copy_from_slice(&header_bytes[..len]);
            header_page.sync_header_to_data();
            pager.write_page(&header_page)?;
            let catalog_page = Page::new(1, PageType::Catalog);
            pager.write_page(&catalog_page)?;
            pager.sync()?;
            hdr
        } else {
            let header_page = pager.read_page(0)?;
            // Read file header from the payload region of page 0
            FileHeader::from_bytes(header_page.payload())?
        };

        let freelist = if header.freelist_head > 0 {
            Freelist::load(&pager, header.freelist_head)?
        } else {
            Freelist::new()
        };

        Ok(Arc::new(StorageEngine {
            pager,
            freelist,
            header: parking_lot::RwLock::new(header),
        }))
    }

    /// Reads a page from the database by page number.
    pub fn read_page(&self, page_number: u64) -> Result<Page> {
        self.pager.read_page(page_number)
    }
    /// Writes a page to the database.
    pub fn write_page(&self, page: &Page) -> Result<()> {
        self.pager.write_page(page)
    }

    /// Allocates a page, reusing a free page if available, otherwise appending a new one.
    pub fn allocate_page(&self) -> Result<u64> {
        if let Some(free_page) = self.freelist.pop() {
            return Ok(free_page);
        }
        let page_number = self.pager.allocate_page()?;
        self.update_total_pages();
        Ok(page_number)
    }

    /// Marks a page as free for future reuse.
    pub fn free_page(&self, page_number: u64) -> Result<()> {
        self.freelist.add(page_number);
        Ok(())
    }

    /// Returns a reference to the file header (thread-safe via RwLock).
    pub fn header(&self) -> &parking_lot::RwLock<FileHeader> {
        &self.header
    }
    /// Returns the total number of pages in the database file.
    pub fn page_count(&self) -> u64 {
        self.pager.page_count()
    }
    /// Returns the number of free pages available for reuse.
    pub fn free_page_count(&self) -> usize {
        self.freelist.count()
    }
    /// Flushes all buffered writes to disk.
    pub fn sync(&self) -> Result<()> {
        self.pager.sync()
    }
    /// Returns the size of the database file in bytes.
    pub fn file_size(&self) -> Result<u64> {
        self.pager.file_size()
    }

    /// Updates the total_pages field in the file header to match the pager's page count.
    fn update_total_pages(&self) {
        let mut header = self.header.write();
        header.total_pages = self.pager.page_count() as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_storage_engine_new_database() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let engine = StorageEngine::open(&path).unwrap();
        assert_eq!(engine.page_count(), 2);
    }

    #[test]
    fn test_storage_engine_allocate_and_read() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let engine = StorageEngine::open(&path).unwrap();
        let page_num = engine.allocate_page().unwrap();
        let mut page = Page::new(page_num, PageType::BTreeLeaf);
        page.alloc_payload(b"test data");
        engine.write_page(&page).unwrap();
        let read_back = engine.read_page(page_num).unwrap();
        assert_eq!(read_back.page_number, page_num);
    }

    #[test]
    fn test_storage_engine_free_and_reuse() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let engine = StorageEngine::open(&path).unwrap();
        let p1 = engine.allocate_page().unwrap();
        let _p2 = engine.allocate_page().unwrap();
        engine.free_page(p1).unwrap();
        assert_eq!(engine.free_page_count(), 1);
        let p3 = engine.allocate_page().unwrap();
        assert_eq!(p3, p1);
        assert_eq!(engine.free_page_count(), 0);
    }
}
