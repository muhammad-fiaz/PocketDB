//! Zero-config quickstart — open a database, insert, find, close. No config needed.
use pocketdb::query::Filter;
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // One line to open (or create) a database — zero config required.
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("my_app.pdb"))?;

    // Get (or create) a collection by name.
    let users = db.collection("users")?;

    // Build and insert a document.
    let mut user = Document::new();
    user.set("name", PocketValue::String("Alice".into()));
    user.set("email", PocketValue::String("alice@example.com".into()));
    user.set("age", PocketValue::Int(30));
    let id = users.insert(user)?;
    println!("Inserted user with id: {}", id.to_hex());

    // Query by field.
    let alice = users.find_one(&Filter::eq("name", PocketValue::String("Alice".into())));
    println!("Found: {:?}", alice.map(|d| d.get("email").cloned()));

    // Count.
    let total = users.count(&Filter::always_true())?;
    println!("Total users: {total}");

    // Database stats.
    let stats = db.stats();
    println!(
        "Pages: {}, Collections: {}",
        stats.page_count, stats.collection_count
    );

    println!("\n✅ zero_config_quickstart example completed successfully");
    Ok(())
}
