//! Full-text search — demonstrates prefix, substring, and regex field filtering.
use pocketdb::query::Filter;
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("test.pdb"))?;
    let articles = db.collection("articles")?;

    let texts = [
        (
            "Rust Programming Basics",
            "Rust is a systems programming language focused on safety.",
        ),
        (
            "Advanced Rust Patterns",
            "Explore advanced patterns in Rust including traits, lifetimes, and macros.",
        ),
        (
            "Database Design Principles",
            "How to design scalable and normalized relational databases.",
        ),
        (
            "NoSQL Document Stores",
            "PocketDB, CouchDB, and other NoSQL databases are document-oriented stores.",
        ),
        (
            "Embedded Systems in Rust",
            "Building firmware and low-level software with Rust on embedded platforms.",
        ),
        (
            "Postgres vs SQLite",
            "Comparing PostgreSQL and SQLite for embedded and server use cases.",
        ),
    ];

    for (title, body) in texts {
        let mut d = Document::new();
        d.set("title", PocketValue::String(title.into()));
        d.set("body", PocketValue::String(body.into()));
        articles.insert(d)?;
    }
    println!("Inserted {} articles", articles.len());

    // --- StartsWith: titles starting with "Rust" ---
    let rust_first = articles.find(&Filter::starts_with("title", "Rust"));
    println!("\nTitles starting with 'Rust' ({}): ", rust_first.len());
    for a in &rust_first {
        println!("  {:?}", a.get("title"));
    }
    assert_eq!(rust_first.len(), 1);

    // --- EndsWith: titles ending with "Rust" ---
    let ends_rust = articles.find(&Filter::ends_with("title", "Rust"));
    println!("\nTitles ending with 'Rust' ({}): ", ends_rust.len());
    for a in &ends_rust {
        println!("  {:?}", a.get("title"));
    }
    assert_eq!(ends_rust.len(), 1);

    // --- Contains: body contains "NoSQL" ---
    let nosql_results = articles.find(&Filter::contains(
        "body",
        PocketValue::String("NoSQL".into()),
    ));
    println!(
        "\nArticles with 'NoSQL' in body ({}): ",
        nosql_results.len()
    );
    for a in &nosql_results {
        println!("  {:?}", a.get("title"));
    }
    assert_eq!(nosql_results.len(), 1);

    // --- Regex: titles matching /^.*SQL.*$/ ---
    let sql_results = articles.find(&Filter::regex("title", "SQL"));
    println!(
        "\nArticles with title matching regex 'SQL' ({}): ",
        sql_results.len()
    );
    for a in &sql_results {
        println!("  {:?}", a.get("title"));
    }
    // "Postgres vs SQLite", "Database Design Principles" matches? — only SQLite one
    assert!(!sql_results.is_empty());

    // --- Chained AND filter ---
    let rust_and_pattern = articles.find(&Filter::and(
        Filter::starts_with("title", "Advanced"),
        Filter::contains("body", PocketValue::String("traits".into())),
    ));
    println!("\nAdvanced + traits: {} result(s)", rust_and_pattern.len());
    assert_eq!(rust_and_pattern.len(), 1);

    println!("\n✅ full_text_search_filters example completed successfully");
    Ok(())
}
