//! WAL writer — appends committed intent records to the WAL file.

use crate::error::{PocketError, Result};
use crate::shared::compute_checksum;
use crate::storage::page::{PAGE_SIZE, Page};
use parking_lot::Mutex;
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// WAL frame types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WalFrameType {
    /// A frame containing a page write transaction operation.
    PageWrite = 1,
    /// A frame marking the beginning of a transaction.
    TxBegin = 2,
    /// A frame marking the commit of a transaction.
    TxCommit = 3,
    /// A frame marking the rollback of a transaction.
    TxRollback = 4,
}

impl WalFrameType {
    /// Converts a raw byte to a `WalFrameType`.
    pub fn from_byte(b: u8) -> Result<Self> {
        match b {
            1 => Ok(WalFrameType::PageWrite),
            2 => Ok(WalFrameType::TxBegin),
            3 => Ok(WalFrameType::TxCommit),
            4 => Ok(WalFrameType::TxRollback),
            _ => Err(PocketError::WalError(format!("Unknown frame type: {b}"))),
        }
    }
}

/// The size in bytes of a WAL frame header.
pub const WAL_FRAME_HEADER_SIZE: usize = 21;

/// WAL writer — manages appending frames to the WAL file.
pub struct WalWriter {
    path: PathBuf,
    writer: Mutex<BufWriter<File>>,
    sequence: AtomicU64,
    tx_id: parking_lot::RwLock<u32>,
}

impl WalWriter {
    /// Opens or creates a WAL file at the given path.
    pub fn open(path: impl AsRef<Path>) -> Result<Arc<Self>> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(&path)?;
        let file_len = file.metadata()?.len();
        let initial_seq = file_len / (WAL_FRAME_HEADER_SIZE as u64 + PAGE_SIZE as u64);
        Ok(Arc::new(WalWriter {
            path,
            writer: Mutex::new(BufWriter::new(file)),
            sequence: AtomicU64::new(initial_seq),
            tx_id: parking_lot::RwLock::new(0),
        }))
    }

    fn write_frame(
        &self,
        frame_type: WalFrameType,
        page_number: u32,
        page_data: Option<&[u8; PAGE_SIZE]>,
        tx_id: u32,
    ) -> Result<u64> {
        let seq = self.sequence.fetch_add(1, Ordering::SeqCst);
        let mut header = [0u8; WAL_FRAME_HEADER_SIZE];
        header[0] = frame_type as u8;
        header[1..9].copy_from_slice(&seq.to_be_bytes());
        header[9..13].copy_from_slice(&tx_id.to_be_bytes());
        header[13..17].copy_from_slice(&page_number.to_be_bytes());
        let mut checksum = compute_checksum(&header[0..17]);
        if let Some(data) = page_data {
            checksum = checksum.wrapping_add(compute_checksum(data));
        }
        header[17..21].copy_from_slice(&checksum.to_be_bytes());
        let mut writer = self.writer.lock();
        writer.write_all(&header)?;
        if let Some(data) = page_data {
            writer.write_all(data)?;
        }
        writer.flush()?;
        Ok(seq)
    }

    /// Begins a new transaction, returning its unique ID.
    pub fn begin_transaction(&self) -> Result<u32> {
        let mut tx_id = self.tx_id.write();
        *tx_id += 1;
        let id = *tx_id;
        self.write_frame(WalFrameType::TxBegin, 0, None, id)?;
        Ok(id)
    }

    /// Commits the given transaction, syncing the WAL to disk.
    pub fn commit_transaction(&self, tx_id: u32) -> Result<()> {
        self.write_frame(WalFrameType::TxCommit, 0, None, tx_id)?;
        self.sync()?;
        Ok(())
    }

    /// Rolls back the given transaction without applying changes.
    pub fn rollback_transaction(&self, tx_id: u32) -> Result<()> {
        self.write_frame(WalFrameType::TxRollback, 0, None, tx_id)?;
        Ok(())
    }

    /// Writes a page frame to the WAL, returning the frame sequence number.
    pub fn write_page(&self, page: &Page, tx_id: u32) -> Result<u64> {
        self.write_frame(
            WalFrameType::PageWrite,
            page.page_number as u32,
            Some(page.data()),
            tx_id,
        )
    }

    /// Flushes and syncs the WAL file to durable storage.
    pub fn sync(&self) -> Result<()> {
        let mut writer = self.writer.lock();
        writer.flush()?;
        writer.get_ref().sync_all().map_err(PocketError::Io)
    }

    /// Returns the current WAL frame sequence number.
    pub fn sequence(&self) -> u64 {
        self.sequence.load(Ordering::SeqCst)
    }
    /// Returns the path to the WAL file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Removes the WAL file from disk.
    pub fn remove(&self) -> Result<()> {
        drop(self.writer.lock());
        std::fs::remove_file(&self.path).map_err(PocketError::Io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_wal_begin_commit() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.pdb-wal");
        let wal = WalWriter::open(&path).unwrap();
        let tx_id = wal.begin_transaction().unwrap();
        assert_eq!(tx_id, 1);
        wal.commit_transaction(tx_id).unwrap();
        assert!(wal.sequence() > 0);
    }

    #[test]
    fn test_wal_frame_type_roundtrip() {
        assert_eq!(WalFrameType::from_byte(1).unwrap(), WalFrameType::PageWrite);
        assert_eq!(WalFrameType::from_byte(2).unwrap(), WalFrameType::TxBegin);
        assert_eq!(WalFrameType::from_byte(3).unwrap(), WalFrameType::TxCommit);
        assert!(WalFrameType::from_byte(99).is_err());
    }
}
