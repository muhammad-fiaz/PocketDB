//! Basic CRUD operations example for PocketDB.
use pocketdb::doc;
use pocketdb::prelude::*;
use pocketdb::query::UpdateExpression;
use tempfile::tempdir;

fn main() -> pocketdb::Result<()> {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("test.pdb"))?;
    let users = db.collection("users")?;

    let id1 = users.insert(doc! { "name" => "Alice", "age" => 30 })?;
    let id2 = users.insert(doc! { "name" => "Bob", "age" => 25 })?;
    println!("Inserted users: {} and {}", id1.to_hex(), id2.to_hex());

    if let Some(user) = users.find_one(&Filter::eq(
        "name",
        PocketValue::String("Alice".to_string()),
    )) {
        println!("Found: {}", user.to_json());
    }

    users.update_one(
        &Filter::eq("_id", PocketValue::ObjectId(id1)),
        &UpdateExpression::new().set("age", PocketValue::Int(31)),
    )?;
    println!("Updated Alice's age to 31");

    let count = users.count(&Filter::always_true())?;
    println!("Total users: {}", count);

    users.delete_one(&Filter::eq("_id", PocketValue::ObjectId(id2)))?;
    println!("Deleted Bob");

    println!("basic_crud example completed successfully");
    Ok(())
}
