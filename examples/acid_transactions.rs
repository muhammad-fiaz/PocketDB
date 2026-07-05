//! ACID transaction example — commit and rollback across multiple collections.
use pocketdb::query::{Filter, UpdateExpression};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("tx_example.pdb"))?;

    // --- Seed accounts ---
    let accounts = db.collection("accounts")?;
    let mut alice_acc = Document::new();
    alice_acc.set("owner", PocketValue::String("alice".into()));
    alice_acc.set("balance", PocketValue::Int(1000));
    let alice_id = accounts.insert(alice_acc)?;
    let mut bob_acc = Document::new();
    bob_acc.set("owner", PocketValue::String("bob".into()));
    bob_acc.set("balance", PocketValue::Int(500));
    let bob_id = accounts.insert(bob_acc)?;
    println!("Seeded: alice=1000, bob=500");

    // --- Committed transfer: Alice → Bob (50 units) ---
    {
        let mut tx = db.begin_transaction()?;
        // Each tx.collection() call borrows tx mutably — use separate blocks
        {
            let mut acc = tx.collection("accounts")?;
            // Debit Alice — 1000 - 50 = 950
            acc.update_one(
                Filter::eq("_id", PocketValue::ObjectId(alice_id)),
                UpdateExpression::new().set("balance", PocketValue::Int(950)),
            )?;
            // Credit Bob — 500 + 50 = 550
            acc.update_one(
                Filter::eq("_id", PocketValue::ObjectId(bob_id)),
                UpdateExpression::new().set("balance", PocketValue::Int(550)),
            )?;
        }
        {
            let mut audit = tx.collection("audit_log")?;
            // Log the transfer
            let mut log = Document::new();
            log.set("from", PocketValue::String("alice".into()));
            log.set("to", PocketValue::String("bob".into()));
            log.set("amount", PocketValue::Int(50));
            audit.insert(log)?;
        }
        tx.commit()?;
        println!("✅ Transfer committed");
    }
    let alice_after = accounts
        .find_one(&Filter::eq("_id", PocketValue::ObjectId(alice_id)))
        .unwrap();
    let bob_after = accounts
        .find_one(&Filter::eq("_id", PocketValue::ObjectId(bob_id)))
        .unwrap();
    println!("Alice balance: {:?}", alice_after.get("balance"));
    println!("Bob balance: {:?}", bob_after.get("balance"));
    let audit_count = db.collection("audit_log")?.count(&Filter::always_true())?;
    println!("Audit log entries: {audit_count}");

    // --- Rolled-back transfer: shows atomicity ---
    {
        let mut tx = db.begin_transaction()?;
        {
            let mut acc = tx.collection("accounts")?;
            // Attempt to set Alice balance to 0 — but we'll roll back
            acc.update_one(
                Filter::eq("_id", PocketValue::ObjectId(alice_id)),
                UpdateExpression::new().set("balance", PocketValue::Int(0)),
            )?;
        }
        tx.rollback()?;
        println!("↩️  Rolled back bad transfer");
    }
    let alice_unchanged = accounts
        .find_one(&Filter::eq("_id", PocketValue::ObjectId(alice_id)))
        .unwrap();
    println!(
        "Alice balance after rollback (must be 950): {:?}",
        alice_unchanged.get("balance")
    );
    assert_eq!(alice_unchanged.get("balance"), Some(&PocketValue::Int(950)));

    println!("\n✅ acid_transactions example completed successfully");
    Ok(())
}
