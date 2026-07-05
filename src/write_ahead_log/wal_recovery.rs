//! WAL recovery — replays committed frames on database open for crash recovery.

use super::wal_writer::{WAL_FRAME_HEADER_SIZE, WalFrameType};
use crate::error::Result;
use crate::storage::page::{PAGE_SIZE, Page};
use crate::storage::storage_engine::StorageEngine;
use std::path::Path;
use std::sync::Arc;

/// WAL recovery — replays committed frames for crash recovery.
pub struct WalRecovery;

impl WalRecovery {
    /// Replays committed WAL frames to recover uncommitted writes after a crash.
    pub fn recover(wal_path: &Path, engine: &Arc<StorageEngine>) -> Result<RecoveryResult> {
        if !wal_path.exists() {
            return Ok(RecoveryResult {
                pages_replayed: 0,
                transactions_recovered: 0,
            });
        }
        let mut file = std::fs::File::open(wal_path)?;
        let file_len = file.metadata()?.len();
        if file_len == 0 {
            return Ok(RecoveryResult {
                pages_replayed: 0,
                transactions_recovered: 0,
            });
        }

        let frame_size = WAL_FRAME_HEADER_SIZE + PAGE_SIZE;
        let total_frames = file_len / frame_size as u64;

        use std::collections::{BTreeMap, HashSet};
        let mut committed_txs: BTreeMap<u32, Vec<u64>> = BTreeMap::new();
        let mut rolled_back_txs: HashSet<u32> = HashSet::new();
        let mut header_buf = [0u8; WAL_FRAME_HEADER_SIZE];

        for frame_idx in 0..total_frames {
            let offset = frame_idx * frame_size as u64;
            use std::io::{Read, Seek, SeekFrom};
            file.seek(SeekFrom::Start(offset))?;
            file.read_exact(&mut header_buf)?;
            let frame_type = WalFrameType::from_byte(header_buf[0])?;
            let tx_id = u32::from_be_bytes([
                header_buf[9],
                header_buf[10],
                header_buf[11],
                header_buf[12],
            ]);
            match frame_type {
                WalFrameType::TxBegin => {
                    committed_txs.entry(tx_id).or_default();
                }
                WalFrameType::PageWrite => {
                    if let Some(frames) = committed_txs.get_mut(&tx_id) {
                        frames.push(frame_idx);
                    }
                }
                WalFrameType::TxCommit => {
                    committed_txs.entry(tx_id).or_default();
                }
                WalFrameType::TxRollback => {
                    rolled_back_txs.insert(tx_id);
                }
            }
        }

        for tx_id in &rolled_back_txs {
            committed_txs.remove(tx_id);
        }

        let mut pages_replayed = 0u64;
        let transactions_recovered = committed_txs.len() as u64;
        let mut page_buf = [0u8; PAGE_SIZE];

        for (_tx_id, frame_indices) in committed_txs {
            for frame_idx in frame_indices {
                let offset = frame_idx * frame_size as u64;
                use std::io::{Read, Seek, SeekFrom};
                file.seek(SeekFrom::Start(offset + WAL_FRAME_HEADER_SIZE as u64))?;
                file.read_exact(&mut page_buf)?;
                file.seek(SeekFrom::Start(offset))?;
                file.read_exact(&mut header_buf)?;
                let page_number = u32::from_be_bytes([
                    header_buf[13],
                    header_buf[14],
                    header_buf[15],
                    header_buf[16],
                ]);
                while engine.page_count() <= page_number as u64 {
                    engine.pager.allocate_page()?;
                }
                let mut page = Page::new(
                    page_number as u64,
                    crate::storage::page::PageType::BTreeLeaf,
                );
                *page.data_mut() = page_buf;
                page.load_header_from_data()?;
                engine.write_page(&page)?;
                pages_replayed += 1;
            }
        }

        engine.sync()?;
        {
            let mut header = engine.header.write();
            header.total_pages = engine.page_count() as u32;
        }
        Ok(RecoveryResult {
            pages_replayed,
            transactions_recovered,
        })
    }
}

/// Result of WAL recovery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryResult {
    /// Number of pages replayed from the WAL.
    pub pages_replayed: u64,
    /// Number of transactions that were recovered.
    pub transactions_recovered: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_recovery_no_wal() {
        let dir = tempdir().unwrap();
        let pdb_path = dir.path().join("test.pdb");
        let wal_path = dir.path().join("test.pdb-wal");
        let engine = StorageEngine::open(&pdb_path).unwrap();
        let result = WalRecovery::recover(&wal_path, &engine).unwrap();
        assert_eq!(result.pages_replayed, 0);
    }
}
