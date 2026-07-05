use criterion::{Criterion, criterion_group, criterion_main};
use pocketdb::doc;
use pocketdb::prelude::*;
use pocketdb::query::{Accumulator, AccumulatorOp, PipelineStage, Projection, SortField};
use tempfile::tempdir;

fn setup_collection(n: usize) -> (tempfile::TempDir, std::sync::Arc<Collection>) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("items").unwrap();
    for i in 0..n {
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
        col.insert(doc).unwrap();
    }
    (dir, col)
}

fn bench_update_one_set(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("update_one_set_10k", |b| {
        b.iter(|| {
            col.update_one(
                &Filter::eq("name", PocketValue::String("Item5000".to_string())),
                &UpdateExpression::new().set("updated", PocketValue::Bool(true)),
            )
            .unwrap();
        })
    });
}

fn bench_update_one_inc(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("update_one_inc_10k", |b| {
        b.iter(|| {
            col.update_one(
                &Filter::eq("name", PocketValue::String("Item5000".to_string())),
                &UpdateExpression::new().inc("value", PocketValue::Int(1)),
            )
            .unwrap();
        })
    });
}

fn bench_update_many(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("update_many_10k", |b| {
        b.iter(|| {
            col.update_many(
                &Filter::eq("category", PocketValue::String("A".to_string())),
                &UpdateExpression::new().set("updated", PocketValue::Bool(true)),
            )
            .unwrap();
        })
    });
}

fn bench_delete_one(c: &mut Criterion) {
    c.bench_function("delete_one_10k", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("items").unwrap();
                for i in 0..10000 {
                    col.insert(doc! { "name" => format!("Item{i}"), "value" => i as i64 })
                        .unwrap();
                }
                (col, dir)
            },
            |(col, _dir)| {
                col.delete_one(&Filter::eq(
                    "name",
                    PocketValue::String("Item5000".to_string()),
                ))
                .unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_delete_many(c: &mut Criterion) {
    c.bench_function("delete_many_10k", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("items").unwrap();
                for i in 0..10000 {
                    col.insert(doc! {
                        "name" => format!("Item{i}"),
                        "category" => if i % 2 == 0 { "A" } else { "B" }
                    })
                    .unwrap();
                }
                (col, dir)
            },
            |(col, _dir)| {
                col.delete_many(&Filter::eq(
                    "category",
                    PocketValue::String("A".to_string()),
                ))
                .unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_aggregation_group(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("agg_group_count_10k", |b| {
        b.iter(|| {
            let _ = col
                .aggregate()
                .add_stage(PipelineStage::Group {
                    id: Some("category".to_string()),
                    accumulators: vec![Accumulator {
                        field: "count".to_string(),
                        op: AccumulatorOp::Count,
                        input_field: "_id".to_string(),
                    }],
                })
                .execute(&col.all_documents());
        })
    });
}

fn bench_aggregation_match_sort_limit(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("agg_match_sort_limit_10k", |b| {
        b.iter(|| {
            let _ = col
                .aggregate()
                .match_(Filter::gte("value", PocketValue::Int(25000)))
                .sort(vec![SortField::desc("value")])
                .limit(100)
                .execute(&col.all_documents());
        })
    });
}

fn bench_aggregation_project(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("agg_project_10k", |b| {
        b.iter(|| {
            let _ = col
                .aggregate()
                .project(Projection::include(&["name", "value"]))
                .execute(&col.all_documents());
        })
    });
}

fn bench_aggregation_unwind(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("items").unwrap();
    for i in 0..5000 {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String(format!("Item{i}")));
        doc.set(
            "tags",
            PocketValue::Array(vec![
                PocketValue::String("rust".to_string()),
                PocketValue::String("db".to_string()),
                PocketValue::String("fast".to_string()),
            ]),
        );
        col.insert(doc).unwrap();
    }
    c.bench_function("agg_unwind_5k", |b| {
        b.iter(|| {
            let _ = col.aggregate().unwind("tags").execute(&col.all_documents());
        })
    });
}

fn bench_count(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("count_all_10k", |b| {
        b.iter(|| {
            col.count(&Filter::always_true()).unwrap();
        })
    });
}

fn bench_distinct(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("distinct_10k", |b| {
        b.iter(|| {
            col.distinct("category", &Filter::always_true()).unwrap();
        })
    });
}

fn bench_upsert(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("upsert_10k", |b| {
        b.iter(|| {
            col.upsert(
                &Filter::eq("name", PocketValue::String("Item9999".to_string())),
                &doc! { "name" => "Item9999", "value" => 99990 },
            )
            .unwrap();
        })
    });
}

fn bench_replace_one(c: &mut Criterion) {
    let (_dir, col) = setup_collection(10000);
    c.bench_function("replace_one_10k", |b| {
        b.iter(|| {
            col.replace_one(
                &Filter::eq("name", PocketValue::String("Item5000".to_string())),
                &doc! { "name" => "Item5000", "value" => 50000, "replaced" => true },
            )
            .unwrap();
        })
    });
}

fn bench_bulk_write(c: &mut Criterion) {
    c.bench_function("bulk_write_mixed_100", |b| {
        b.iter_batched(
            || {
                let dir = tempdir().unwrap();
                let db = Database::open(dir.path().join("bench.pdb")).unwrap();
                let col = db.collection("items").unwrap();
                for i in 0..1000 {
                    col.insert(doc! { "name" => format!("Item{i}"), "value" => i as i64 })
                        .unwrap();
                }
                (col, dir)
            },
            |(col, _dir)| {
                let ops = vec![
                    BulkOp::Insert(doc! { "name" => "NewItem", "value" => 999 }),
                    BulkOp::UpdateOne(
                        Filter::eq("name", PocketValue::String("Item500".into())),
                        UpdateExpression::new().inc("value", PocketValue::Int(1)),
                    ),
                    BulkOp::DeleteOne(Filter::eq("name", PocketValue::String("Item999".into()))),
                ];
                col.bulk_write(ops).unwrap();
            },
            criterion::BatchSize::SmallInput,
        )
    });
}

fn bench_validate(c: &mut Criterion) {
    let dir = tempdir().unwrap();
    let db = Database::open(dir.path().join("bench.pdb")).unwrap();
    let col = db.collection("users").unwrap();
    for i in 0..1000 {
        col.insert(doc! { "name" => format!("User{i}") }).unwrap();
    }

    c.bench_function("validate_db", |b| {
        b.iter(|| {
            db.validate().unwrap();
        })
    });
}

criterion_group!(
    benches,
    bench_update_one_set,
    bench_update_one_inc,
    bench_update_many,
    bench_delete_one,
    bench_delete_many,
    bench_aggregation_group,
    bench_aggregation_match_sort_limit,
    bench_aggregation_project,
    bench_aggregation_unwind,
    bench_count,
    bench_distinct,
    bench_upsert,
    bench_replace_one,
    bench_bulk_write,
    bench_validate,
);
criterion_main!(benches);
