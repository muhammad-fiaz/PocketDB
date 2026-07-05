//! Transaction example for PocketDB.
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn main() -> pocketdb::Result<()> {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("test.pdb"))?;

    let mut tx = db.begin_transaction()?;
    {
        let mut col = tx.collection("accounts")?;
        col.insert(doc! { "name" => "Alice", "balance" => 1000 })?;
        col.insert(doc! { "name" => "Bob", "balance" => 500 })?;
    }
    tx.commit()?;
    println!("Transaction committed: 2 accounts created");

    let mut tx = db.begin_transaction()?;
    {
        let mut col = tx.collection("accounts")?;
        col.insert(doc! { "name" => "Charlie", "balance" => 0 })?;
    }
    tx.rollback()?;
    println!("Transaction rolled back: Charlie not created");

    let col = db.collection("accounts")?;
    println!("Final account count: {}", col.len());

    println!("transactions example completed successfully");
    Ok(())
}
