//! Complex query patterns example for PocketDB.
//! Demonstrates nested queries, compound filters, and advanced patterns.
use pocketdb::doc;
use pocketdb::prelude::*;

fn main() -> pocketdb::Result<()> {
    let dir = tempfile::tempdir()?;
    let db = Database::open(dir.path().join("test.pdb"))?;
    let products = db.collection("products")?;

    products.insert(doc! { "name" => "Laptop", "category" => "electronics", "price" => 999, "stock" => 50, "rating" => 4.5 })?;
    products.insert(doc! { "name" => "Mouse", "category" => "electronics", "price" => 25, "stock" => 200, "rating" => 4.2 })?;
    products.insert(doc! { "name" => "Desk", "category" => "furniture", "price" => 300, "stock" => 30, "rating" => 4.0 })?;
    products.insert(doc! { "name" => "Chair", "category" => "furniture", "price" => 150, "stock" => 75, "rating" => 4.7 })?;
    products.insert(doc! { "name" => "Keyboard", "category" => "electronics", "price" => 75, "stock" => 150, "rating" => 4.8 })?;

    println!("=== Complex Query Patterns ===\n");

    // 1. Compound AND
    println!("1. Electronics under $500:");
    let filter = Filter::and(
        Filter::eq("category", PocketValue::String("electronics".into())),
        Filter::lt("price", PocketValue::Int(500)),
    );
    for doc in products.find(&filter) {
        println!("   - {}", doc.get("name").unwrap());
    }

    // 2. OR query
    println!("\n2. Electronics OR furniture:");
    let filter = Filter::or(
        Filter::eq("category", PocketValue::String("electronics".into())),
        Filter::eq("category", PocketValue::String("furniture".into())),
    );
    println!("   Found {} items", products.find(&filter).len());

    // 3. In-list query
    println!("\n3. In price list [25, 150, 300]:");
    let filter = Filter::in_list(
        "price",
        vec![
            PocketValue::Int(25),
            PocketValue::Int(150),
            PocketValue::Int(300),
        ],
    );
    println!("   Found {} items", products.find(&filter).len());

    // 4. Exists query
    println!("\n4. Items with 'rating' field:");
    let filter = Filter::exists("rating", true);
    println!("   Found {} items", products.find(&filter).len());

    // 5. Nested AND + OR
    println!("\n5. (Electronics under $100) OR (furniture over $200):");
    let filter = Filter::or(
        Filter::and(
            Filter::eq("category", PocketValue::String("electronics".into())),
            Filter::lt("price", PocketValue::Int(100)),
        ),
        Filter::and(
            Filter::eq("category", PocketValue::String("furniture".into())),
            Filter::gt("price", PocketValue::Int(200)),
        ),
    );
    for doc in products.find(&filter) {
        println!(
            "   - {} (${})",
            doc.get("name").unwrap(),
            doc.get("price").unwrap()
        );
    }

    // 6. Range query
    println!("\n6. Price between $50 and $300:");
    let filter = Filter::and(
        Filter::gte("price", PocketValue::Int(50)),
        Filter::lte("price", PocketValue::Int(300)),
    );
    println!("   Found {} items", products.find(&filter).len());

    // 7. Not equal
    println!("\n7. Not electronics:");
    let filter = Filter::ne("category", PocketValue::String("electronics".into()));
    println!("   Found {} items", products.find(&filter).len());

    // 8. Sorted by price
    println!("\n8. All products sorted by price (ascending):");
    let mut all = products.find(&Filter::always_true());
    all.sort_by(|a, b| {
        let pa = a.get("price").and_then(|v| v.as_i64()).unwrap_or(0);
        let pb = b.get("price").and_then(|v| v.as_i64()).unwrap_or(0);
        pa.cmp(&pb)
    });
    for doc in &all {
        println!(
            "   - {} (${})",
            doc.get("name").unwrap(),
            doc.get("price").unwrap()
        );
    }

    // 9. Top 2 most expensive
    println!("\n9. Top 2 most expensive:");
    let mut all = products.find(&Filter::always_true());
    all.sort_by(|a, b| {
        let pa = a.get("price").and_then(|v| v.as_i64()).unwrap_or(0);
        let pb = b.get("price").and_then(|v| v.as_i64()).unwrap_or(0);
        pb.cmp(&pa)
    });
    all.truncate(2);
    for doc in &all {
        println!(
            "   - {} (${})",
            doc.get("name").unwrap(),
            doc.get("price").unwrap()
        );
    }

    // 10. Count by category
    println!("\n10. Count by category:");
    let electronics = products.find(&Filter::eq(
        "category",
        PocketValue::String("electronics".into()),
    ));
    let furniture = products.find(&Filter::eq(
        "category",
        PocketValue::String("furniture".into()),
    ));
    println!("    Electronics: {}", electronics.len());
    println!("    Furniture: {}", furniture.len());

    println!("\n complex_queries example completed successfully");
    Ok(())
}
