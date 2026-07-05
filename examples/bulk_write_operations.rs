//! Bulk write operations — mixed insert/update/delete as one atomic batch.
use pocketdb::collection::BulkOp;
use pocketdb::query::{Filter, UpdateExpression};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("bulk.pdb"))?;
    let items = db.collection("items")?;

    // Seed some documents
    for name in ["Alpha", "Beta", "Gamma", "Delta"] {
        let mut d = Document::new();
        d.set("name", PocketValue::String(name.into()));
        d.set("active", PocketValue::Bool(true));
        items.insert(d)?;
    }
    println!("Seeded {} items", items.len());

    // Bulk write: insert + update + delete in one atomic operation
    let ops = vec![
        BulkOp::Insert({
            let mut d = Document::new();
            d.set("name", PocketValue::String("Epsilon".into()));
            d.set("active", PocketValue::Bool(true));
            d
        }),
        BulkOp::UpdateOne(
            Filter::eq("name", PocketValue::String("Alpha".into())),
            UpdateExpression::new().set("active", PocketValue::Bool(false)),
        ),
        BulkOp::UpdateMany(
            Filter::eq("name", PocketValue::String("Beta".into())),
            UpdateExpression::new().set("priority", PocketValue::Int(1)),
        ),
        BulkOp::DeleteOne(Filter::eq("name", PocketValue::String("Delta".into()))),
    ];

    let affected = items.bulk_write(ops)?;
    println!("Bulk write affected {affected} items");
    println!("Items after bulk write: {}", items.len()); // 4: Alpha, Beta, Gamma, Epsilon

    let inactive = items.count(&Filter::eq("active", PocketValue::Bool(false)))?;
    println!("Inactive items: {inactive}");

    let beta = items
        .find_one(&Filter::eq("name", PocketValue::String("Beta".into())))
        .unwrap();
    println!("Beta priority: {:?}", beta.get("priority"));

    println!("\n✅ bulk_write_operations example completed successfully");
    Ok(())
}
