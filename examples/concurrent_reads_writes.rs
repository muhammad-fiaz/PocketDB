//! Concurrent reads and writes — multiple threads reading while writes happen.
use pocketdb::query::Filter;
use pocketdb::{Database, Document, PocketValue};
use std::sync::Arc;
use std::thread;
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Arc::new(Database::open(dir.path().join("concurrent.pdb"))?);

    // Seed with 100 documents
    {
        let col = db.collection("records")?;
        for i in 0..100i64 {
            let mut d = Document::new();
            d.set("idx", PocketValue::Int(i));
            d.set("value", PocketValue::Int(i * i));
            col.insert(d)?;
        }
        println!("Seeded 100 records");
    }

    // Spawn 4 reader threads and 2 writer threads
    let mut handles = vec![];

    // Readers
    for reader_id in 0..4 {
        let db_clone = Arc::clone(&db);
        let handle = thread::spawn(move || {
            let col = db_clone.collection("records").unwrap();
            let found = col.find(&Filter::gte("idx", PocketValue::Int(50)));
            println!(
                "Reader {reader_id}: found {} docs with idx >= 50",
                found.len()
            );
            assert!(found.len() >= 50, "must find at least 50 docs");
        });
        handles.push(handle);
    }

    // Writers
    for writer_id in 0..2 {
        let db_clone = Arc::clone(&db);
        let handle = thread::spawn(move || {
            let col = db_clone.collection("records").unwrap();
            let mut d = Document::new();
            d.set("idx", PocketValue::Int(100 + writer_id));
            d.set("source", PocketValue::String("concurrent_writer".into()));
            col.insert(d).unwrap();
            println!("Writer {writer_id}: inserted new record");
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().expect("thread panicked");
    }

    let col = db.collection("records")?;
    println!(
        "Final record count: {} (100 seed + 2 concurrent inserts = 102)",
        col.len()
    );
    assert_eq!(col.len(), 102, "must have all seed + written records");

    println!("\n✅ concurrent_reads_writes example completed successfully");
    Ok(())
}
