use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use tempfile::tempdir;

fn bench_transaction_commit(c: &mut Criterion) {
    c.bench_function("transaction_commit_100_inserts", |b| {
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

fn bench_transaction_rollback(c: &mut Criterion) {
    c.bench_function("transaction_rollback_100_inserts", |b| {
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

criterion_group!(
    benches,
    bench_transaction_commit,
    bench_transaction_rollback
);
criterion_main!(benches);
