//! Sort specification for query results ordering.
use crate::document::{Document, PocketValue};

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    /// Sort in ascending order.
    Asc,
    /// Sort in descending order.
    Desc,
}

/// Convenience alias for sort direction.
pub type Order = SortDirection;

/// A single sort field specification.
#[derive(Debug, Clone)]
pub struct SortField {
    /// The field name to sort by.
    pub field: String,
    /// The sort direction.
    pub direction: SortDirection,
}

impl SortField {
    /// Creates a new sort field with the given direction.
    pub fn new(field: &str, direction: SortDirection) -> Self {
        SortField {
            field: field.to_string(),
            direction,
        }
    }
    /// Creates an ascending sort field.
    pub fn asc(field: &str) -> Self {
        SortField::new(field, SortDirection::Asc)
    }
    /// Creates a descending sort field.
    pub fn desc(field: &str) -> Self {
        SortField::new(field, SortDirection::Desc)
    }
}

/// Sorts a slice of documents in-place by the given sort fields.
pub fn sort_documents(docs: &mut [Document], fields: &[SortField]) {
    docs.sort_by(|a, b| {
        for sf in fields {
            let a_val = a.get(&sf.field);
            let b_val = b.get(&sf.field);
            let ord = match (a_val, b_val) {
                (Some(a), Some(b)) => {
                    PocketValue::partial_cmp_values(a, b).unwrap_or(std::cmp::Ordering::Equal)
                }
                (None, Some(_)) => std::cmp::Ordering::Less,
                (Some(_), None) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            };
            let ord = match sf.direction {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            };
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
        }
        std::cmp::Ordering::Equal
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_asc() {
        let mut docs = vec![Document::new(), Document::new(), Document::new()];
        docs[0].set("val", PocketValue::Int(30));
        docs[1].set("val", PocketValue::Int(10));
        docs[2].set("val", PocketValue::Int(20));
        sort_documents(&mut docs, &[SortField::asc("val")]);
        assert_eq!(docs[0].get("val"), Some(&PocketValue::Int(10)));
        assert_eq!(docs[1].get("val"), Some(&PocketValue::Int(20)));
        assert_eq!(docs[2].get("val"), Some(&PocketValue::Int(30)));
    }

    #[test]
    fn test_sort_desc() {
        let mut docs = vec![Document::new(), Document::new(), Document::new()];
        docs[0].set("val", PocketValue::Int(30));
        docs[1].set("val", PocketValue::Int(10));
        docs[2].set("val", PocketValue::Int(20));
        sort_documents(&mut docs, &[SortField::desc("val")]);
        assert_eq!(docs[0].get("val"), Some(&PocketValue::Int(30)));
    }
}
