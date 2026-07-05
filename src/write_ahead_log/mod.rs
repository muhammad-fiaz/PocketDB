//! Write-Ahead Log (WAL) for crash recovery and ACID durability.
pub mod wal_recovery;
pub mod wal_writer;
/// The recovery result returned by WAL recovery.
pub use wal_recovery::RecoveryResult;
pub use wal_recovery::WalRecovery;
pub use wal_writer::WalWriter;
