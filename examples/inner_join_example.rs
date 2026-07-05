//! Inner join example — only users who have at least one order.
use pocketdb::query::relationship_lookup::{JoinType, LookupStage, execute_lookup};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("inner_join.pdb"))?;

    let users = db.collection("users")?;
    let orders = db.collection("orders")?;

    // Users
    for (uid, name) in [("u1", "Alice"), ("u2", "Bob"), ("u3", "Carol")] {
        let mut u = Document::new();
        u.set("uid", PocketValue::String(uid.into()));
        u.set("name", PocketValue::String(name.into()));
        users.insert(u)?;
    }
    // Orders — only Alice and Bob have orders; Carol has none
    for (uid, item) in [("u1", "book"), ("u1", "pen"), ("u2", "lamp")] {
        let mut o = Document::new();
        o.set("user_id", PocketValue::String(uid.into()));
        o.set("item", PocketValue::String(item.into()));
        orders.insert(o)?;
    }

    let user_docs = users.all_documents();
    let order_docs = orders.all_documents();

    // Inner join: only users WITH at least one order
    let stage =
        LookupStage::new("orders", "uid", "user_id", "orders").with_join_type(JoinType::Inner);
    let result = execute_lookup(&user_docs, &order_docs, &stage)?;

    println!("Inner join result ({} users with orders):", result.len());
    for doc in &result {
        let name = doc.get("name").unwrap();
        if let Some(PocketValue::Array(ords)) = doc.get("orders") {
            println!("  {} — {} order(s)", name, ords.len());
        }
    }
    // Carol is excluded — she has no orders
    assert_eq!(
        result.len(),
        2,
        "inner join must return only users with orders"
    );
    let carol = result
        .iter()
        .find(|d| d.get("name") == Some(&PocketValue::String("Carol".into())));
    assert!(
        carol.is_none(),
        "Carol must not appear in inner join — she has no orders"
    );

    println!("\n✅ inner_join_example completed successfully");
    Ok(())
}
