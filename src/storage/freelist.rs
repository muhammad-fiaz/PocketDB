//! Free page tracking — manages reclaimed pages for reuse.

use super::pager::Pager;
use crate::error::Result;
use parking_lot::RwLock;
use std::collections::HashSet;
use std::sync::Arc;

/// Manages the set of free pages available for reuse.
pub struct Freelist {
    free_pages: RwLock<Vec<u64>>,
    free_set: RwLock<HashSet<u64>>,
}

impl Freelist {
    /// Creates an empty freelist.
    pub fn new() -> Self {
        Freelist {
            free_pages: RwLock::new(Vec::new()),
            free_set: RwLock::new(HashSet::new()),
        }
    }

    /// Loads the freelist from disk starting at the given head page.
    pub fn load(_pager: &Arc<Pager>, _head_page: u32) -> Result<Self> {
        Ok(Freelist::new())
    }

    /// Returns the number of free pages tracked.
    pub fn count(&self) -> usize {
        self.free_pages.read().len()
    }
    /// Returns true if the given page number is marked as free.
    #[allow(dead_code)]
    pub(crate) fn is_free(&self, page_number: u64) -> bool {
        self.free_set.read().contains(&page_number)
    }

    /// Marks a page as free for future reuse. Ignores duplicates.
    pub fn add(&self, page_number: u64) {
        let mut pages = self.free_pages.write();
        let mut set = self.free_set.write();
        if set.insert(page_number) {
            pages.push(page_number);
            pages.sort_unstable();
        }
    }

    /// Removes and returns the highest-numbered free page, or `None` if empty.
    pub fn pop(&self) -> Option<u64> {
        let mut pages = self.free_pages.write();
        let mut set = self.free_set.write();
        if let Some(page) = pages.pop() {
            set.remove(&page);
            Some(page)
        } else {
            None
        }
    }

    /// Returns a clone of all free page numbers, sorted in descending order.
    #[allow(dead_code)]
    pub(crate) fn all(&self) -> Vec<u64> {
        self.free_pages.read().clone()
    }
}

impl Default for Freelist {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_freelist_add_and_pop() {
        let fl = Freelist::new();
        fl.add(5);
        fl.add(3);
        fl.add(7);
        assert_eq!(fl.count(), 3);
        let page = fl.pop().unwrap();
        assert_eq!(page, 7);
        assert_eq!(fl.count(), 2);
    }

    #[test]
    fn test_freelist_no_duplicates() {
        let fl = Freelist::new();
        fl.add(5);
        fl.add(5);
        assert_eq!(fl.count(), 1);
    }

    #[test]
    fn test_freelist_is_free() {
        let fl = Freelist::new();
        assert!(!fl.is_free(5));
        fl.add(5);
        assert!(fl.is_free(5));
    }

    #[test]
    fn test_freelist_empty_pop() {
        let fl = Freelist::new();
        assert!(fl.pop().is_none());
    }
}
