//! Query builder — fluent API for constructing and executing queries.
use crate::document::Document;
use crate::error::Result;
use crate::query::filter::Filter;
use crate::query::projection::Projection;
use crate::query::sort::{SortField, sort_documents};

/// A fluent query builder for constructing find operations.
pub struct QueryBuilder {
    /// The filter to apply.
    filter: Filter,
    /// The sort fields.
    sort_fields: Vec<SortField>,
    /// Number of documents to skip.
    skip_count: usize,
    /// Maximum number of documents to return.
    limit_count: Option<usize>,
    /// The projection to apply.
    projection: Option<Projection>,
}

impl QueryBuilder {
    /// Creates a new query builder with the given filter.
    pub fn new(filter: Filter) -> Self {
        QueryBuilder {
            filter,
            sort_fields: Vec::new(),
            skip_count: 0,
            limit_count: None,
            projection: None,
        }
    }

    /// Adds a sort field to the query.
    pub fn sort(mut self, field: &str, direction: crate::query::SortDirection) -> Self {
        self.sort_fields.push(SortField::new(field, direction));
        self
    }

    /// Skips the first `n` documents in the result set.
    pub fn skip(mut self, n: usize) -> Self {
        self.skip_count = n;
        self
    }
    /// Limits the result set to `n` documents.
    pub fn limit(mut self, n: usize) -> Self {
        self.limit_count = Some(n);
        self
    }

    /// Adds a projection to the query.
    pub fn project(mut self, projection: Projection) -> Self {
        self.projection = Some(projection);
        self
    }

    /// Executes the query against the given documents and returns matching results.
    pub fn run(&self, docs: &[Document]) -> Result<Vec<Document>> {
        let mut results: Vec<Document> = docs
            .iter()
            .filter(|doc| self.filter.matches(doc))
            .cloned()
            .collect();

        if !self.sort_fields.is_empty() {
            sort_documents(&mut results, &self.sort_fields);
        }

        if self.skip_count > 0 {
            if self.skip_count >= results.len() {
                results.clear();
            } else {
                results = results.split_off(self.skip_count);
            }
        }

        if let Some(limit) = self.limit_count {
            results.truncate(limit);
        }

        if let Some(ref proj) = self.projection {
            results = results.into_iter().map(|doc| proj.apply(&doc)).collect();
        }

        Ok(results)
    }

    /// Returns the count of documents matching the filter (ignoring sort/skip/limit).
    pub fn count(self, docs: &[Document]) -> usize {
        docs.iter().filter(|doc| self.filter.matches(doc)).count()
    }

    /// Returns only the first matching document.
    pub fn find_one(self, docs: &[Document]) -> Option<Document> {
        docs.iter().find(|doc| self.filter.matches(doc)).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PocketValue;
    use crate::query::SortDirection;

    fn test_docs() -> Vec<Document> {
        let mut d1 = Document::new();
        d1.set("name", PocketValue::String("Alice".to_string()));
        d1.set("age", PocketValue::Int(30));
        let mut d2 = Document::new();
        d2.set("name", PocketValue::String("Bob".to_string()));
        d2.set("age", PocketValue::Int(25));
        let mut d3 = Document::new();
        d3.set("name", PocketValue::String("Charlie".to_string()));
        d3.set("age", PocketValue::Int(35));
        vec![d1, d2, d3]
    }

    #[test]
    fn test_query_builder_filter() {
        let docs = test_docs();
        let results = QueryBuilder::new(Filter::gt("age", PocketValue::Int(27)))
            .run(&docs)
            .unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_query_builder_sort_and_limit() {
        let docs = test_docs();
        let results = QueryBuilder::new(Filter::always_true())
            .sort("age", SortDirection::Asc)
            .limit(2)
            .run(&docs)
            .unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].get("age"), Some(&PocketValue::Int(25)));
    }

    #[test]
    fn test_query_builder_skip() {
        let docs = test_docs();
        let results = QueryBuilder::new(Filter::always_true())
            .sort("age", SortDirection::Asc)
            .skip(1)
            .run(&docs)
            .unwrap();
        assert_eq!(results.len(), 2);
    }
}
