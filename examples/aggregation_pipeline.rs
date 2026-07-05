//! Aggregation pipeline — group, sort, count, unwind, project, match.
use pocketdb::query::aggregation_pipeline::{
    Accumulator, AccumulatorOp, AggregationPipeline, PipelineStage,
};
use pocketdb::query::projection::Projection;
use pocketdb::query::{Filter, sort::SortField};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("test.pdb"))?;
    let sales = db.collection("sales")?;

    // Insert sales records
    let records = [
        ("Alice", "electronics", 1200, 2),
        ("Bob", "clothing", 85, 5),
        ("Alice", "clothing", 120, 3),
        ("Carol", "electronics", 950, 1),
        ("Bob", "electronics", 800, 2),
        ("Carol", "clothing", 45, 8),
        ("Alice", "electronics", 600, 4),
    ];
    for (rep, category, price, qty) in records {
        let mut d = Document::new();
        d.set("rep", PocketValue::String(rep.into()));
        d.set("category", PocketValue::String(category.into()));
        d.set("price", PocketValue::Int(price));
        d.set("qty", PocketValue::Int(qty));
        d.set("revenue", PocketValue::Int(price * qty));
        sales.insert(d)?;
    }
    println!("Inserted {} sales records", sales.len());

    let all_docs = sales.all_documents();

    // --- $match + $count ---
    let electronics_count = AggregationPipeline::new()
        .match_(Filter::eq(
            "category",
            PocketValue::String("electronics".into()),
        ))
        .count("total")
        .execute(&all_docs)?;
    println!(
        "\nElectronics records: {:?}",
        electronics_count[0].get("total")
    );

    // --- $group by category with sum + avg ---
    let by_category = AggregationPipeline::new()
        .add_stage(PipelineStage::Group {
            id: Some("category".to_string()),
            accumulators: vec![
                Accumulator {
                    field: "total_revenue".into(),
                    op: AccumulatorOp::Sum,
                    input_field: "revenue".into(),
                },
                Accumulator {
                    field: "avg_price".into(),
                    op: AccumulatorOp::Avg,
                    input_field: "price".into(),
                },
                Accumulator {
                    field: "count".into(),
                    op: AccumulatorOp::Count,
                    input_field: "rep".into(),
                },
            ],
        })
        .sort(vec![SortField::desc("total_revenue")])
        .execute(&all_docs)?;
    println!("\nRevenue by category:");
    for doc in &by_category {
        println!(
            "  {:?} — revenue={:?}, avg_price={:?}, count={:?}",
            doc.get("_id"),
            doc.get("total_revenue"),
            doc.get("avg_price"),
            doc.get("count")
        );
    }

    // --- $unwind on tags array ---
    let mut tagged = Document::new();
    tagged.set("rep", PocketValue::String("Alice".into()));
    tagged.set(
        "tags",
        PocketValue::Array(vec![
            PocketValue::String("vip".into()),
            PocketValue::String("preferred".into()),
            PocketValue::String("early_adopter".into()),
        ]),
    );
    let tagged_docs = vec![tagged];
    let unwound = AggregationPipeline::new()
        .unwind("tags")
        .execute(&tagged_docs)?;
    println!("\nUnwound tags: {} documents", unwound.len()); // 3

    // --- $project (include only rep, category) ---
    let projected = AggregationPipeline::new()
        .project(Projection::include(&["rep", "category"]))
        .execute(&all_docs)?;
    println!("\nProjected fields:");
    assert!(
        projected[0].get("price").is_none(),
        "price must be excluded"
    );
    println!(
        "  rep: {:?}, category: {:?}",
        projected[0].get("rep"),
        projected[0].get("category")
    );

    // --- $sort + $skip + $limit (pagination) ---
    let page2 = AggregationPipeline::new()
        .sort(vec![SortField::desc("revenue")])
        .skip(3)
        .limit(3)
        .execute(&all_docs)?;
    println!(
        "\nPage 2 of sales (sorted by revenue desc): {} docs",
        page2.len()
    );

    // --- $set + $unset ---
    let with_vat = AggregationPipeline::new()
        .set("vat_rate", PocketValue::Float(0.2))
        .unset("qty")
        .execute(&all_docs)?;
    assert!(with_vat[0].get("vat_rate").is_some());
    assert!(with_vat[0].get("qty").is_none());
    println!("\nSet vat_rate, unset qty on all docs ✅");

    println!("\n✅ aggregation_pipeline example completed successfully");
    Ok(())
}
