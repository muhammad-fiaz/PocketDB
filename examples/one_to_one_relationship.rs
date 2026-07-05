//! One-to-one relationship — users and their profiles joined via lookup.
use pocketdb::query::relationship_lookup::{LookupStage, execute_left_outer_join};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("rel_1to1.pdb"))?;

    let users = db.collection("users")?;
    let profiles = db.collection("profiles")?;

    // Insert users
    for (uid, name, email) in [
        ("u1", "Alice", "alice@example.com"),
        ("u2", "Bob", "bob@example.com"),
    ] {
        let mut u = Document::new();
        u.set("uid", PocketValue::String(uid.into()));
        u.set("name", PocketValue::String(name.into()));
        u.set("email", PocketValue::String(email.into()));
        users.insert(u)?;
    }

    // Insert profiles (one per user)
    for (uid, bio, website) in [
        ("u1", "Backend engineer", "alice.dev"),
        ("u2", "Product designer", "bob.design"),
    ] {
        let mut p = Document::new();
        p.set("user_id", PocketValue::String(uid.into()));
        p.set("bio", PocketValue::String(bio.into()));
        p.set("website", PocketValue::String(website.into()));
        profiles.insert(p)?;
    }

    // Left outer join: each user gets their profile embedded
    let user_docs = users.all_documents();
    let profile_docs = profiles.all_documents();
    let stage = LookupStage::new("profiles", "uid", "user_id", "profile");
    let result = execute_left_outer_join(&user_docs, &profile_docs, &stage)?;

    println!("Users with profiles:");
    for doc in &result {
        let name = doc.get("name").unwrap();
        let profile = doc.get("profile").unwrap();
        println!("  {} → {:?}", name, profile);
    }
    assert_eq!(result.len(), 2);

    // Each user has exactly 1 profile
    for doc in &result {
        if let Some(PocketValue::Array(arr)) = doc.get("profile") {
            assert_eq!(arr.len(), 1, "each user should have exactly one profile");
        }
    }

    println!("\n✅ one_to_one_relationship example completed successfully");
    Ok(())
}
