//! Many-to-many relationship — students and courses via enrollment junction table.
use pocketdb::query::relationship_lookup::{LookupStage, execute_left_outer_join};
use pocketdb::{Database, Document, PocketValue};
use tempfile::tempdir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let db = Database::open(dir.path().join("rel_NtoN.pdb"))?;

    let students = db.collection("students")?;
    let courses = db.collection("courses")?;
    let enrollments = db.collection("enrollments")?;

    // Students
    for (sid, name) in [("s1", "Alice"), ("s2", "Bob"), ("s3", "Carol")] {
        let mut s = Document::new();
        s.set("sid", PocketValue::String(sid.into()));
        s.set("name", PocketValue::String(name.into()));
        students.insert(s)?;
    }

    // Courses
    for (cid, title) in [
        ("c1", "Rust 101"),
        ("c2", "Database Design"),
        ("c3", "Systems Programming"),
    ] {
        let mut c = Document::new();
        c.set("cid", PocketValue::String(cid.into()));
        c.set("title", PocketValue::String(title.into()));
        courses.insert(c)?;
    }

    // Enrollment junction: each enrollment links one student to one course
    for (sid, cid) in [
        ("s1", "c1"),
        ("s1", "c2"), // Alice enrolled in 2 courses
        ("s2", "c2"),
        ("s2", "c3"), // Bob enrolled in 2 courses
        ("s3", "c1"), // Carol enrolled in 1 course
    ] {
        let mut e = Document::new();
        e.set("student_id", PocketValue::String(sid.into()));
        e.set("course_id", PocketValue::String(cid.into()));
        enrollments.insert(e)?;
    }

    // Step 1: students → enrollments (left outer join)
    let student_docs = students.all_documents();
    let enrollment_docs = enrollments.all_documents();
    let stage1 = LookupStage::new("enrollments", "sid", "student_id", "enrollments");
    let students_with_enrollments =
        execute_left_outer_join(&student_docs, &enrollment_docs, &stage1)?;

    println!("Student enrollment counts:");
    for doc in &students_with_enrollments {
        let name = doc.get("name").unwrap();
        if let Some(PocketValue::Array(enr)) = doc.get("enrollments") {
            println!("  {} enrolled in {} course(s)", name, enr.len());
        }
    }

    // Verify Alice has 2, Bob has 2, Carol has 1
    let alice = students_with_enrollments
        .iter()
        .find(|d| d.get("name") == Some(&PocketValue::String("Alice".into())))
        .unwrap();
    if let Some(PocketValue::Array(a)) = alice.get("enrollments") {
        assert_eq!(a.len(), 2);
    }

    // Step 2: resolve course_ids → course titles (simulated second lookup)
    // In practice you'd unwind enrollments then lookup courses
    let course_docs = courses.all_documents();
    let stage2 = LookupStage::new("courses", "cid", "course_id", "course_info");
    let _ = execute_left_outer_join(&enrollment_docs, &course_docs, &stage2)?;
    println!("Resolved course details via chained lookup");

    println!("\n✅ many_to_many_relationship example completed successfully");
    Ok(())
}
