//! Aggregation pipeline example for PocketDB.
use pocketdb::doc;
use pocketdb::prelude::*;
use pocketdb::query::{AggregationPipeline, SortField};

fn main() -> pocketdb::Result<()> {
    let db = Database::open("agg_example.pdb")?;
    let orders = db.collection("orders")?;

    orders.insert(doc! { "product" => "Widget", "quantity" => 10, "status" => "shipped" })?;
    orders.insert(doc! { "product" => "Gadget", "quantity" => 5, "status" => "pending" })?;
    orders.insert(doc! { "product" => "Widget", "quantity" => 8, "status" => "shipped" })?;
    orders.insert(doc! { "product" => "Gizmo", "quantity" => 15, "status" => "shipped" })?;

    let docs = orders.all_documents();
    let pipeline = AggregationPipeline::new().count("total");
    let result = pipeline.execute(&docs);
    println!("Total orders: {:?}", result);

    let pipeline = AggregationPipeline::new()
        .sort(vec![SortField::desc("quantity")])
        .limit(2);
    let result = pipeline.execute(&docs);
    println!("Top 2 orders by quantity: {} results", result.len());

    std::fs::remove_file("agg_example.pdb").ok();
    Ok(())
}
