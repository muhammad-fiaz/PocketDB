//! File header information for external inspection.

/// File header information exposed to users.
#[derive(Debug, Clone)]
pub struct FileHeaderInfo {
    /// Magic bytes identifying the file format.
    pub magic: String,
    /// Format version number.
    pub version: u32,
    /// Page size in bytes.
    pub page_size: u32,
    /// Total number of pages in the file.
    pub total_pages: u32,
    /// Page number of the catalog root.
    pub catalog_root: u32,
}

impl std::fmt::Display for FileHeaderInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "FileHeaderInfo {{ magic: {}, version: {}, page_size: {}, pages: {}, catalog: {} }}",
            self.magic, self.version, self.page_size, self.total_pages, self.catalog_root
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_info_display() {
        let info = FileHeaderInfo {
            magic: "PKDB".to_string(),
            version: 1,
            page_size: 4096,
            total_pages: 10,
            catalog_root: 1,
        };
        let s = info.to_string();
        assert!(s.contains("PKDB"));
    }
}
