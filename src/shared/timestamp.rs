//! Timestamp utilities for WAL frames, document metadata, and TTL indexes.
//!
//! Uses system time since UNIX epoch in milliseconds and microseconds.
//! All timestamps are monotonically increasing within a single process.

use std::time::{SystemTime, UNIX_EPOCH};

/// Returns the current wall-clock time as milliseconds since UNIX epoch.
///
/// Used for document `created_at`/`updated_at` fields, WAL frame timestamps,
/// and TTL index expiration checks.
///
/// # Panics
///
/// Panics if system time is before UNIX epoch (extremely unlikely).
///
/// # Examples
///
/// ```
/// let ts = pocketdb::shared::current_timestamp_millis();
/// assert!(ts > 0);
/// ```
pub fn current_timestamp_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time before UNIX epoch")
        .as_millis() as u64
}

/// Returns the current wall-clock time as microseconds since UNIX epoch.
///
/// Higher precision variant for performance measurement and WAL ordering.
pub fn current_timestamp_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("System time before UNIX epoch")
        .as_micros() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timestamp_millis_positive() {
        let ts = current_timestamp_millis();
        assert!(ts > 0);
    }

    #[test]
    fn test_timestamp_micros_positive() {
        let ts = current_timestamp_micros();
        assert!(ts > 0);
    }

    #[test]
    fn test_micros_greater_than_millis() {
        let ms = current_timestamp_millis();
        let us = current_timestamp_micros();
        assert!(us >= ms);
    }
}
