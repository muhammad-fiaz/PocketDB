use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn bench_btree_index_lookup(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    col.create_index(IndexSpec::single("email").unique(true))
        .unwrap();
    for i in 0..10000 {
        col.insert(doc! {
            "name" => format!("User{i}"),
            "email" => format!("user{i}@test.com")
        })
        .unwrap();
    }

    c.bench_function("btree_index_lookup_10k", |b| {
        b.iter(|| {
            col.find_one(&Filter::eq(
                "email",
                PocketValue::String("user5000@test.com".to_string()),
            ));
        })
    });
}

fn bench_hash_index_lookup(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    col.create_index(IndexSpec::single("name").hash()).unwrap();
    for i in 0..10000 {
        col.insert(doc! {
            "name" => format!("User{i}"),
            "email" => format!("user{i}@test.com")
        })
        .unwrap();
    }

    c.bench_function("hash_index_lookup_10k", |b| {
        b.iter(|| {
            col.find_one(&Filter::eq(
                "name",
                PocketValue::String("User5000".to_string()),
            ));
        })
    });
}

fn bench_full_scan_vs_index(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    col.create_index(IndexSpec::single("email")).unwrap();
    for i in 0..10000 {
        col.insert(doc! {
            "name" => format!("User{i}"),
            "email" => format!("user{i}@test.com"),
            "extra" => "data"
        })
        .unwrap();
    }

    c.bench_function("full_scan_10k", |b| {
        b.iter(|| {
            col.find(&Filter::eq(
                "email",
                PocketValue::String("user5000@test.com".to_string()),
            ));
        })
    });
}

fn bench_index_create(c: &mut Criterion) {
    c.bench_function("create_btree_index_10k", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("users").unwrap();
                for i in 0..10000 {
                    col.insert(doc! {
                        "name" => format!("User{i}"),
                        "email" => format!("user{i}@test.com")
                    })
                    .unwrap();
                }
                (col, dir)
            },
            |(col, _dir)| {
                col.create_index(IndexSpec::single("email")).unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_btree_index_lookup,
    bench_hash_index_lookup,
    bench_full_scan_vs_index,
    bench_index_create,
);
criterion_main!(benches);
