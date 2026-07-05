//! Collection implementation — CRUD, bulk write, indexing, and aggregation.
use crate::cache::DocumentCache;
use crate::collection::CollectionSchema;
use crate::concurrency::CollectionLockManager;
use crate::document::{Document, ObjectId, PocketValue};
use crate::error::Result;
use crate::index::{IndexManager, IndexSpec};
use crate::query::sort::{SortDirection, SortField, sort_documents};
use crate::query::{AggregationPipeline, ExplainPlan, Filter, ScanType, UpdateExpression};
use crate::storage::storage_engine::StorageEngine;
use std::sync::Arc;

/// Bulk write operation for mixed batch operations.
#[derive(Debug)]
pub enum BulkOp {
    /// Insert a document.
    Insert(Document),
    /// Update the first matching document.
    UpdateOne(Filter, UpdateExpression),
    /// Update all matching documents.
    UpdateMany(Filter, UpdateExpression),
    /// Delete the first matching document.
    DeleteOne(Filter),
    /// Delete all matching documents.
    DeleteMany(Filter),
    /// Replace the first matching document.
    #[allow(dead_code)]
    ReplaceOne(Filter, Document),
}

/// A collection of documents with CRUD operations.
pub struct Collection {
    /// The collection name.
    pub(crate) name: String,
    /// The underlying storage engine.
    #[allow(dead_code)]
    pub(crate) engine: Arc<StorageEngine>,
    /// In-memory document storage.
    pub(crate) documents: parking_lot::RwLock<Vec<Document>>,
    /// Index manager for this collection.
    pub(crate) index_manager: parking_lot::RwLock<IndexManager>,
    /// Document cache for fast lookups.
    pub(crate) cache: parking_lot::Mutex<DocumentCache>,
    /// Per-collection lock manager.
    pub(crate) lock_manager: Arc<CollectionLockManager>,
    /// Optional schema for validating documents on insert.
    pub(crate) schema: parking_lot::RwLock<Option<CollectionSchema>>,
}

impl Collection {
    /// Creates a new collection with the given name.
    pub fn new(
        name: &str,
        engine: Arc<StorageEngine>,
        lock_manager: Arc<CollectionLockManager>,
    ) -> Self {
        Collection {
            name: name.to_string(),
            engine,
            documents: parking_lot::RwLock::new(Vec::new()),
            index_manager: parking_lot::RwLock::new(IndexManager::new()),
            cache: parking_lot::Mutex::new(DocumentCache::new(1000)),
            lock_manager,
            schema: parking_lot::RwLock::new(None),
        }
    }

    /// Returns the collection name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inserts a single document, returning its generated _id.
    pub fn insert(&self, doc: Document) -> Result<ObjectId> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.insert_inner(doc)
    }

    fn insert_inner(&self, doc: Document) -> Result<ObjectId> {
        // Schema validation
        if let Some(ref schema) = *self.schema.read() {
            schema.validate(&doc)?;
        }
        let id = *doc.id();
        self.documents.write().push(doc.clone());
        self.cache.lock().insert(&doc);
        // Update indexes
        let mut idx_mgr = self.index_manager.write();
        for idx_name in idx_mgr.list_indexes() {
            if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                && let Some(val) = doc.get(&btree.field)
            {
                btree.insert(val.clone(), id)?;
            }
        }
        Ok(id)
    }

    /// Inserts multiple documents atomically.
    pub fn insert_many(&self, docs: Vec<Document>) -> Result<Vec<ObjectId>> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.insert_many_inner(docs)
    }

    fn insert_many_inner(&self, docs: Vec<Document>) -> Result<Vec<ObjectId>> {
        let mut ids = Vec::with_capacity(docs.len());
        let mut idx_mgr = self.index_manager.write();
        for doc in docs {
            let id = *doc.id();
            self.documents.write().push(doc.clone());
            self.cache.lock().insert(&doc);
            // Update indexes
            for idx_name in idx_mgr.list_indexes() {
                if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                    && let Some(val) = doc.get(&btree.field)
                {
                    let _ = btree.insert(val.clone(), id);
                }
            }
            ids.push(id);
        }
        Ok(ids)
    }

    /// Finds all documents matching the filter and returns them as a Vec.
    pub fn find(&self, filter: &Filter) -> Vec<Document> {
        let _lock = self.lock_manager.read_lock(&self.name);
        self.documents
            .read()
            .iter()
            .filter(|doc| filter.matches(doc))
            .cloned()
            .collect()
    }

    /// Returns a query builder for chaining sort/skip/limit on this collection.
    pub fn query(&self, filter: &Filter) -> CollectionQuery<'_> {
        CollectionQuery {
            col: self,
            filter: filter.clone(),
            sort_fields: Vec::new(),
            skip_count: 0,
            limit_count: None,
        }
    }

    /// Finds the first document matching the filter.
    pub fn find_one(&self, filter: &Filter) -> Option<Document> {
        // For _id lookups, check cache first
        if let Filter::Eq(field, value) = filter
            && field == "_id"
            && let PocketValue::ObjectId(oid) = value
            && let Some(cached) = self.cache.lock().get(oid)
        {
            return Some(cached);
        }
        let _lock = self.lock_manager.read_lock(&self.name);
        let docs = self.documents.read();
        docs.iter().find(|doc| filter.matches(doc)).cloned()
    }

    /// Counts documents matching the filter.
    pub fn count(&self, filter: &Filter) -> Result<usize> {
        let _lock = self.lock_manager.read_lock(&self.name);
        let docs = self.documents.read();
        Ok(docs.iter().filter(|doc| filter.matches(doc)).count())
    }

    /// Returns distinct values of a field across matching documents.
    pub fn distinct(&self, field: &str, filter: &Filter) -> Result<Vec<PocketValue>> {
        let _lock = self.lock_manager.read_lock(&self.name);
        let docs = self.documents.read();
        let mut values = Vec::new();
        for doc in docs.iter().filter(|doc| filter.matches(doc)) {
            if let Some(val) = doc.get(field)
                && !values.contains(val)
            {
                values.push(val.clone());
            }
        }
        Ok(values)
    }

    /// Updates the first document matching the filter.
    pub fn update_one(&self, filter: &Filter, update: &UpdateExpression) -> Result<bool> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.update_one_inner(filter, update)
    }

    fn update_one_inner(&self, filter: &Filter, update: &UpdateExpression) -> Result<bool> {
        let mut docs = self.documents.write();
        if let Some(doc) = docs.iter_mut().find(|doc| filter.matches(doc)) {
            update.apply(doc);
            doc.touch();
            self.cache.lock().insert(doc);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Updates all documents matching the filter.
    pub fn update_many(&self, filter: &Filter, update: &UpdateExpression) -> Result<usize> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.update_many_inner(filter, update)
    }

    fn update_many_inner(&self, filter: &Filter, update: &UpdateExpression) -> Result<usize> {
        let mut docs = self.documents.write();
        let mut count = 0;
        for doc in docs.iter_mut() {
            if filter.matches(doc) {
                update.apply(doc);
                doc.touch();
                self.cache.lock().insert(doc);
                count += 1;
            }
        }
        Ok(count)
    }

    /// Replaces the first matching document's body, keeping its _id.
    pub fn replace_one(&self, filter: &Filter, replacement: &Document) -> Result<bool> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.replace_one_inner(filter, replacement)
    }

    fn replace_one_inner(&self, filter: &Filter, replacement: &Document) -> Result<bool> {
        let mut docs = self.documents.write();
        if let Some(idx) = docs.iter().position(|doc| filter.matches(doc)) {
            let old_doc = &docs[idx];
            let old_id = *old_doc.id();
            // Remove old index entries
            {
                let mut idx_mgr = self.index_manager.write();
                for idx_name in idx_mgr.list_indexes() {
                    if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                        && let Some(val) = old_doc.get(&btree.field)
                    {
                        btree.remove(val, &old_id)?;
                    }
                }
            }
            // Replace with new doc preserving _id
            let mut new_doc = replacement.clone();
            new_doc.set_id(old_id);
            new_doc.touch();
            docs[idx] = new_doc.clone();
            // Add new index entries
            {
                let mut idx_mgr = self.index_manager.write();
                for idx_name in idx_mgr.list_indexes() {
                    if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                        && let Some(val) = new_doc.get(&btree.field)
                    {
                        let _ = btree.insert(val.clone(), old_id);
                    }
                }
            }
            self.cache.lock().insert(&new_doc);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Upsert: update if match exists, else insert.
    pub fn upsert(&self, filter: &Filter, doc: &Document) -> Result<ObjectId> {
        let _lock = self.lock_manager.write_lock(&self.name);
        {
            let mut docs = self.documents.write();
            if let Some(existing) = docs.iter_mut().find(|d| filter.matches(d)) {
                let id = *existing.id();
                *existing = doc.clone();
                existing.set_id(id);
                existing.touch();
                return Ok(id);
            }
        }
        self.insert_inner(doc.clone())
    }

    /// Deletes the first document matching the filter.
    pub fn delete_one(&self, filter: &Filter) -> Result<bool> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.delete_one_inner(filter)
    }

    fn delete_one_inner(&self, filter: &Filter) -> Result<bool> {
        let mut docs = self.documents.write();
        if let Some(pos) = docs.iter().position(|doc| filter.matches(doc)) {
            let doc = &docs[pos];
            let id = *doc.id();
            // Remove index entries
            {
                let mut idx_mgr = self.index_manager.write();
                for idx_name in idx_mgr.list_indexes() {
                    if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                        && let Some(val) = doc.get(&btree.field)
                    {
                        btree.remove(val, &id)?;
                    }
                }
            }
            docs.remove(pos);
            self.cache.lock().remove(&id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Deletes all documents matching the filter.
    pub fn delete_many(&self, filter: &Filter) -> Result<usize> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.delete_many_inner(filter)
    }

    fn delete_many_inner(&self, filter: &Filter) -> Result<usize> {
        let mut docs = self.documents.write();
        // Collect ids of docs to remove
        let to_remove: Vec<ObjectId> = docs
            .iter()
            .filter(|doc| filter.matches(doc))
            .map(|doc| *doc.id())
            .collect();
        // Remove index entries
        {
            let mut idx_mgr = self.index_manager.write();
            for id in &to_remove {
                if let Some(doc) = docs.iter().find(|d| d.id() == id) {
                    for idx_name in idx_mgr.list_indexes() {
                        if let Some(btree) = idx_mgr.btree_index_mut(&idx_name)
                            && let Some(val) = doc.get(&btree.field)
                        {
                            let _ = btree.remove(val, id);
                        }
                    }
                }
            }
        }
        let before = docs.len();
        docs.retain(|doc| !filter.matches(doc));
        // Invalidate cache for removed docs
        let mut cache = self.cache.lock();
        for id in &to_remove {
            cache.remove(id);
        }
        Ok(before - docs.len())
    }

    /// Executes a batch of mixed operations atomically.
    pub fn bulk_write(&self, ops: Vec<BulkOp>) -> Result<usize> {
        let _lock = self.lock_manager.write_lock(&self.name);
        let mut count = 0;
        for op in ops {
            match op {
                BulkOp::Insert(doc) => {
                    self.insert_inner(doc)?;
                    count += 1;
                }
                BulkOp::UpdateOne(filter, update) => {
                    if self.update_one_inner(&filter, &update)? {
                        count += 1;
                    }
                }
                BulkOp::UpdateMany(filter, update) => {
                    count += self.update_many_inner(&filter, &update)?;
                }
                BulkOp::DeleteOne(filter) => {
                    if self.delete_one_inner(&filter)? {
                        count += 1;
                    }
                }
                BulkOp::DeleteMany(filter) => {
                    count += self.delete_many_inner(&filter)?;
                }
                BulkOp::ReplaceOne(filter, doc) => {
                    if self.replace_one_inner(&filter, &doc)? {
                        count += 1;
                    }
                }
            }
        }
        Ok(count)
    }

    /// Creates an index on this collection.
    pub fn create_index(&self, spec: IndexSpec) -> Result<()> {
        self.index_manager.write().create_index(spec)
    }

    /// Sweeps all TTL indexes and deletes documents that have expired.
    ///
    /// Returns the number of documents purged. Call this periodically to enforce
    /// TTL-based expiration — for example from a background thread or at startup.
    pub fn sweep_ttl(&self) -> Result<usize> {
        let _lock = self.lock_manager.write_lock(&self.name);
        let expired_ids: Vec<crate::document::ObjectId> = {
            let idx_mgr = self.index_manager.read();
            idx_mgr
                .ttl_indexes()
                .flat_map(|ttl_idx| ttl_idx.expired_documents())
                .collect()
        };
        let purged = expired_ids.len();
        let mut docs = self.documents.write();
        docs.retain(|doc| !expired_ids.contains(doc.id()));
        Ok(purged)
    }

    /// Drops an index by name.
    pub fn drop_index(&self, name: &str) -> Result<()> {
        self.index_manager.write().drop_index(name)
    }

    /// Lists all indexes on this collection.
    pub fn list_indexes(&self) -> Vec<String> {
        self.index_manager.read().list_indexes()
    }

    /// Explains the query plan for a filter.
    pub fn explain(&self, filter: &Filter) -> ExplainPlan {
        let idx_mgr = self.index_manager.read();
        for idx_name in idx_mgr.list_indexes() {
            if let Some(btree) = idx_mgr.btree_index(&idx_name) {
                match filter {
                    Filter::Eq(field, _) if field == &btree.field => {
                        return ExplainPlan::new(
                            &self.name,
                            ScanType::IndexLookup(btree.name.clone()),
                        )
                        .with_index(&btree.name)
                        .with_estimates(1, 1);
                    }
                    _ => {}
                }
            }
        }
        let count = self.documents.read().len() as u64;
        ExplainPlan::new(&self.name, ScanType::FullScan).with_estimates(count, count)
    }

    /// Returns an aggregation pipeline for this collection.
    pub fn aggregate(&self) -> AggregationPipeline {
        AggregationPipeline::new()
    }

    /// Returns all documents (for internal use by aggregation joins).
    pub fn all_documents(&self) -> Vec<Document> {
        self.documents.read().clone()
    }

    /// Returns the document count.
    pub fn len(&self) -> usize {
        self.documents.read().len()
    }
    /// Returns whether the collection is empty.
    pub fn is_empty(&self) -> bool {
        self.documents.read().is_empty()
    }

    /// Sets a schema for validating documents on insert.
    pub fn set_schema(&self, schema: CollectionSchema) {
        *self.schema.write() = Some(schema);
    }

    /// Drops all documents from the collection and clears all indexes.
    pub fn drop_documents(&self) -> Result<()> {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.documents.write().clear();
        self.cache.lock().clear();
        let mut idx_mgr = self.index_manager.write();
        for name in idx_mgr.list_indexes() {
            idx_mgr.drop_index(&name)?;
        }
        Ok(())
    }

    /// Clears all documents without dropping indexes (for transaction rollback).
    pub(crate) fn clear_documents(&self) {
        let _lock = self.lock_manager.write_lock(&self.name);
        self.documents.write().clear();
        self.cache.lock().clear();
    }

    /// Rebuilds all indexes from scratch.
    pub fn reindex(&self) -> Result<()> {
        let _lock = self.lock_manager.write_lock(&self.name);
        let docs = self.documents.read().clone();
        let mut idx_mgr = self.index_manager.write();
        // Clear existing indexes
        for name in idx_mgr.list_indexes() {
            idx_mgr.drop_index(&name)?;
        }
        // Rebuild
        for doc in &docs {
            let id = *doc.id();
            for spec in idx_mgr.list_index_specs() {
                if let Some(btree) = idx_mgr.btree_index_mut(&spec.name)
                    && let Some(val) = doc.get(&btree.field)
                {
                    let _ = btree.insert(val.clone(), id);
                }
                if let Some(hash) = idx_mgr.hash_index_mut(&spec.name)
                    && let Some(val) = doc.get(&hash.field)
                {
                    let _ = hash.insert(val.clone(), id);
                }
            }
        }
        Ok(())
    }
}

/// A chained query on a collection with sort, skip, limit, and projection.
pub struct CollectionQuery<'a> {
    col: &'a Collection,
    filter: Filter,
    sort_fields: Vec<SortField>,
    skip_count: usize,
    limit_count: Option<usize>,
}

impl<'a> CollectionQuery<'a> {
    /// Adds a sort field.
    pub fn sort(mut self, field: &str, direction: SortDirection) -> Self {
        self.sort_fields.push(SortField::new(field, direction));
        self
    }
    /// Skips the first N documents.
    pub fn skip(mut self, n: usize) -> Self {
        self.skip_count = n;
        self
    }
    /// Limits to at most N documents.
    pub fn limit(mut self, n: usize) -> Self {
        self.limit_count = Some(n);
        self
    }
    /// Executes the query and returns matching documents.
    pub fn exec(self) -> Vec<Document> {
        let _lock = self.col.lock_manager.read_lock(&self.col.name);
        let mut docs: Vec<Document> = self
            .col
            .documents
            .read()
            .iter()
            .filter(|doc| self.filter.matches(doc))
            .cloned()
            .collect();
        if !self.sort_fields.is_empty() {
            sort_documents(&mut docs, &self.sort_fields);
        }
        if self.skip_count > 0 {
            docs = docs.into_iter().skip(self.skip_count).collect();
        }
        if let Some(limit) = self.limit_count {
            docs.truncate(limit);
        }
        docs
    }
    /// Returns the count of matching documents.
    pub fn count(self) -> usize {
        let _lock = self.col.lock_manager.read_lock(&self.col.name);
        self.col
            .documents
            .read()
            .iter()
            .filter(|doc| self.filter.matches(doc))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn make_collection() -> Collection {
        let dir = tempdir().unwrap();
        let engine = StorageEngine::open(dir.path().join("test.pdb")).unwrap();
        let lock_mgr = Arc::new(CollectionLockManager::new());
        Collection::new("test", engine, lock_mgr)
    }

    #[test]
    fn test_insert_and_find_one() {
        let col = make_collection();
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        let id = col.insert(doc).unwrap();
        let found = col.find_one(&Filter::eq("_id", PocketValue::ObjectId(id)));
        assert!(found.is_some());
    }

    #[test]
    fn test_count() {
        let col = make_collection();
        for i in 0..5 {
            let mut doc = Document::new();
            doc.set("val", PocketValue::Int(i));
            col.insert(doc).unwrap();
        }
        assert_eq!(col.count(&Filter::always_true()).unwrap(), 5);
        assert_eq!(
            col.count(&Filter::gt("val", PocketValue::Int(2))).unwrap(),
            2
        );
    }

    #[test]
    fn test_update_one() {
        let col = make_collection();
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        doc.set("age", PocketValue::Int(30));
        let id = col.insert(doc).unwrap();

        col.update_one(
            &Filter::eq("_id", PocketValue::ObjectId(id)),
            &UpdateExpression::new().set("age", PocketValue::Int(31)),
        )
        .unwrap();

        let found = col
            .find_one(&Filter::eq("_id", PocketValue::ObjectId(id)))
            .unwrap();
        assert_eq!(found.get("age"), Some(&PocketValue::Int(31)));
    }

    #[test]
    fn test_delete_one() {
        let col = make_collection();
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        col.insert(doc).unwrap();
        assert_eq!(col.len(), 1);
        col.delete_one(&Filter::eq(
            "name",
            PocketValue::String("Alice".to_string()),
        ))
        .unwrap();
        assert_eq!(col.len(), 0);
    }

    #[test]
    fn test_insert_many() {
        let col = make_collection();
        let docs: Vec<Document> = (0..3)
            .map(|i| {
                let mut d = Document::new();
                d.set("val", PocketValue::Int(i));
                d
            })
            .collect();
        let ids = col.insert_many(docs).unwrap();
        assert_eq!(ids.len(), 3);
        assert_eq!(col.len(), 3);
    }

    #[test]
    fn test_distinct() {
        let col = make_collection();
        let mut d1 = Document::new();
        d1.set("color", PocketValue::String("red".to_string()));
        let mut d2 = Document::new();
        d2.set("color", PocketValue::String("blue".to_string()));
        let mut d3 = Document::new();
        d3.set("color", PocketValue::String("red".to_string()));
        col.insert(d1).unwrap();
        col.insert(d2).unwrap();
        col.insert(d3).unwrap();
        let distinct = col.distinct("color", &Filter::always_true()).unwrap();
        assert_eq!(distinct.len(), 2);
    }

    #[test]
    fn test_explain() {
        let col = make_collection();
        col.create_index(IndexSpec::single("email")).unwrap();
        let plan = col.explain(&Filter::eq(
            "email",
            PocketValue::String("test@test.com".to_string()),
        ));
        assert!(plan.used_index.is_some());
    }
}
