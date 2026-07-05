//! Database configuration builder.
use crate::error::Result;
use std::path::{Path, PathBuf};

/// Synchronization mode for WAL commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyncMode {
    /// Fsync on every commit (safest, slightly slower).
    #[default]
    Normal,
    /// No fsync (fastest, data may be lost on crash).
    Off,
}

/// Configuration builder for Database::open.
pub struct DatabaseConfig {
    /// Path to the database file.
    pub(crate) path: PathBuf,
    /// Cache size in megabytes.
    pub(crate) cache_size_mb: usize,
    /// Page size in bytes.
    pub(crate) page_size: u32,
    /// WAL sync mode.
    pub(crate) sync_mode: SyncMode,
    /// WAL checkpoint threshold in bytes.
    pub(crate) checkpoint_threshold: u64,
}

impl DatabaseConfig {
    /// Creates a new configuration with the given path and default settings.
    pub fn new(path: impl AsRef<Path>) -> Self {
        DatabaseConfig {
            path: path.as_ref().to_path_buf(),
            cache_size_mb: 64,
            page_size: 4096,
            sync_mode: SyncMode::Normal,
            checkpoint_threshold: 1000,
        }
    }

    /// Sets the cache size in megabytes.
    pub fn cache_size_mb(mut self, mb: usize) -> Self {
        self.cache_size_mb = mb;
        self
    }
    /// Sets the page size in bytes.
    pub fn page_size(mut self, size: u32) -> Self {
        self.page_size = size;
        self
    }
    /// Sets the WAL sync mode.
    pub fn sync_mode(mut self, mode: SyncMode) -> Self {
        self.sync_mode = mode;
        self
    }
    /// Sets the WAL checkpoint threshold.
    pub fn checkpoint_threshold(mut self, threshold: u64) -> Self {
        self.checkpoint_threshold = threshold;
        self
    }

    /// Builds and opens the database with these settings.
    pub fn build(self) -> Result<crate::database::Database> {
        crate::database::Database::open_with_config(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_config_builder() {
        let dir = tempdir().unwrap();
        let db = crate::database::Database::builder(dir.path().join("test.pdb"))
            .cache_size_mb(128)
            .page_size(8192)
            .sync_mode(SyncMode::Off)
            .build()
            .unwrap();
        drop(db);
    }
}
