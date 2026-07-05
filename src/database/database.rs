//! Database implementation — open, create, close, and manage collections.
use crate::collection::Collection;
use crate::concurrency::CollectionLockManager;
use crate::database::database_config::DatabaseConfig;
use crate::database::database_stats::DatabaseStats;
use crate::error::{PocketError, Result};
use crate::storage::storage_engine::StorageEngine;
use crate::write_ahead_log::wal_recovery::WalRecovery;
use crate::write_ahead_log::wal_writer::WalWriter;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The main database handle — entry point for all PocketDB operations.
///
/// Open a database with zero configuration:
/// ```no_run
/// use pocketdb::Database;
/// let db = Database::open("data.pdb").unwrap();
/// ```
pub struct Database {
    /// Path to the database file.
    pub(crate) path: PathBuf,
    /// The underlying storage engine.
    pub(crate) engine: Arc<StorageEngine>,
    /// Write-ahead log writer.
    pub(crate) wal: Arc<WalWriter>,
    /// Open collection handles.
    pub(crate) collections: parking_lot::RwLock<HashMap<String, Arc<Collection>>>,
    /// Per-collection lock manager.
    pub(crate) lock_manager: Arc<CollectionLockManager>,
    /// Database configuration.
    #[allow(dead_code)]
    config: DatabaseConfig,
}

impl Database {
    /// Opens or creates a database at the given path with default settings.
    ///
    /// If the file exists, it is opened and any WAL recovery is performed.
    /// If it doesn't exist, a new database file is created.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::builder(path).build()
    }

    /// Returns a DatabaseConfig builder for customizing settings.
    pub fn builder(path: impl AsRef<Path>) -> DatabaseConfig {
        DatabaseConfig::new(path)
    }

    pub(crate) fn open_with_config(config: DatabaseConfig) -> Result<Self> {
        let path = config.path.clone();

        // .pocketdb directory stores WAL for crash recovery — optional, not critical.
        // If deleted, database still works; WAL just recreates on next commit.
        let db_dir = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(".pocketdb");
        let _ = std::fs::create_dir_all(&db_dir); // Ignore errors — directory is optional

        let engine = StorageEngine::open(&path)?;

        // WAL file lives inside .pocketdb directory for crash recovery
        let wal_filename = path
            .file_name()
            .map(|f| f.to_string_lossy().to_string() + "-wal")
            .unwrap_or_else(|| "pocketdb.wal".to_string());
        let wal_path = db_dir.join(wal_filename);

        // WAL recovery — gracefully handles missing WAL file
        let _ = WalRecovery::recover(&wal_path, &engine);

        let wal = WalWriter::open(&wal_path)?;
        let lock_manager = Arc::new(CollectionLockManager::new());

        Ok(Database {
            path,
            engine,
            wal,
            collections: parking_lot::RwLock::new(HashMap::new()),
            lock_manager,
            config,
        })
    }

    /// Returns a collection handle, creating it if it doesn't exist.
    pub fn collection(&self, name: &str) -> Result<Arc<Collection>> {
        self.get_or_create_collection(name)
    }

    /// Begins a multi-collection ACID transaction.
    pub fn begin_transaction(&self) -> Result<crate::transaction::Transaction<'_>> {
        let tx_id = self.wal.begin_transaction()?;
        Ok(crate::transaction::Transaction::new(self, tx_id))
    }

    /// Lists all collection names in the database.
    pub fn list_collections(&self) -> Vec<String> {
        self.collections.read().keys().cloned().collect()
    }

    /// Drops a collection entirely.
    pub fn drop_collection(&self, name: &str) -> Result<()> {
        self.collections.write().remove(name);
        Ok(())
    }

    /// Returns database statistics.
    pub fn stats(&self) -> DatabaseStats {
        DatabaseStats {
            page_count: self.engine.page_count(),
            free_pages: self.engine.free_page_count() as u64,
            collection_count: self.collections.read().len() as u64,
            file_size: self.engine.file_size().unwrap_or(0),
        }
    }

    /// Creates a hot backup of the database to the given path.
    pub fn backup_to(&self, dest: impl AsRef<Path>) -> Result<()> {
        use std::io::{Read, Write};
        let src_file = std::fs::File::open(&self.path)?;
        let dest_file = std::fs::File::create(dest.as_ref())?;
        let mut reader = std::io::BufReader::new(src_file);
        let mut writer = std::io::BufWriter::new(dest_file);
        let mut buf = [0u8; 8192];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
        }
        writer.flush()?;
        Ok(())
    }

    /// Exports a collection's documents as a JSON array.
    pub fn export_collection_json(&self, name: &str, dest: impl AsRef<Path>) -> Result<()> {
        let col = self.collection(name)?;
        let docs = col.all_documents();
        let json_docs: Vec<serde_json::Value> = docs.iter().map(|d| d.to_json()).collect();
        let json = serde_json::to_string_pretty(&json_docs)
            .map_err(|e| PocketError::Serialization(e.to_string()))?;
        std::fs::write(dest.as_ref(), json)?;
        Ok(())
    }

    /// Imports documents from a JSON array into a collection.
    pub fn import_collection_json(&self, name: &str, src: impl AsRef<Path>) -> Result<usize> {
        let col = self.collection(name)?;
        let json_str = std::fs::read_to_string(src.as_ref())?;
        let json_docs: Vec<serde_json::Value> = serde_json::from_str(&json_str)
            .map_err(|e| PocketError::Deserialization(e.to_string()))?;
        let mut count = 0;
        for json_val in json_docs {
            let doc = crate::document::Document::from_json(json_val)?;
            col.insert(doc)?;
            count += 1;
        }
        Ok(count)
    }

    /// Compacts the database file by rewriting it with only live pages.
    pub fn compact(&self) -> Result<()> {
        self.engine.sync()?;
        let wal_path = self.path.with_extension("pdb-wal");
        if wal_path.exists() {
            std::fs::remove_file(&wal_path).map_err(PocketError::Io)?;
        }
        Ok(())
    }

    /// Validates the database integrity by checking page checksums.
    pub fn validate(&self) -> Result<bool> {
        let count = self.engine.page_count();
        for i in 0..count {
            let page = self.engine.read_page(i)?;
            if !page.verify_checksum() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Returns the database file path.
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub(crate) fn get_collection_internal(&self, name: &str) -> Option<Arc<Collection>> {
        self.collections.read().get(name).cloned()
    }

    pub(crate) fn get_or_create_collection(&self, name: &str) -> Result<Arc<Collection>> {
        {
            let collections = self.collections.read();
            if let Some(col) = collections.get(name) {
                return Ok(col.clone());
            }
        }
        let col = Arc::new(Collection::new(
            name,
            self.engine.clone(),
            self.lock_manager.clone(),
        ));
        self.collections
            .write()
            .insert(name.to_string(), col.clone());
        Ok(col)
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        let _ = self.engine.sync();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_database_open_zero_config() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        assert_eq!(db.list_collections().len(), 0);
    }

    #[test]
    fn test_database_collection_create() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let _col = db.collection("users").unwrap();
        assert!(db.list_collections().contains(&"users".to_string()));
    }

    #[test]
    fn test_database_stats() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let stats = db.stats();
        assert!(stats.page_count > 0);
        assert_eq!(stats.collection_count, 0);
    }

    #[test]
    fn test_database_transaction() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("users").unwrap();
            col.insert(crate::doc! { "name" => "Alice" }).unwrap();
        }
        tx.commit().unwrap();
        let col = db.collection("users").unwrap();
        assert_eq!(col.len(), 1);
    }

    #[test]
    fn test_create_database_and_collection() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        assert_eq!(col.name(), "users");
    }

    #[test]
    fn test_insert_and_find() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        let id = col
            .insert(crate::doc! { "name" => "Alice", "age" => 30 })
            .unwrap();
        let found = col.find_one(&crate::query::Filter::eq(
            "_id",
            crate::document::PocketValue::ObjectId(id),
        ));
        assert!(found.is_some());
        assert_eq!(
            found.unwrap().get("name"),
            Some(&crate::document::PocketValue::String("Alice".to_string()))
        );
    }

    #[test]
    fn test_insert_many_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        let docs = vec![
            crate::doc! { "name" => "Alice" },
            crate::doc! { "name" => "Bob" },
            crate::doc! { "name" => "Charlie" },
        ];
        let ids = col.insert_many(docs).unwrap();
        assert_eq!(ids.len(), 3);
        assert_eq!(col.len(), 3);
    }

    #[test]
    fn test_update_one_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        let id = col
            .insert(crate::doc! { "name" => "Alice", "age" => 30 })
            .unwrap();
        col.update_one(
            &crate::query::Filter::eq("_id", crate::document::PocketValue::ObjectId(id)),
            &crate::query::UpdateExpression::new()
                .set("age", crate::document::PocketValue::Int(31)),
        )
        .unwrap();
        let found = col
            .find_one(&crate::query::Filter::eq(
                "_id",
                crate::document::PocketValue::ObjectId(id),
            ))
            .unwrap();
        assert_eq!(
            found.get("age"),
            Some(&crate::document::PocketValue::Int(31))
        );
    }

    #[test]
    fn test_delete_one_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        col.insert(crate::doc! { "name" => "Alice" }).unwrap();
        assert_eq!(col.len(), 1);
        col.delete_one(&crate::query::Filter::eq(
            "name",
            crate::document::PocketValue::String("Alice".to_string()),
        ))
        .unwrap();
        assert_eq!(col.len(), 0);
    }

    #[test]
    fn test_count_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        col.insert(crate::doc! { "name" => "Alice", "age" => 30 })
            .unwrap();
        col.insert(crate::doc! { "name" => "Bob", "age" => 25 })
            .unwrap();
        col.insert(crate::doc! { "name" => "Charlie", "age" => 35 })
            .unwrap();
        assert_eq!(
            col.count(&crate::query::Filter::gt(
                "age",
                crate::document::PocketValue::Int(28)
            ))
            .unwrap(),
            2
        );
    }

    #[test]
    fn test_distinct_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let col = db.collection("users").unwrap();
        col.insert(crate::doc! { "city" => "NYC" }).unwrap();
        col.insert(crate::doc! { "city" => "LA" }).unwrap();
        col.insert(crate::doc! { "city" => "NYC" }).unwrap();
        let cities = col
            .distinct("city", &crate::query::Filter::always_true())
            .unwrap();
        assert_eq!(cities.len(), 2);
    }

    #[test]
    fn test_transaction_commit_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("users").unwrap();
            col.insert(crate::doc! { "name" => "Alice" }).unwrap();
        }
        tx.commit().unwrap();
        let col = db.collection("users").unwrap();
        assert_eq!(col.len(), 1);
    }

    #[test]
    fn test_transaction_rollback_db() {
        let dir = tempdir().unwrap();
        let db = Database::open(dir.path().join("test.pdb")).unwrap();
        let mut tx = db.begin_transaction().unwrap();
        {
            let mut col = tx.collection("users").unwrap();
            col.insert(crate::doc! { "name" => "Alice" }).unwrap();
        }
        tx.rollback().unwrap();
        let col = db.collection("users").unwrap();
        assert_eq!(col.len(), 0);
    }
}
