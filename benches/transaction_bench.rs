use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn bench_transaction_commit_100(c: &mut Criterion) {
    c.bench_function("tx_commit_100_inserts", |b| {
        b.iter(|| {
            let dir = tempdir().unwrap();
            let db = Database::open(dir.path().join("bench.pdb")).unwrap();
            let mut tx = db.begin_transaction().unwrap();
            {
                let mut col = tx.collection("users").unwrap();
                for i in 0..100 {
                    col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
                        .unwrap();
                }
            }
            tx.commit().unwrap();
        })
    });
}

fn bench_transaction_commit_1000(c: &mut Criterion) {
    c.bench_function("tx_commit_1000_inserts", |b| {
        b.iter(|| {
            let dir = tempdir().unwrap();
            let db = Database::open(dir.path().join("bench.pdb")).unwrap();
            let mut tx = db.begin_transaction().unwrap();
            {
                let mut col = tx.collection("users").unwrap();
                for i in 0..1000 {
                    col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
                        .unwrap();
                }
            }
            tx.commit().unwrap();
        })
    });
}

fn bench_transaction_rollback(c: &mut Criterion) {
    c.bench_function("tx_rollback_100_inserts", |b| {
        b.iter(|| {
            let dir = tempdir().unwrap();
            let db = Database::open(dir.path().join("bench.pdb")).unwrap();
            let mut tx = db.begin_transaction().unwrap();
            {
                let mut col = tx.collection("users").unwrap();
                for i in 0..100 {
                    col.insert(doc! { "name" => format!("User{i}"), "age" => (i % 100) as i64 })
                        .unwrap();
                }
            }
            tx.rollback().unwrap();
        })
    });
}

fn bench_transaction_multi_collection(c: &mut Criterion) {
    c.bench_function("tx_multi_collection_commit", |b| {
        b.iter(|| {
            let dir = tempdir().unwrap();
            let db = Database::open(dir.path().join("bench.pdb")).unwrap();
            let mut tx = db.begin_transaction().unwrap();
            for i in 0..50 {
                let mut users = tx.collection("users").unwrap();
                users.insert(doc! { "name" => format!("User{i}") }).unwrap();
                drop(users);
                let mut orders = tx.collection("orders").unwrap();
                orders
                    .insert(doc! { "item" => format!("Item{i}"), "qty" => (i as i64) + 1 })
                    .unwrap();
                drop(orders);
            }
            tx.commit().unwrap();
        })
    });
}

criterion_group!(
    benches,
    bench_transaction_commit_100,
    bench_transaction_commit_1000,
    bench_transaction_rollback,
    bench_transaction_multi_collection,
);
criterion_main!(benches);
