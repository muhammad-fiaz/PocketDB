//! Database statistics for introspection.

/// Database statistics returned by `db.stats()`.
#[derive(Debug, Clone)]
pub struct DatabaseStats {
    /// Total number of pages in the database file.
    pub page_count: u64,
    /// Number of free (reusable) pages.
    pub free_pages: u64,
    /// Number of collections.
    pub collection_count: u64,
    /// File size in bytes.
    pub file_size: u64,
}

impl std::fmt::Display for DatabaseStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "DatabaseStats {{ pages: {}, free: {}, collections: {}, size: {} bytes }}",
            self.page_count, self.free_pages, self.collection_count, self.file_size
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_display() {
        let stats = DatabaseStats {
            page_count: 10,
            free_pages: 2,
            collection_count: 3,
            file_size: 40960,
        };
        let s = stats.to_string();
        assert!(s.contains("10"));
        assert!(s.contains("3"));
    }
}
