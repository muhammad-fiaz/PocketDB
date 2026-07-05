//! Basic CRUD usage — insert, find, update, delete, count, distinct.
use pocketdb::query::{Filter, UpdateExpression};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("example.pdb"))?;
    let users = db.collection("users")?;

    // --- Insert ---
    let mut alice = Document::new();
    alice.set("name", PocketValue::String("Alice".into()));
    alice.set("email", PocketValue::String("alice@example.com".into()));
    alice.set("age", PocketValue::Int(30));
    let alice_id = users.insert(alice)?;
    println!("Inserted Alice with id: {}", alice_id.to_hex());

    let mut bob = Document::new();
    bob.set("name", PocketValue::String("Bob".into()));
    bob.set("email", PocketValue::String("bob@example.com".into()));
    bob.set("age", PocketValue::Int(25));
    users.insert(bob)?;

    // insert_many
    let more: Vec<Document> = ["Carol", "Dan", "Eve"]
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut d = Document::new();
            d.set("name", PocketValue::String(name.to_string()));
            d.set("age", PocketValue::Int(20 + i as i64));
            d
        })
        .collect();
    users.insert_many(more)?;
    println!("Total users: {}", users.len());

    // --- Find ---
    let found = users.find_one(&Filter::eq("name", PocketValue::String("Alice".into())));
    println!("find_one(Alice): {:?}", found.is_some());

    let over_25 = users.find(&Filter::gt("age", PocketValue::Int(25)));
    println!("Users over 25: {}", over_25.len());

    // --- Count ---
    let n = users.count(&Filter::gte("age", PocketValue::Int(25)))?;
    println!("count(age >= 25): {n}");

    // --- Distinct ---
    let ages = users.distinct("age", &Filter::always_true())?;
    println!("Distinct ages: {}", ages.len());

    // --- Update ---
    users.update_one(
        &Filter::eq("_id", PocketValue::ObjectId(alice_id)),
        &UpdateExpression::new().set("age", PocketValue::Int(31)),
    )?;
    let alice_after = users
        .find_one(&Filter::eq("_id", PocketValue::ObjectId(alice_id)))
        .unwrap();
    println!("Alice age after update: {:?}", alice_after.get("age"));

    // update_many
    let updated = users.update_many(
        &Filter::lt("age", PocketValue::Int(25)),
        &UpdateExpression::new().set("junior", PocketValue::Bool(true)),
    )?;
    println!("Marked {updated} junior users");

    // --- Replace ---
    let mut replacement = Document::new();
    replacement.set("name", PocketValue::String("Alice Smith".into()));
    replacement.set("age", PocketValue::Int(31));
    users.replace_one(
        &Filter::eq("_id", PocketValue::ObjectId(alice_id)),
        &replacement,
    )?;
    println!("Replaced Alice's document");

    // --- Upsert ---
    let mut new_user = Document::new();
    new_user.set("email", PocketValue::String("new@example.com".into()));
    new_user.set("name", PocketValue::String("NewUser".into()));
    users.upsert(
        &Filter::eq("email", PocketValue::String("new@example.com".into())),
        &new_user,
    )?;
    println!("Upserted new user");

    // --- Delete ---
    users.delete_one(&Filter::eq("name", PocketValue::String("Bob".into())))?;
    println!("Deleted Bob");

    let removed = users.delete_many(&Filter::eq("junior", PocketValue::Bool(true)))?;
    println!("Deleted {removed} junior users");

    // --- Stats ---
    let stats = db.stats();
    println!(
        "DB stats: collections={}, pages={}",
        stats.collection_count, stats.page_count
    );

    println!("\n✅ basic_crud_usage example completed successfully");
    Ok(())
}
