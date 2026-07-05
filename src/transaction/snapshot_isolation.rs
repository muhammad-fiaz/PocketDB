//! Snapshot isolation — provides consistent reads without blocking writers.

/// A snapshot of the database at a specific point in time.
/// Used for read consistency in transactions.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Transaction ID that created this snapshot.
    pub transaction_id: u32,
    /// Timestamp when the snapshot was taken.
    pub timestamp: u64,
}

impl Snapshot {
    /// Creates a new snapshot with the current timestamp.
    pub fn new(transaction_id: u32) -> Self {
        Snapshot {
            transaction_id,
            timestamp: crate::shared::current_timestamp_millis(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_creation() {
        let snap = Snapshot::new(1);
        assert_eq!(snap.transaction_id, 1);
        assert!(snap.timestamp > 0);
    }
}
