//! TTL (time-to-live) index — documents expire automatically after a set duration.
use pocketdb::index::{IndexSpec, IndexType};
use pocketdb::{Database, Document, PocketValue};

use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("test.pdb"))?;
    let sessions = db.collection("sessions")?;

    // Create a TTL index: documents expire 60 seconds after their `created_at` value.
    sessions.create_index(IndexSpec {
        name: "session_ttl".to_string(),
        fields: vec!["created_at".to_string()],
        index_type: IndexType::Ttl(60_000), // 60 seconds in ms
        unique: false,
    })?;
    println!("Created TTL index (expires after 60s)");

    // Verify the TTL index appears in the list
    let indexes = sessions.list_indexes();
    assert!(
        indexes.contains(&"session_ttl".to_string()),
        "TTL index must be listed"
    );
    println!("Indexes: {:?}", indexes);

    // Insert a fresh session
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis() as i64;
    let mut fresh_session = Document::new();
    fresh_session.set("user_id", PocketValue::String("u1".into()));
    fresh_session.set("token", PocketValue::String("abc123".into()));
    fresh_session.set("created_at", PocketValue::Int(now_ms));
    sessions.insert(fresh_session)?;
    println!("Inserted fresh session (created_at = now)");
    assert_eq!(sessions.len(), 1);

    // TTL sweep — no documents are expired yet (created 0ms ago, TTL is 60s)
    let purged = sessions.sweep_ttl()?;
    println!("TTL sweep (0s old, 60s TTL): purged {purged} sessions");
    assert_eq!(purged, 0, "fresh session must not be purged");
    assert_eq!(sessions.len(), 1, "fresh session must remain");

    // Demonstrate TTL index structure directly using TtlIndex
    {
        use pocketdb::document::ObjectId;
        use pocketdb::index::TtlIndex;

        let mut ttl_idx = TtlIndex::new("demo_ttl", "created_at", 0); // 0ms TTL → instant expire
        let id = ObjectId::new();
        let epoch_ms = 0u64; // created at Unix epoch — definitely expired
        ttl_idx.insert(epoch_ms, id);

        let expired = ttl_idx.expired_documents();
        println!("\nDirect TtlIndex demo:");
        println!("  Tracked entries: {}", ttl_idx.entry_count());
        println!("  Expired entries: {}", expired.len());
        assert_eq!(expired.len(), 1, "epoch-created document must be expired");

        let not_yet_expired = TtlIndex::new("future_ttl", "created_at", 60_000);
        assert_eq!(not_yet_expired.expired_count(), 0);
        println!(
            "  Future TTL index expired count: {}",
            not_yet_expired.expired_count()
        );
    }

    // Drop the TTL index
    sessions.drop_index("session_ttl")?;
    assert_eq!(sessions.list_indexes().len(), 0);
    println!("\nDropped TTL index ✅");

    println!("\n✅ ttl_index example completed successfully");
    Ok(())
}
