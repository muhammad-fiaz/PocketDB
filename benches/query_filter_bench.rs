use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::TempDir;
use tempfile::tempdir;

fn setup_collection(n: usize) -> (TempDir, std::sync::Arc<Collection>) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("items").unwrap();
    for i in 0..n {
        col.insert(doc! {
            "name" => format!("Item{i}"),
            "value" => (i as i64) * 10,
            "category" => if i % 2 == 0 { "A" } else { "B" }
        })
        .unwrap();
    }
    (dir, col)
}

fn bench_filter_eq(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_eq_10k", |b| {
        b.iter(|| {
            col.count(&Filter::eq(
                "name",
                PocketValue::String("Item5000".to_string()),
            ))
            .unwrap();
        })
    });
}

fn bench_filter_range(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_range_10k", |b| {
        b.iter(|| {
            col.count(&Filter::and(
                Filter::gte("value", PocketValue::Int(25000)),
                Filter::lte("value", PocketValue::Int(75000)),
            ))
            .unwrap();
        })
    });
}

criterion_group!(benches, bench_filter_eq, bench_filter_range);
criterion_main!(benches);
