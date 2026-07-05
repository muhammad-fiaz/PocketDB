//! WAL (Write-Ahead Log) recovery — demonstrates crash recovery from WAL.
//!
//! The WAL provides durability: all writes are first appended to a `.wal` file
//! before being applied to the `.pdb` database file. On reopen, PocketDB
//! automatically replays any committed-but-not-checkpointed WAL frames.
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db_path = dir.path().join("test.pdb");

    // Create and populate a database — all writes go through WAL
    {
        let db = Database::open(&db_path)?;
        let col = db.collection("events")?;
        for i in 0..10i64 {
            let mut d = Document::new();
            d.set("seq", PocketValue::Int(i));
            d.set("kind", PocketValue::String("write".into()));
            col.insert(d)?;
        }
        println!("Created DB with {} events", col.len());
        // db drops here — WAL is fsynced during commit
    }

    // Simulated crash recovery: reopen the database.
    // PocketDB::Database::open() automatically runs WalRecovery::recover() internally.
    let db2 = Database::open(&db_path)?;
    let stats = db2.stats();
    println!(
        "After WAL recovery: {} pages, {} collection(s)",
        stats.page_count, stats.collection_count
    );
    assert!(
        stats.page_count >= 2,
        "at least header + catalog pages must be intact"
    );

    // Verify WAL writer state — begin + commit returns Ok
    {
        use pocketdb::write_ahead_log::WalWriter;
        let wal_path = dir.path().join("wal_writer_test.wal");
        let wal = WalWriter::open(&wal_path)?;
        let tx_id = wal.begin_transaction()?;
        println!("WAL transaction started: tx_id={}", tx_id);
        wal.commit_transaction(tx_id)?;
        println!("WAL transaction committed");

        // Rollback path
        let tx_id2 = wal.begin_transaction()?;
        println!("WAL transaction started: tx_id={}", tx_id2);
        wal.rollback_transaction(tx_id2)?;
        println!("WAL transaction rolled back");
    }

    // Verify WAL recovery on a path with no WAL file returns zero replayed frames
    {
        use pocketdb::storage::StorageEngine;
        use pocketdb::write_ahead_log::WalRecovery;
        let nonexistent_wal = dir.path().join("does_not_exist.wal");
        let engine = StorageEngine::open(&db_path)?;
        let result = WalRecovery::recover(&nonexistent_wal, &engine)?;
        println!(
            "Recovery with no WAL file: {} pages replayed, {} txns recovered",
            result.pages_replayed, result.transactions_recovered
        );
        assert_eq!(result.pages_replayed, 0);
        assert_eq!(result.transactions_recovered, 0);
    }

    println!("\n✅ wal_recovery_demo example completed successfully");
    Ok(())
}
