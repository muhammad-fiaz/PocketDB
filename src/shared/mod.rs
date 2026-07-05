//! Shared utilities used across the PocketDB engine.
//!
//! Provides timestamp generation and checksum computation, both critical
//! for WAL durability and page integrity verification.

mod checksum;
mod timestamp;

pub use checksum::compute_checksum;
pub use timestamp::{current_timestamp_micros, current_timestamp_millis};
