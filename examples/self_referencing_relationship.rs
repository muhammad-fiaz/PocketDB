//! Self-referencing relationship — employees with a manager_id pointing to themselves.
use pocketdb::query::relationship_lookup::{LookupStage, execute_left_outer_join};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("self_ref.pdb"))?;

    let employees = db.collection("employees")?;

    // Org chart: CEO → VP → Manager → Employee
    for (eid, name, manager_id) in [
        ("e1", "CEO", None),
        ("e2", "VP Eng", Some("e1")),
        ("e3", "VP Sales", Some("e1")),
        ("e4", "Manager", Some("e2")),
        ("e5", "Alice", Some("e4")),
        ("e6", "Bob", Some("e4")),
    ] {
        let mut e = Document::new();
        e.set("eid", PocketValue::String(eid.into()));
        e.set("name", PocketValue::String(name.into()));
        if let Some(mid) = manager_id {
            e.set("manager_id", PocketValue::String(mid.into()));
        } else {
            e.set("manager_id", PocketValue::Null);
        }
        employees.insert(e)?;
    }

    // Self join: each employee gets their manager's data embedded
    let emp_docs = employees.all_documents();
    let stage = LookupStage::new("employees", "manager_id", "eid", "manager");
    let result = execute_left_outer_join(&emp_docs, &emp_docs, &stage)?;

    println!("Employee → Manager relationships:");
    for doc in &result {
        let name = doc.get("name").unwrap();
        if let Some(PocketValue::Array(mgr_arr)) = doc.get("manager") {
            if mgr_arr.is_empty() {
                println!("  {} → (no manager — top of org chart)", name);
            } else if let Some(PocketValue::Object(mgr)) = mgr_arr.first() {
                let mgr_name = mgr.get("name").map(|v| format!("{v}")).unwrap_or_default();
                println!("  {} → {}", name, mgr_name);
            }
        }
    }
    assert_eq!(
        result.len(),
        6,
        "all 6 employees must be present in self join"
    );

    println!("\n✅ self_referencing_relationship example completed successfully");
    Ok(())
}
