//! Index usage — create a B+Tree index and observe query speed-up via explain plan.
use pocketdb::index::{IndexSpec, IndexType};
use pocketdb::query::Filter;
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("index.pdb"))?;
    let products = db.collection("products")?;

    // Insert 1,000 products
    for i in 0..1000i64 {
        let mut p = Document::new();
        p.set("sku", PocketValue::String(format!("SKU-{:04}", i)));
        p.set("name", PocketValue::String(format!("Product {}", i)));
        p.set("price", PocketValue::Float(10.0 + (i as f64) * 0.5));
        p.set(
            "category",
            PocketValue::String(if i % 3 == 0 {
                "electronics".into()
            } else {
                "general".into()
            }),
        );
        products.insert(p)?;
    }
    println!("Inserted {} products", products.len());

    // --- Without index: full scan ---
    let before = std::time::Instant::now();
    let found = products.find(&Filter::eq("sku", PocketValue::String("SKU-0500".into())));
    let scan_time = before.elapsed();
    println!(
        "Full scan for SKU-0500: {} result(s) in {:?}",
        found.len(),
        scan_time
    );

    // --- Create a B+Tree index on `sku` ---
    let spec = IndexSpec {
        name: "sku_idx".to_string(),
        fields: vec!["sku".to_string()],
        index_type: IndexType::BTree,
        unique: true,
    };
    products.create_index(spec)?;
    println!("Created B+Tree index on 'sku'");

    // --- With index: direct key lookup ---
    let after = std::time::Instant::now();
    let found_idx = products.find(&Filter::eq("sku", PocketValue::String("SKU-0500".into())));
    let idx_time = after.elapsed();
    println!(
        "Index lookup for SKU-0500: {} result(s) in {:?}",
        found_idx.len(),
        idx_time
    );
    assert_eq!(found_idx.len(), 1);

    // --- List indexes (returns Vec<String> of names) ---
    let index_names = products.list_indexes();
    println!("Indexes on 'products': {:?}", index_names);
    assert!(index_names.contains(&"sku_idx".to_string()));

    // --- Explain plan ---
    let plan = products.explain(&Filter::eq("sku", PocketValue::String("SKU-0500".into())));
    println!("Explain plan:\n{}", plan);

    // --- Drop index ---
    products.drop_index("sku_idx")?;
    println!("Dropped sku_idx");
    assert_eq!(products.list_indexes().len(), 0);

    println!("\n✅ index_usage example completed successfully");
    Ok(())
}
