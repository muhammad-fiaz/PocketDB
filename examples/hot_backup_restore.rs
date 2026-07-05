//! Hot backup and restore — backup a live database file and restore it.
use pocketdb::backup::HotBackup;
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db_path = dir.path().join("test.pdb");
    let backup_path = dir.path().join("backup.pdb");
    let restored_path = dir.path().join("restored.pdb");

    // --- Create database with some data ---
    {
        let db = Database::open(&db_path)?;
        let users = db.collection("users")?;
        for name in ["Alice", "Bob", "Carol"] {
            let mut d = Document::new();
            d.set("name", PocketValue::String(name.into()));
            users.insert(d)?;
        }
        println!("Created database with {} users", users.len());
    }

    // --- Hot backup (live copy) ---
    let bytes = HotBackup::backup(&db_path, &backup_path)?;
    println!("Backed up {} bytes → backup.pdb", bytes);
    assert!(backup_path.exists());

    // --- Verify backup is identical to original ---
    let original_data = std::fs::read(&db_path)?;
    let backup_data = std::fs::read(&backup_path)?;
    assert_eq!(
        original_data, backup_data,
        "backup must be byte-for-byte identical"
    );
    println!("Backup is byte-for-byte identical to original ✅");

    // --- Restore backup to a new path ---
    HotBackup::restore(&backup_path, &restored_path)?;
    assert!(restored_path.exists());
    let restored_data = std::fs::read(&restored_path)?;
    assert_eq!(
        original_data, restored_data,
        "restored file must match original"
    );
    println!("Restored database is identical to original ✅");

    // --- Reopen from restored path ---
    let db2 = Database::open(&restored_path)?;
    let stats = db2.stats();
    println!("Reopened restored DB: {} pages", stats.page_count);
    assert!(stats.page_count >= 2);

    println!("\n✅ hot_backup_restore example completed successfully");
    Ok(())
}
