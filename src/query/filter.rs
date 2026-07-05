//! Filter expressions — comparison, logical, element, and string operators for querying documents.
use crate::document::{Document, PocketValue};

/// A composable filter expression for querying documents.
#[derive(Debug, Clone)]
pub enum Filter {
    /// Equal to comparison.
    Eq(String, PocketValue),
    /// Not equal to comparison.
    Ne(String, PocketValue),
    /// Greater than comparison.
    Gt(String, PocketValue),
    /// Greater than or equal to comparison.
    Gte(String, PocketValue),
    /// Less than comparison.
    Lt(String, PocketValue),
    /// Less than or equal to comparison.
    Lte(String, PocketValue),
    /// Value is in a list of values.
    In(String, Vec<PocketValue>),
    /// Value is not in a list of values.
    Nin(String, Vec<PocketValue>),
    /// Logical AND of two filters.
    And(Box<Filter>, Box<Filter>),
    /// Logical OR of two filters.
    Or(Box<Filter>, Box<Filter>),
    /// Logical NOT of a filter.
    Not(Box<Filter>),
    /// Logical NOR of two filters.
    Nor(Box<Filter>, Box<Filter>),
    /// Checks whether a field exists or not.
    Exists(String, bool),
    /// Checks the BSON type of a field.
    TypeIs(String, String),
    /// Regular expression match on a string field.
    Regex(String, String),
    /// Array contains all specified values.
    All(String, Vec<PocketValue>),
    /// Array has exactly the specified number of elements.
    Size(String, usize),
    /// String starts with a given prefix.
    StartsWith(String, String),
    /// String ends with a given suffix.
    EndsWith(String, String),
    /// Array contains a value, or string contains a substring.
    Contains(String, PocketValue),
    /// Matches documents where an array field contains at least one element matching all sub-criteria.
    ElemMatch(String, Vec<Filter>),
    /// Always matches any document.
    AlwaysTrue,
}

impl Filter {
    /// Creates an equality filter for the given field and value.
    pub fn eq(field: &str, value: PocketValue) -> Self {
        Filter::Eq(field.to_string(), value)
    }
    /// Creates a not-equal filter for the given field and value.
    pub fn ne(field: &str, value: PocketValue) -> Self {
        Filter::Ne(field.to_string(), value)
    }
    /// Creates a greater-than filter for the given field and value.
    pub fn gt(field: &str, value: PocketValue) -> Self {
        Filter::Gt(field.to_string(), value)
    }
    /// Creates a greater-than-or-equal filter for the given field and value.
    pub fn gte(field: &str, value: PocketValue) -> Self {
        Filter::Gte(field.to_string(), value)
    }
    /// Creates a less-than filter for the given field and value.
    pub fn lt(field: &str, value: PocketValue) -> Self {
        Filter::Lt(field.to_string(), value)
    }
    /// Creates a less-than-or-equal filter for the given field and value.
    pub fn lte(field: &str, value: PocketValue) -> Self {
        Filter::Lte(field.to_string(), value)
    }
    /// Creates an in-list filter for the given field and values.
    pub fn in_list(field: &str, values: Vec<PocketValue>) -> Self {
        Filter::In(field.to_string(), values)
    }
    /// Creates a not-in-list filter for the given field and values.
    pub fn nin(field: &str, values: Vec<PocketValue>) -> Self {
        Filter::Nin(field.to_string(), values)
    }
    /// Creates a logical AND of two filters.
    pub fn and(left: Filter, right: Filter) -> Self {
        Filter::And(Box::new(left), Box::new(right))
    }
    /// Creates a logical OR of two filters.
    pub fn or(left: Filter, right: Filter) -> Self {
        Filter::Or(Box::new(left), Box::new(right))
    }
    /// Creates a logical NOT of a filter.
    #[allow(clippy::should_implement_trait)]
    pub fn not(inner: Filter) -> Self {
        Filter::Not(Box::new(inner))
    }
    /// Creates an existence filter for the given field.
    pub fn exists(field: &str, should_exist: bool) -> Self {
        Filter::Exists(field.to_string(), should_exist)
    }
    /// Creates a type-check filter for the given field.
    pub fn type_is(field: &str, type_name: &str) -> Self {
        Filter::TypeIs(field.to_string(), type_name.to_string())
    }
    /// Creates a regex filter for the given field and pattern.
    pub fn regex(field: &str, pattern: &str) -> Self {
        Filter::Regex(field.to_string(), pattern.to_string())
    }
    /// Creates an all-values-in-array filter for the given field.
    pub fn all(field: &str, values: Vec<PocketValue>) -> Self {
        Filter::All(field.to_string(), values)
    }
    /// Creates an array size filter for the given field.
    pub fn size(field: &str, size: usize) -> Self {
        Filter::Size(field.to_string(), size)
    }
    /// Creates a starts-with string filter for the given field.
    pub fn starts_with(field: &str, prefix: &str) -> Self {
        Filter::StartsWith(field.to_string(), prefix.to_string())
    }
    /// Creates an ends-with string filter for the given field.
    pub fn ends_with(field: &str, suffix: &str) -> Self {
        Filter::EndsWith(field.to_string(), suffix.to_string())
    }
    /// Creates a contains filter for the given field (array or string).
    pub fn contains(field: &str, value: PocketValue) -> Self {
        Filter::Contains(field.to_string(), value)
    }
    /// Creates an $elemMatch filter.
    pub fn elem_match(field: &str, filters: Vec<Filter>) -> Self {
        Filter::ElemMatch(field.to_string(), filters)
    }
    /// Creates a filter that always matches any document.
    pub fn always_true() -> Self {
        Filter::AlwaysTrue
    }

    /// Returns `true` if the given document matches this filter.
    pub fn matches(&self, doc: &Document) -> bool {
        match self {
            Filter::Eq(field, value) => {
                if field == "_id" {
                    match value {
                        PocketValue::ObjectId(oid) => doc.id() == oid,
                        PocketValue::String(s) => doc.id().to_hex() == *s,
                        _ => false,
                    }
                } else {
                    doc.get(field) == Some(value)
                }
            }
            Filter::Ne(field, value) => {
                if field == "_id" {
                    match value {
                        PocketValue::ObjectId(oid) => doc.id() != oid,
                        PocketValue::String(s) => doc.id().to_hex() != *s,
                        _ => true,
                    }
                } else {
                    doc.get(field) != Some(value)
                }
            }
            Filter::Gt(field, value) => doc.get(field).is_some_and(|v| v > value),
            Filter::Gte(field, value) => doc.get(field).is_some_and(|v| v >= value),
            Filter::Lt(field, value) => doc.get(field).is_some_and(|v| v < value),
            Filter::Lte(field, value) => doc.get(field).is_some_and(|v| v <= value),
            Filter::In(field, values) => doc.get(field).is_some_and(|v| values.contains(v)),
            Filter::Nin(field, values) => doc.get(field).is_none_or(|v| !values.contains(v)),
            Filter::And(left, right) => left.matches(doc) && right.matches(doc),
            Filter::Or(left, right) => left.matches(doc) || right.matches(doc),
            Filter::Not(inner) => !inner.matches(doc),
            Filter::Nor(left, right) => !left.matches(doc) && !right.matches(doc),
            Filter::Exists(field, should_exist) => doc.contains(field) == *should_exist,
            Filter::TypeIs(field, type_name) => doc
                .get(field)
                .is_some_and(|v| v.type_name() == type_name.as_str()),
            Filter::Regex(field, pattern) => doc
                .get(field)
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.to_lowercase().contains(&pattern.to_lowercase())),
            Filter::All(field, values) => doc
                .get(field)
                .and_then(|v| v.as_array())
                .is_some_and(|arr| values.iter().all(|v| arr.contains(v))),
            Filter::Size(field, size) => doc
                .get(field)
                .and_then(|v| v.as_array())
                .is_some_and(|arr| arr.len() == *size),
            Filter::StartsWith(field, prefix) => doc
                .get(field)
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.starts_with(prefix.as_str())),
            Filter::EndsWith(field, suffix) => doc
                .get(field)
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.ends_with(suffix.as_str())),
            Filter::Contains(field, value) => {
                if let Some(arr) = doc.get(field).and_then(|v| v.as_array()) {
                    arr.contains(value)
                } else if let Some(s) = doc.get(field).and_then(|v| v.as_str()) {
                    value.as_str().is_some_and(|substr| s.contains(substr))
                } else {
                    false
                }
            }
            Filter::ElemMatch(field, sub_filters) => doc
                .get(field)
                .and_then(|v| v.as_array())
                .is_some_and(|arr| {
                    arr.iter().any(|elem| {
                        sub_filters.iter().all(|f| match f {
                            Filter::Gt(f_name, val) => {
                                if f_name == "_elem" {
                                    elem > val
                                } else {
                                    true
                                }
                            }
                            Filter::Gte(f_name, val) => {
                                if f_name == "_elem" {
                                    elem >= val
                                } else {
                                    true
                                }
                            }
                            Filter::Lt(f_name, val) => {
                                if f_name == "_elem" {
                                    elem < val
                                } else {
                                    true
                                }
                            }
                            Filter::Lte(f_name, val) => {
                                if f_name == "_elem" {
                                    elem <= val
                                } else {
                                    true
                                }
                            }
                            Filter::Eq(f_name, val) => {
                                if f_name == "_elem" {
                                    elem == val
                                } else {
                                    true
                                }
                            }
                            Filter::Ne(f_name, val) => {
                                if f_name == "_elem" {
                                    elem != val
                                } else {
                                    true
                                }
                            }
                            _ => {
                                let mut wrapper = Document::new();
                                wrapper.set("_elem", elem.clone());
                                f.matches(&wrapper)
                            }
                        })
                    })
                }),
            Filter::AlwaysTrue => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_doc(fields: Vec<(&str, PocketValue)>) -> Document {
        let mut doc = Document::new();
        for (k, v) in fields {
            doc.set(k, v);
        }
        doc
    }

    #[test]
    fn test_eq_match() {
        let f = Filter::eq("name", PocketValue::String("Alice".to_string()));
        let doc = make_doc(vec![("name", PocketValue::String("Alice".to_string()))]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_eq_no_match() {
        let f = Filter::eq("name", PocketValue::String("Alice".to_string()));
        let doc = make_doc(vec![("name", PocketValue::String("Bob".to_string()))]);
        assert!(!f.matches(&doc));
    }

    #[test]
    fn test_gt() {
        let f = Filter::gt("age", PocketValue::Int(18));
        let doc = make_doc(vec![("age", PocketValue::Int(25))]);
        assert!(f.matches(&doc));
        let doc2 = make_doc(vec![("age", PocketValue::Int(15))]);
        assert!(!f.matches(&doc2));
    }

    #[test]
    fn test_and() {
        let f = Filter::and(
            Filter::gt("age", PocketValue::Int(18)),
            Filter::eq("active", PocketValue::Bool(true)),
        );
        let doc = make_doc(vec![
            ("age", PocketValue::Int(25)),
            ("active", PocketValue::Bool(true)),
        ]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_or() {
        let f = Filter::or(
            Filter::eq("role", PocketValue::String("admin".to_string())),
            Filter::eq("role", PocketValue::String("superadmin".to_string())),
        );
        let doc = make_doc(vec![("role", PocketValue::String("admin".to_string()))]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_exists() {
        let f = Filter::exists("email", true);
        let doc = make_doc(vec![("email", PocketValue::String("a@b.com".to_string()))]);
        assert!(f.matches(&doc));
        let doc2 = Document::new();
        assert!(!f.matches(&doc2));
    }

    #[test]
    fn test_in() {
        let f = Filter::in_list(
            "color",
            vec![
                PocketValue::String("red".to_string()),
                PocketValue::String("blue".to_string()),
            ],
        );
        let doc = make_doc(vec![("color", PocketValue::String("red".to_string()))]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_size() {
        let f = Filter::size("tags", 2);
        let doc = make_doc(vec![(
            "tags",
            PocketValue::Array(vec![
                PocketValue::String("a".to_string()),
                PocketValue::String("b".to_string()),
            ]),
        )]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_always_true() {
        let f = Filter::always_true();
        assert!(f.matches(&Document::new()));
    }

    #[test]
    fn test_not() {
        let f = Filter::not(Filter::eq("x", PocketValue::Int(1)));
        let doc = make_doc(vec![("x", PocketValue::Int(2))]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_ne() {
        let f = Filter::ne("x", PocketValue::Int(1));
        let doc = make_doc(vec![("x", PocketValue::Int(2))]);
        assert!(f.matches(&doc));
        let doc2 = make_doc(vec![("x", PocketValue::Int(1))]);
        assert!(!f.matches(&doc2));
    }

    #[test]
    fn test_starts_with() {
        let f = Filter::starts_with("name", "Al");
        let doc = make_doc(vec![("name", PocketValue::String("Alice".to_string()))]);
        assert!(f.matches(&doc));
    }

    #[test]
    fn test_ends_with() {
        let f = Filter::ends_with("name", "ce");
        let doc = make_doc(vec![("name", PocketValue::String("Alice".to_string()))]);
        assert!(f.matches(&doc));
    }
}
