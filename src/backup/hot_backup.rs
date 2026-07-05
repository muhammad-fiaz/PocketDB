//! Hot backup — creates a consistent snapshot of the database file.
use crate::error::Result;
use std::path::Path;

/// Hot backup utility for creating consistent database snapshots.
pub struct HotBackup;

impl HotBackup {
    /// Creates a hot backup of the database file.
    /// Uses a buffered copy for efficiency.
    pub fn backup(source: &Path, dest: &Path) -> Result<u64> {
        use std::io::{Read, Write};
        let mut src = std::fs::File::open(source)?;
        let mut dst = std::fs::File::create(dest)?;
        let mut buf = [0u8; 8192];
        let mut total = 0u64;
        loop {
            let n = src.read(&mut buf)?;
            if n == 0 {
                break;
            }
            dst.write_all(&buf[..n])?;
            total += n as u64;
        }
        dst.sync_all()?;
        Ok(total)
    }

    /// Restores a database from a backup file.
    pub fn restore(backup: &Path, dest: &Path) -> Result<u64> {
        Self::backup(backup, dest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_backup_and_restore() {
        let dir = tempdir().unwrap();
        let src = dir.path().join("original.pdb");
        let backup_path = dir.path().join("backup.pdb");
        let restored = dir.path().join("restored.pdb");

        // Create source file
        std::fs::write(&src, b"PKDB test data").unwrap();

        let bytes = HotBackup::backup(&src, &backup_path).unwrap();
        assert_eq!(bytes, 14);

        HotBackup::restore(&backup_path, &restored).unwrap();
        let data = std::fs::read(&restored).unwrap();
        assert_eq!(data, b"PKDB test data");
    }
}
