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
        let tags = PocketValue::Array(vec![
            PocketValue::String("rust".to_string()),
            PocketValue::String("database".to_string()),
            PocketValue::String("embedded".to_string()),
        ]);
        let mut doc = Document::new();
        doc.set("name", PocketValue::String(format!("Item{i}")));
        doc.set("value", PocketValue::Int((i as i64) * 10));
        doc.set(
            "category",
            PocketValue::String(
                if i % 3 == 0 {
                    "A"
                } else if i % 3 == 1 {
                    "B"
                } else {
                    "C"
                }
                .to_string(),
            ),
        );
        doc.set("active", PocketValue::Bool(i % 2 == 0));
        doc.set("tags", tags);
        col.insert(doc).unwrap();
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

fn bench_filter_ne(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_ne_10k", |b| {
        b.iter(|| {
            col.count(&Filter::ne(
                "category",
                PocketValue::String("A".to_string()),
            ))
            .unwrap();
        })
    });
}

fn bench_filter_gt(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_gt_10k", |b| {
        b.iter(|| {
            col.count(&Filter::gt("value", PocketValue::Int(50000)))
                .unwrap();
        })
    });
}

fn bench_filter_gte_lte_range(c: &mut Criterion) {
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

fn bench_filter_in(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_in_10k", |b| {
        b.iter(|| {
            col.count(&Filter::in_list(
                "category",
                vec![
                    PocketValue::String("A".to_string()),
                    PocketValue::String("B".to_string()),
                ],
            ))
            .unwrap();
        })
    });
}

fn bench_filter_or(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_or_10k", |b| {
        b.iter(|| {
            col.count(&Filter::or(
                Filter::eq("category", PocketValue::String("A".to_string())),
                Filter::eq("category", PocketValue::String("B".to_string())),
            ))
            .unwrap();
        })
    });
}

fn bench_filter_and_complex(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_and_complex_10k", |b| {
        b.iter(|| {
            col.count(&Filter::and(
                Filter::eq("active", PocketValue::Bool(true)),
                Filter::and(
                    Filter::gte("value", PocketValue::Int(10000)),
                    Filter::lte("value", PocketValue::Int(90000)),
                ),
            ))
            .unwrap();
        })
    });
}

fn bench_filter_exists(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_exists_10k", |b| {
        b.iter(|| {
            col.count(&Filter::exists("name", true)).unwrap();
        })
    });
}

fn bench_filter_starts_with(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_starts_with_10k", |b| {
        b.iter(|| {
            col.count(&Filter::starts_with("name", "Item5")).unwrap();
        })
    });
}

fn bench_filter_regex(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_regex_10k", |b| {
        b.iter(|| {
            col.count(&Filter::regex("name", r"Item\d{4}")).unwrap();
        })
    });
}

fn bench_filter_all(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_all_10k", |b| {
        b.iter(|| {
            col.count(&Filter::all(
                "tags",
                vec![
                    PocketValue::String("rust".to_string()),
                    PocketValue::String("database".to_string()),
                ],
            ))
            .unwrap();
        })
    });
}

fn bench_filter_size(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("filter_size_10k", |b| {
        b.iter(|| {
            col.count(&Filter::size("tags", 3)).unwrap();
        })
    });
}

criterion_group!(
    benches,
    bench_filter_eq,
    bench_filter_ne,
    bench_filter_gt,
    bench_filter_gte_lte_range,
    bench_filter_in,
    bench_filter_or,
    bench_filter_and_complex,
    bench_filter_exists,
    bench_filter_starts_with,
    bench_filter_regex,
    bench_filter_all,
    bench_filter_size,
);
criterion_main!(benches);
