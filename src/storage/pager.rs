//! Buffered page I/O — reads and writes fixed-size pages to/from the `.pdb` file.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::RwLock;

use super::page::{PAGE_SIZE, Page, PageType};
use crate::error::{PocketError, Result};

/// Buffered page I/O manager.
pub struct Pager {
    path: PathBuf,
    file: RwLock<File>,
    page_count: RwLock<u64>,
}

impl Pager {
    /// Opens or creates a pager for the given database file path.
    pub fn open(path: impl AsRef<Path>) -> Result<Arc<Self>> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)?;

        let metadata = file.metadata()?;
        let file_len = metadata.len();
        let page_count = if file_len == 0 {
            0
        } else {
            file_len / PAGE_SIZE as u64
        };

        Ok(Arc::new(Pager {
            path,
            file: RwLock::new(file),
            page_count: RwLock::new(page_count),
        }))
    }

    /// Reads a page from disk by its page number.
    pub fn read_page(&self, page_number: u64) -> Result<Page> {
        let pc = *self.page_count.read();
        if page_number >= pc && pc > 0 {
            return Err(PocketError::InvalidPage {
                page_number,
                total_pages: pc,
            });
        }
        let mut buf = [0u8; PAGE_SIZE];
        let mut file = self.file.write();
        file.seek(SeekFrom::Start(page_number * PAGE_SIZE as u64))?;
        file.read_exact(&mut buf)?;
        let mut page = Page::new(page_number, PageType::FileHeader);
        *page.data_mut() = buf;
        page.load_header_from_data()?;
        Ok(page)
    }

    /// Writes a page to disk at its designated offset and flushes the buffer.
    pub fn write_page(&self, page: &Page) -> Result<()> {
        let mut file = self.file.write();
        file.seek(SeekFrom::Start(page.page_number * PAGE_SIZE as u64))?;
        file.write_all(page.data())?;
        file.flush()?;
        Ok(())
    }

    /// Allocates a new zeroed page at the end of the file and returns its number.
    pub fn allocate_page(&self) -> Result<u64> {
        let mut pc = self.page_count.write();
        let page_number = *pc;
        *pc += 1;
        let mut file = self.file.write();
        file.seek(SeekFrom::Start(page_number * PAGE_SIZE as u64))?;
        file.write_all(&[0u8; PAGE_SIZE])?;
        file.flush()?;
        Ok(page_number)
    }

    /// Returns the total number of pages currently in the database file.
    pub fn page_count(&self) -> u64 {
        *self.page_count.read()
    }
    /// Returns the file system path of the database file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Flushes all buffered writes to disk.
    pub fn sync(&self) -> Result<()> {
        let file = self.file.write();
        file.sync_all().map_err(PocketError::Io)
    }

    /// Returns the size of the database file in bytes.
    pub fn file_size(&self) -> Result<u64> {
        let file = self.file.read();
        Ok(file.metadata()?.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_pager_create_and_read() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let pager = Pager::open(&path).unwrap();
        assert_eq!(pager.page_count(), 0);
        let page_num = pager.allocate_page().unwrap();
        assert_eq!(page_num, 0);
        assert_eq!(pager.page_count(), 1);
        let read_back = pager.read_page(0).unwrap();
        assert_eq!(read_back.page_number, 0);
    }

    #[test]
    fn test_pager_write_and_read_page() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let pager = Pager::open(&path).unwrap();
        let mut page = Page::new(0, PageType::BTreeLeaf);
        page.alloc_payload(b"hello world");
        pager.write_page(&page).unwrap();
        let read_back = pager.read_page(0).unwrap();
        assert_eq!(read_back.page_number, 0);
    }

    #[test]
    fn test_pager_invalid_page() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb");
        let pager = Pager::open(&path).unwrap();
        pager.allocate_page().unwrap();
        assert!(pager.read_page(1).is_err());
    }
}
