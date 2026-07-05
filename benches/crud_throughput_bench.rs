use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn bench_insert_single(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();

    c.bench_function("insert_single", |b| {
        b.iter(|| {
            col.insert(doc! { "name" => "User", "age" => 25, "email" => "user@test.com" })
                .unwrap();
        })
    });
}

fn bench_insert_batch_100(c: &mut Criterion) {
    c.bench_function("insert_batch_100", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("users").unwrap();
                let docs: Vec<Document> = (0..100)
                    .map(|i| doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
                    .collect();
                (col, docs, dir)
            },
            |(col, docs, _dir)| {
                col.insert_many(docs).unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_insert_batch_1000(c: &mut Criterion) {
    c.bench_function("insert_batch_1000", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("users").unwrap();
                let docs: Vec<Document> = (0..1000)
                    .map(|i| doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
                    .collect();
                (col, docs, dir)
            },
            |(col, docs, _dir)| {
                col.insert_many(docs).unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_find_one(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    for i in 0..1000 {
        col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
            .unwrap();
    }

    c.bench_function("find_one_1k", |b| {
        b.iter(|| {
            col.find_one(&Filter::eq(
                "name",
                PocketValue::String("User500".to_string()),
            ));
        })
    });
}

fn bench_find_many(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    for i in 0..10000 {
        col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
            .unwrap();
    }

    c.bench_function("find_many_range_10k", |b| {
        b.iter(|| {
            col.find(&Filter::and(
                Filter::gte("age", PocketValue::Int(25)),
                Filter::lte("age", PocketValue::Int(50)),
            ));
        })
    });
}

fn bench_find_with_sort(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    for i in 0..5000 {
        col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
            .unwrap();
    }

    c.bench_function("find_sort_limit_5k", |b| {
        b.iter(|| {
            col.query(&Filter::always_true())
                .sort("age", pocketdb::query::SortDirection::Asc)
                .limit(100)
                .exec();
        })
    });
}

criterion_group!(
    benches,
    bench_insert_single,
    bench_insert_batch_100,
    bench_insert_batch_1000,
    bench_find_one,
    bench_find_many,
    bench_find_with_sort,
);
criterion_main!(benches);
