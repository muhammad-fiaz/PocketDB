//! CRC32 checksum computation for page integrity and header verification.
//!
//! Uses the `crc32fast` crate for hardware-accelerated CRC32 checksums.
//! Checksums are computed over the page content bytes (excluding the checksum
//! field itself) and stored in page headers and the file header.

/// Computes a CRC32 checksum over the given byte slice.
///
/// The checksum is used to detect corruption in:
/// - File header (page 0)
/// - Individual data pages
/// - WAL frames
///
/// # Arguments
///
/// * `data` - The byte slice to checksum
///
/// # Examples
///
/// ```
/// let data = b"hello world";
/// let checksum = pocketdb::shared::compute_checksum(data);
/// assert!(checksum != 0);
/// ```
pub fn compute_checksum(data: &[u8]) -> u32 {
    crc32fast::hash(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checksum_deterministic() {
        let data = b"test data for checksum";
        let c1 = compute_checksum(data);
        let c2 = compute_checksum(data);
        assert_eq!(c1, c2);
    }

    #[test]
    fn test_checksum_different_data() {
        let c1 = compute_checksum(b"abc");
        let c2 = compute_checksum(b"def");
        assert_ne!(c1, c2);
    }

    #[test]
    fn test_checksum_empty() {
        let c = compute_checksum(b"");
        assert_eq!(c, 0);
    }
}
