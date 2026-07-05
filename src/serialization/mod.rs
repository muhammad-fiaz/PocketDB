//! Binary serialization codec for documents, pages, and WAL frames.
//!
//! Uses bincode for compact binary encoding with a version byte prefix
//! to support future format evolution.

pub(crate) mod binary_codec;

pub use binary_codec::{BinaryCodec, CodecVersion};
