use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn bench_insert(c: &mut Criterion) {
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

fn bench_insert_batch(c: &mut Criterion) {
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

    c.bench_function("find_one_linear_scan", |b| {
        b.iter(|| {
            col.find_one(&Filter::eq(
                "name",
                PocketValue::String("User500".to_string()),
            ));
        })
    });
}

fn bench_update_one(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    for i in 0..1000 {
        col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
            .unwrap();
    }

    c.bench_function("update_one_set", |b| {
        b.iter(|| {
            col.update_one(
                &Filter::eq("name", PocketValue::String("User500".to_string())),
                &UpdateExpression::new().set("age", PocketValue::Int(99)),
            )
            .unwrap();
        })
    });
}

criterion_group!(
    benches,
    bench_insert,
    bench_insert_batch,
    bench_find_one,
    bench_update_one
);
criterion_main!(benches);
