//! One-to-many relationship — users and their orders joined via lookup.
use pocketdb::query::relationship_lookup::{LookupStage, execute_left_outer_join};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("rel_1toN.pdb"))?;

    let users = db.collection("users")?;
    let orders = db.collection("orders")?;

    // Insert users
    for (uid, name) in [("u1", "Alice"), ("u2", "Bob"), ("u3", "Carol")] {
        let mut u = Document::new();
        u.set("uid", PocketValue::String(uid.into()));
        u.set("name", PocketValue::String(name.into()));
        users.insert(u)?;
    }

    // Insert orders (multiple per user)
    for (uid, item, amount) in [
        ("u1", "laptop", 1200),
        ("u1", "mouse", 30),
        ("u1", "keyboard", 80),
        ("u2", "monitor", 400),
        ("u2", "desk lamp", 25),
        // Carol has no orders
    ] {
        let mut o = Document::new();
        o.set("user_id", PocketValue::String(uid.into()));
        o.set("item", PocketValue::String(item.into()));
        o.set("amount", PocketValue::Int(amount));
        orders.insert(o)?;
    }

    // Left outer join: each user gets an array of their orders
    let user_docs = users.all_documents();
    let order_docs = orders.all_documents();
    let stage = LookupStage::new("orders", "uid", "user_id", "orders");
    let result = execute_left_outer_join(&user_docs, &order_docs, &stage)?;

    println!("Users with their orders:");
    for doc in &result {
        let name = doc.get("name").unwrap();
        if let Some(PocketValue::Array(orders)) = doc.get("orders") {
            println!("  {} → {} orders", name, orders.len());
        }
    }

    // Alice: 3 orders, Bob: 2 orders, Carol: 0 (empty array)
    let alice = result
        .iter()
        .find(|d| d.get("name") == Some(&PocketValue::String("Alice".into())))
        .unwrap();
    if let Some(PocketValue::Array(a)) = alice.get("orders") {
        assert_eq!(a.len(), 3);
    }
    let carol = result
        .iter()
        .find(|d| d.get("name") == Some(&PocketValue::String("Carol".into())))
        .unwrap();
    if let Some(PocketValue::Array(a)) = carol.get("orders") {
        assert_eq!(a.len(), 0, "Carol has no orders — empty array");
    }

    println!("\n✅ one_to_many_relationship example completed successfully");
    Ok(())
}
