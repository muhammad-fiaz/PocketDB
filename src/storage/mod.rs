//! Low-level storage engine — pages, pager, file format, and freelist.
//!
//! This module owns all direct interaction with the `.pdb` file on disk.

pub(crate) mod file_format;
pub(crate) mod freelist;
pub(crate) mod page;
pub(crate) mod pager;
pub(crate) mod storage_engine;

pub use file_format::FileHeader;
pub use freelist::Freelist;
pub use page::{PAGE_SIZE, Page, PageType};
pub use pager::Pager;
pub use storage_engine::StorageEngine;
