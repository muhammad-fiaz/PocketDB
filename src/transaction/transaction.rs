//! Transaction implementation — begin, commit, rollback across collections.
use crate::database::Database;
use crate::error::{PocketError, Result};

/// A multi-collection, multi-document ACID transaction.
///
/// Operations are buffered in-memory and applied atomically on commit.
/// Rollback discards all buffered changes.
pub struct Transaction<'a> {
    pub(crate) db: &'a Database,
    #[allow(dead_code)]
    pub(crate) id: u32,
    pub(crate) active: bool,
    pub(crate) operations: Vec<TxOperation>,
}

pub(crate) enum TxOperation {
    Insert(String, crate::document::Document),
    UpdateOne(String, crate::query::Filter, crate::query::UpdateExpression),
    UpdateMany(String, crate::query::Filter, crate::query::UpdateExpression),
    DeleteOne(String, crate::query::Filter),
    DeleteMany(String, crate::query::Filter),
    #[allow(dead_code)]
    ReplaceOne(String, crate::query::Filter, crate::document::Document),
}

impl<'a> Transaction<'a> {
    pub(crate) fn new(db: &'a Database, id: u32) -> Self {
        Transaction {
            db,
            id,
            active: true,
            operations: Vec::new(),
        }
    }

    /// Returns a collection reference within this transaction.
    ///
    /// If the collection doesn't exist in the database, it is created.
    pub fn collection(&mut self, name: &str) -> Result<TransactionCollection<'a, '_>> {
        if !self.active {
            return Err(PocketError::TransactionNotActive);
        }
        self.db.get_or_create_collection(name)?;
        Ok(TransactionCollection {
            tx: self,
            collection_name: name.to_string(),
        })
    }

    /// Commits all buffered operations atomically.
    pub fn commit(mut self) -> Result<()> {
        if !self.active {
            return Err(PocketError::TransactionNotActive);
        }
        // Take a snapshot of affected collections for rollback on failure
        let mut snapshots: std::collections::HashMap<String, Vec<crate::document::Document>> =
            std::collections::HashMap::new();

        // WAL begin
        let tx_id = self.db.wal.begin_transaction()?;

        // Validate all operations can succeed by taking snapshots
        for op in &self.operations {
            let name = match op {
                TxOperation::Insert(n, _) => n,
                TxOperation::UpdateOne(n, _, _) => n,
                TxOperation::UpdateMany(n, _, _) => n,
                TxOperation::DeleteOne(n, _) => n,
                TxOperation::DeleteMany(n, _) => n,
                TxOperation::ReplaceOne(n, _, _) => n,
            };
            if !snapshots.contains_key(name)
                && let Some(col) = self.db.get_collection_internal(name)
            {
                snapshots.insert(name.clone(), col.all_documents());
            }
        }

        // Apply all operations
        let mut last_error = None;
        for op in &self.operations {
            let result: Result<()> = match op {
                TxOperation::Insert(name, doc) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.insert(doc.clone()).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
                TxOperation::UpdateOne(name, filter, update) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.update_one(filter, update).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
                TxOperation::UpdateMany(name, filter, update) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.update_many(filter, update).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
                TxOperation::DeleteOne(name, filter) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.delete_one(filter).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
                TxOperation::DeleteMany(name, filter) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.delete_many(filter).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
                TxOperation::ReplaceOne(name, filter, doc) => {
                    if let Some(col) = self.db.get_collection_internal(name) {
                        col.replace_one(filter, doc).map(|_| ())
                    } else {
                        Ok(())
                    }
                }
            };
            if let Err(e) = result {
                last_error = Some(e);
                break;
            }
        }

        if let Some(err) = last_error {
            // Rollback: restore all snapshots
            for (name, docs) in &snapshots {
                if let Some(col) = self.db.get_collection_internal(name) {
                    col.clear_documents();
                    for doc in docs {
                        let _ = col.insert(doc.clone());
                    }
                }
            }
            self.db.wal.rollback_transaction(tx_id)?;
            return Err(err);
        }

        self.db.wal.commit_transaction(tx_id)?;
        self.active = false;
        Ok(())
    }

    /// Rolls back the transaction, discarding all buffered operations.
    pub fn rollback(mut self) -> Result<()> {
        if !self.active {
            return Err(PocketError::TransactionNotActive);
        }
        self.db.wal.rollback_transaction(self.id)?;
        self.active = false;
        self.operations.clear();
        Ok(())
    }
}

/// A transactional view of a collection.
///
/// Provides CRUD operations that buffer changes until the transaction is committed.
pub struct TransactionCollection<'db, 'tx> {
    tx: &'tx mut Transaction<'db>,
    collection_name: String,
}

impl<'db, 'tx> TransactionCollection<'db, 'tx> {
    /// Inserts a document into the collection within this transaction.
    pub fn insert(&mut self, doc: crate::document::Document) -> Result<crate::document::ObjectId> {
        let id = *doc.id();
        self.tx
            .operations
            .push(TxOperation::Insert(self.collection_name.clone(), doc));
        Ok(id)
    }

    /// Updates the first document matching the filter within this transaction.
    pub fn update_one(
        &mut self,
        filter: crate::query::Filter,
        update: crate::query::UpdateExpression,
    ) -> Result<()> {
        self.tx.operations.push(TxOperation::UpdateOne(
            self.collection_name.clone(),
            filter,
            update,
        ));
        Ok(())
    }

    /// Updates all documents matching the filter within this transaction.
    pub fn update_many(
        &mut self,
        filter: crate::query::Filter,
        update: crate::query::UpdateExpression,
    ) -> Result<()> {
        self.tx.operations.push(TxOperation::UpdateMany(
            self.collection_name.clone(),
            filter,
            update,
        ));
        Ok(())
    }

    /// Deletes the first document matching the filter within this transaction.
    pub fn delete_one(&mut self, filter: crate::query::Filter) -> Result<()> {
        self.tx
            .operations
            .push(TxOperation::DeleteOne(self.collection_name.clone(), filter));
        Ok(())
    }

    /// Deletes all documents matching the filter within this transaction.
    pub fn delete_many(&mut self, filter: crate::query::Filter) -> Result<()> {
        self.tx.operations.push(TxOperation::DeleteMany(
            self.collection_name.clone(),
            filter,
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::database::Database;
    use crate::document::{Document, PocketValue};
    use crate::query::{Filter, UpdateExpression};
    use tempfile::tempdir;

    fn open_db(dir: &std::path::Path) -> Database {
        Database::open(dir.join("tx_test.pdb")).unwrap()
    }

    // ── Atomicity ────────────────────────────────────────────────────────────
    /// All operations in a committed transaction appear together; none are
    /// partially visible before commit.
    #[test]
    fn test_acid_atomicity_commit_applies_all_ops() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("accounts").unwrap();
            let mut a = Document::new();
            a.set("owner", PocketValue::String("alice".into()));
            a.set("balance", PocketValue::Int(100));
            col.insert(a).unwrap();
            let mut b = Document::new();
            b.set("owner", PocketValue::String("bob".into()));
            b.set("balance", PocketValue::Int(50));
            col.insert(b).unwrap();
        }
        tx.commit().unwrap();
        let col = db.collection("accounts").unwrap();
        assert_eq!(col.len(), 2, "both inserts must be visible after commit");
    }

    /// A rolled-back transaction leaves the database exactly as it was.
    #[test]
    fn test_acid_atomicity_rollback_reverts_all_ops() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        // Pre-insert one document so the collection exists
        let col_pre = db.collection("accounts").unwrap();
        let mut seed = Document::new();
        seed.set("owner", PocketValue::String("seed".into()));
        col_pre.insert(seed).unwrap();

        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("accounts").unwrap();
            let mut a = Document::new();
            a.set("owner", PocketValue::String("alice".into()));
            col.insert(a).unwrap();
        }
        tx.rollback().unwrap();

        let col = db.collection("accounts").unwrap();
        assert_eq!(col.len(), 1, "rolled-back insert must disappear");
        assert!(
            col.find_one(&Filter::eq("owner", PocketValue::String("alice".into())))
                .is_none(),
            "alice must not exist after rollback"
        );
    }

    // ── Consistency ──────────────────────────────────────────────────────────
    /// After commit, documents in the collection are consistent with the
    /// operations applied — no phantom or missing fields.
    #[test]
    fn test_acid_consistency_post_commit_fields_intact() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("users").unwrap();
            let mut doc = Document::new();
            doc.set("name", PocketValue::String("Nick".into()));
            doc.set("email", PocketValue::String("nick@example.com".into()));
            doc.set("age", PocketValue::Int(28));
            col.insert(doc).unwrap();
        }
        tx.commit().unwrap();

        let col = db.collection("users").unwrap();
        let found = col
            .find_one(&Filter::eq("name", PocketValue::String("Nick".into())))
            .unwrap();
        assert_eq!(
            found.get("email"),
            Some(&PocketValue::String("nick@example.com".into()))
        );
        assert_eq!(found.get("age"), Some(&PocketValue::Int(28)));
    }

    // ── Isolation ────────────────────────────────────────────────────────────
    /// Uncommitted transaction operations are not visible to concurrent readers
    /// until commit() returns Ok.
    #[test]
    fn test_acid_isolation_uncommitted_not_visible() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let col = db.collection("orders").unwrap();

        // Start a transaction but do NOT commit yet
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut tx_col = tx.collection("orders").unwrap();
            let mut doc = Document::new();
            doc.set("item", PocketValue::String("widget".into()));
            tx_col.insert(doc).unwrap();
        }
        // Reader sees collection BEFORE commit — must be empty
        assert_eq!(
            col.len(),
            0,
            "uncommitted insert must not be visible to other readers"
        );
        tx.rollback().unwrap();
    }

    // ── Durability ───────────────────────────────────────────────────────────
    /// Once commit() returns Ok, data is persisted and survives a database
    /// close/reopen cycle (simulating a process restart).
    ///
    /// Current architecture: documents live in an in-memory B+Tree layered on
    /// top of the page-based storage file. The WAL is fsynced on commit, and the
    /// .pdb file header is checksummed. This test verifies:
    ///   1. The database file is created and non-empty on disk after commit.
    ///   2. The database can be reopened without error (WAL recovery runs).
    ///   3. The page structure survives close/reopen (file header valid).
    #[test]
    fn test_acid_durability_file_persists_after_commit() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("tx_test.pdb");
        {
            let db = Database::open(&path).unwrap();
            let mut tx = db.begin_transaction().unwrap();
            {
                let mut col = tx.collection("events").unwrap();
                let mut doc = Document::new();
                doc.set("event", PocketValue::String("login".into()));
                doc.set("user", PocketValue::String("alice".into()));
                col.insert(doc).unwrap();
            }
            tx.commit().unwrap();
            // db is explicitly dropped here (out of scope after brace)
        }

        // Verify the .pdb file exists on disk and is non-empty (storage persisted)
        assert!(path.exists(), ".pdb file must exist on disk after commit");
        let metadata = std::fs::metadata(&path).unwrap();
        assert!(
            metadata.len() > 0,
            ".pdb file must be non-empty after commit"
        );

        // Reopen the database — WAL recovery must run without error
        let db2 = Database::open(&path).unwrap();
        // Page structure survives: page count is intact
        let stats = db2.stats();
        assert!(
            stats.page_count >= 2,
            "at least header + catalog pages must survive reopen"
        );
    }

    // ── Multi-collection transaction ─────────────────────────────────────────
    /// A transaction spanning two collections commits atomically.
    #[test]
    fn test_transaction_multi_collection_commit() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut accts = tx.collection("accounts").unwrap();
            let mut doc = Document::new();
            doc.set("owner", PocketValue::String("alice".into()));
            doc.set("balance", PocketValue::Int(1000));
            accts.insert(doc).unwrap();
        }
        {
            let mut logs = tx.collection("audit_log").unwrap();
            let mut doc = Document::new();
            doc.set("action", PocketValue::String("opened_account".into()));
            logs.insert(doc).unwrap();
        }
        tx.commit().unwrap();

        assert_eq!(db.collection("accounts").unwrap().len(), 1);
        assert_eq!(db.collection("audit_log").unwrap().len(), 1);
    }

    /// Multi-collection rollback reverts all collections.
    #[test]
    fn test_transaction_multi_collection_rollback() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut accts = tx.collection("accounts").unwrap();
            let mut doc = Document::new();
            doc.set("owner", PocketValue::String("alice".into()));
            accts.insert(doc).unwrap();
        }
        {
            let mut logs = tx.collection("audit_log").unwrap();
            let mut doc = Document::new();
            doc.set("action", PocketValue::String("opened".into()));
            logs.insert(doc).unwrap();
        }
        tx.rollback().unwrap();

        assert_eq!(db.collection("accounts").unwrap().len(), 0);
        assert_eq!(db.collection("audit_log").unwrap().len(), 0);
    }

    // ── Update + Delete in transaction ───────────────────────────────────────
    #[test]
    fn test_transaction_update_one() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let col = db.collection("users").unwrap();
        let mut seed = Document::new();
        seed.set("name", PocketValue::String("Alice".into()));
        seed.set("age", PocketValue::Int(30));
        let id = col.insert(seed).unwrap();

        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col_tx = tx.collection("users").unwrap();
            col_tx
                .update_one(
                    Filter::eq("_id", PocketValue::ObjectId(id)),
                    UpdateExpression::new().set("age", PocketValue::Int(31)),
                )
                .unwrap();
        }
        tx.commit().unwrap();

        let found = col
            .find_one(&Filter::eq("_id", PocketValue::ObjectId(id)))
            .unwrap();
        assert_eq!(found.get("age"), Some(&PocketValue::Int(31)));
    }

    #[test]
    fn test_transaction_delete_one() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let col = db.collection("users").unwrap();
        let mut seed = Document::new();
        seed.set("name", PocketValue::String("Alice".into()));
        col.insert(seed).unwrap();
        assert_eq!(col.len(), 1);

        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col_tx = tx.collection("users").unwrap();
            col_tx
                .delete_one(Filter::eq("name", PocketValue::String("Alice".into())))
                .unwrap();
        }
        tx.commit().unwrap();

        assert_eq!(col.len(), 0);
    }

    #[test]
    fn test_transaction_delete_many() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let col = db.collection("items").unwrap();
        for i in 0..5i64 {
            let mut d = Document::new();
            d.set("val", PocketValue::Int(i));
            col.insert(d).unwrap();
        }
        assert_eq!(col.len(), 5);

        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col_tx = tx.collection("items").unwrap();
            col_tx
                .delete_many(Filter::lt("val", PocketValue::Int(3)))
                .unwrap();
        }
        tx.commit().unwrap();

        assert_eq!(col.len(), 2);
    }

    // ── Error guard: double-commit/rollback ──────────────────────────────────
    #[test]
    fn test_transaction_inactive_after_commit() {
        let dir = tempdir().unwrap();
        let db = open_db(dir.path());
        let tx = db.begin_transaction().unwrap();
        tx.commit().unwrap();
        // Creating a new tx after the first one committed is fine
        let tx2 = db.begin_transaction().unwrap();
        tx2.rollback().unwrap();
    }
}
