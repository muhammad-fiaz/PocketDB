//! Relationship lookup — joins between collections.
use crate::document::{Document, PocketValue};
use crate::error::Result;
use std::collections::HashMap;

/// Join type for lookup operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JoinType {
    /// Inner join — only documents with matches in both collections.
    Inner,
    /// Left outer join — all source documents, with matches from the target when available.
    #[default]
    LeftOuter,
    /// Right outer join — all target documents, with matches from the source when available.
    RightOuter,
    /// Full outer join — all documents from both collections.
    FullOuter,
}

/// A lookup stage specification.
#[derive(Debug, Clone)]
pub struct LookupStage {
    /// The foreign collection to join with.
    pub from: String,
    /// The field in the source collection to match on.
    pub local_field: String,
    /// The field in the foreign collection to match on.
    pub foreign_field: String,
    /// The output field name for the joined array.
    pub as_field: String,
    /// The type of join to perform.
    pub join_type: JoinType,
}

impl LookupStage {
    /// Creates a new lookup stage with a default left outer join type.
    pub fn new(from: &str, local_field: &str, foreign_field: &str, as_field: &str) -> Self {
        LookupStage {
            from: from.to_string(),
            local_field: local_field.to_string(),
            foreign_field: foreign_field.to_string(),
            as_field: as_field.to_string(),
            join_type: JoinType::LeftOuter,
        }
    }

    /// Sets the join type for this lookup stage.
    pub fn with_join_type(mut self, join_type: JoinType) -> Self {
        self.join_type = join_type;
        self
    }
}

/// Executes a lookup (join) between source documents and a target collection.
#[allow(dead_code)]
pub fn execute_lookup(
    source_docs: &[Document],
    target_docs: &[Document],
    stage: &LookupStage,
) -> Result<Vec<Document>> {
    match stage.join_type {
        JoinType::Inner => execute_inner_join(source_docs, target_docs, stage),
        JoinType::LeftOuter => execute_left_outer_join(source_docs, target_docs, stage),
        JoinType::RightOuter => execute_right_outer_join(source_docs, target_docs, stage),
        JoinType::FullOuter => execute_full_outer_join(source_docs, target_docs, stage),
    }
}

/// Builds a field-value → documents index for fast join lookups.
pub fn build_index(docs: &[Document], field: &str) -> HashMap<String, Vec<Document>> {
    let mut index: HashMap<String, Vec<Document>> = HashMap::new();
    for doc in docs {
        if let Some(val) = doc.get(field) {
            let key = format!("{val}");
            index.entry(key).or_default().push(doc.clone());
        }
    }
    index
}

/// Executes an inner join: only source documents with at least one matching target are returned.
pub fn execute_inner_join(
    source: &[Document],
    target: &[Document],
    stage: &LookupStage,
) -> Result<Vec<Document>> {
    let index = build_index(target, &stage.foreign_field);
    let mut result = Vec::new();
    for src in source {
        if let Some(local_val) = src.get(&stage.local_field) {
            let key = format!("{local_val}");
            if let Some(matches) = index.get(&key)
                && !matches.is_empty()
            {
                let mut doc = src.clone();
                doc.set(
                    &stage.as_field,
                    PocketValue::Array(
                        matches
                            .iter()
                            .map(|m| {
                                let mut obj = HashMap::new();
                                for (k, v) in m.iter() {
                                    obj.insert(k.to_string(), v.clone());
                                }
                                PocketValue::Object(obj)
                            })
                            .collect(),
                    ),
                );
                result.push(doc);
            }
        }
    }
    Ok(result)
}

/// Executes a left outer join: all source docs are returned; unmatched ones get empty arrays.
pub fn execute_left_outer_join(
    source: &[Document],
    target: &[Document],
    stage: &LookupStage,
) -> Result<Vec<Document>> {
    let index = build_index(target, &stage.foreign_field);
    let mut result = Vec::new();
    for src in source {
        let mut doc = src.clone();
        let joined = if let Some(local_val) = src.get(&stage.local_field) {
            let key = format!("{local_val}");
            index.get(&key).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        doc.set(
            &stage.as_field,
            PocketValue::Array(
                joined
                    .iter()
                    .map(|m| {
                        let mut obj = HashMap::new();
                        for (k, v) in m.iter() {
                            obj.insert(k.to_string(), v.clone());
                        }
                        PocketValue::Object(obj)
                    })
                    .collect(),
            ),
        );
        result.push(doc);
    }
    Ok(result)
}

/// Executes a right outer join: all target docs are returned; unmatched ones get empty arrays.
pub fn execute_right_outer_join(
    source: &[Document],
    target: &[Document],
    stage: &LookupStage,
) -> Result<Vec<Document>> {
    let index = build_index(source, &stage.local_field);
    let mut result = Vec::new();
    for tgt in target {
        let mut doc = tgt.clone();
        let foreign_val = tgt
            .get(&stage.foreign_field)
            .map(|v| format!("{v}"))
            .unwrap_or_default();
        let joined = index.get(&foreign_val).cloned().unwrap_or_default();
        doc.set(
            &stage.as_field,
            PocketValue::Array(
                joined
                    .iter()
                    .map(|m| {
                        let mut obj = HashMap::new();
                        for (k, v) in m.iter() {
                            obj.insert(k.to_string(), v.clone());
                        }
                        PocketValue::Object(obj)
                    })
                    .collect(),
            ),
        );
        result.push(doc);
    }
    Ok(result)
}

/// Executes a full outer join: all docs from both sides are returned.
pub fn execute_full_outer_join(
    source: &[Document],
    target: &[Document],
    stage: &LookupStage,
) -> Result<Vec<Document>> {
    let mut result = execute_left_outer_join(source, target, stage)?;

    let left_index: HashMap<String, bool> = source
        .iter()
        .filter_map(|s| s.get(&stage.local_field).map(|v| (format!("{v}"), true)))
        .collect();
    let _right_index = build_index(target, &stage.foreign_field);

    for tgt in target {
        let foreign_val = tgt
            .get(&stage.foreign_field)
            .map(|v| format!("{v}"))
            .unwrap_or_default();
        if !left_index.contains_key(&foreign_val) {
            let mut doc = tgt.clone();
            doc.set(&stage.as_field, PocketValue::Array(Vec::new()));
            result.push(doc);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(id: &str, name: &str) -> Document {
        let mut doc = Document::new();
        doc.set("_uid", PocketValue::String(id.to_string()));
        doc.set("name", PocketValue::String(name.to_string()));
        doc
    }

    fn order(id: &str, user_id: &str, item: &str) -> Document {
        let mut doc = Document::new();
        doc.set("_oid", PocketValue::String(id.to_string()));
        doc.set("user_id", PocketValue::String(user_id.to_string()));
        doc.set("item", PocketValue::String(item.to_string()));
        doc
    }

    // ── Left Outer Join ──────────────────────────────────────────────────────
    /// All source documents are returned; unmatched ones get an empty array.
    #[test]
    fn test_left_outer_join_all_sources_present() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob"), user("u3", "Carol")];
        let orders = vec![order("o1", "u1", "book"), order("o2", "u1", "pen")];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders");
        let result = execute_left_outer_join(&users, &orders, &stage).unwrap();
        assert_eq!(
            result.len(),
            3,
            "all 3 users must appear in left outer join"
        );
    }

    #[test]
    fn test_left_outer_join_unmatched_gets_empty_array() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let orders = vec![order("o1", "u1", "book")];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders");
        let result = execute_left_outer_join(&users, &orders, &stage).unwrap();
        // Bob (u2) has no orders — his "orders" field must be an empty array, NOT missing
        let bob = result
            .iter()
            .find(|d| d.get("name") == Some(&PocketValue::String("Bob".into())))
            .unwrap();
        assert_eq!(
            bob.get("orders"),
            Some(&PocketValue::Array(vec![])),
            "unmatched left document must get an empty array, not None"
        );
    }

    #[test]
    fn test_left_outer_join_matched_contains_array() {
        let users = vec![user("u1", "Alice")];
        let orders = vec![order("o1", "u1", "book"), order("o2", "u1", "pen")];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders");
        let result = execute_left_outer_join(&users, &orders, &stage).unwrap();
        let alice = &result[0];
        if let Some(PocketValue::Array(arr)) = alice.get("orders") {
            assert_eq!(arr.len(), 2, "Alice should have 2 joined orders");
        } else {
            panic!("orders field must be a PocketValue::Array");
        }
    }

    // ── Inner Join ───────────────────────────────────────────────────────────
    /// Only source documents that have at least one match in target are returned.
    #[test]
    fn test_inner_join_excludes_unmatched_source() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let orders = vec![order("o1", "u1", "book")]; // Bob has no orders
        let stage =
            LookupStage::new("orders", "_uid", "user_id", "orders").with_join_type(JoinType::Inner);
        let result = execute_inner_join(&users, &orders, &stage).unwrap();
        assert_eq!(
            result.len(),
            1,
            "inner join must exclude Bob who has no orders"
        );
        assert_eq!(
            result[0].get("name"),
            Some(&PocketValue::String("Alice".into()))
        );
    }

    #[test]
    fn test_inner_join_includes_multiple_matches() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let orders = vec![
            order("o1", "u1", "book"),
            order("o2", "u1", "pen"),
            order("o3", "u2", "lamp"),
        ];
        let stage =
            LookupStage::new("orders", "_uid", "user_id", "orders").with_join_type(JoinType::Inner);
        let result = execute_inner_join(&users, &orders, &stage).unwrap();
        assert_eq!(
            result.len(),
            2,
            "both users have orders — both should appear"
        );
    }

    #[test]
    fn test_inner_join_empty_target_returns_empty() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let stage =
            LookupStage::new("orders", "_uid", "user_id", "orders").with_join_type(JoinType::Inner);
        let result = execute_inner_join(&users, &[], &stage).unwrap();
        assert!(
            result.is_empty(),
            "inner join with empty target must return nothing"
        );
    }

    // ── Right Outer Join ─────────────────────────────────────────────────────
    /// All target documents are returned; unmatched target docs get an empty array in the join field.
    #[test]
    fn test_right_outer_join_all_targets_present() {
        let users = vec![user("u1", "Alice")];
        let orders = vec![
            order("o1", "u1", "book"),
            order("o2", "u99", "ghost"), // u99 doesn't exist in users
        ];
        let stage = LookupStage::new("users", "_uid", "user_id", "user_info");
        let result = execute_right_outer_join(&users, &orders, &stage).unwrap();
        assert_eq!(
            result.len(),
            2,
            "right outer join must include all target (orders) rows"
        );
    }

    #[test]
    fn test_right_outer_join_unmatched_target_gets_empty_array() {
        let users = vec![user("u1", "Alice")];
        let orders = vec![order("o1", "u99", "ghost")];
        let stage = LookupStage::new("users", "_uid", "user_id", "user_info");
        let result = execute_right_outer_join(&users, &orders, &stage).unwrap();
        let ghost_order = &result[0];
        assert_eq!(
            ghost_order.get("user_info"),
            Some(&PocketValue::Array(vec![])),
            "unmatched right document must get empty array in join field"
        );
    }

    // ── Full Outer Join ──────────────────────────────────────────────────────
    /// Every document from both sides appears at least once.
    #[test]
    fn test_full_outer_join_all_sides_present() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let orders = vec![
            order("o1", "u1", "book"),
            order("o2", "u99", "ghost"), // unmatched target
        ];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders")
            .with_join_type(JoinType::FullOuter);
        let result = execute_full_outer_join(&users, &orders, &stage).unwrap();
        // Left side: Alice (matched), Bob (unmatched left) = 2
        // Plus unmatched right: ghost order = 1
        // Total = 3
        assert_eq!(
            result.len(),
            3,
            "full outer join must include all rows from both sides"
        );
    }

    #[test]
    fn test_full_outer_join_unmatched_right_has_empty_join_field() {
        let users = vec![user("u1", "Alice")];
        let orders = vec![order("o1", "u99", "ghost")];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders")
            .with_join_type(JoinType::FullOuter);
        let result = execute_full_outer_join(&users, &orders, &stage).unwrap();
        // Alice (left, unmatched) + ghost order (right, unmatched) = 2
        assert_eq!(result.len(), 2);
        // Find the ghost order document — it must have an empty "orders" array
        let ghost = result
            .iter()
            .find(|d| d.get("item") == Some(&PocketValue::String("ghost".into())))
            .unwrap();
        assert_eq!(ghost.get("orders"), Some(&PocketValue::Array(vec![])));
    }

    // ── Self Join ────────────────────────────────────────────────────────────
    /// An employee joined to their own manager (same collection).
    #[test]
    fn test_self_join_employee_manager() {
        let mut ceo = Document::new();
        ceo.set("emp_id", PocketValue::String("e1".into()));
        ceo.set("name", PocketValue::String("CEO".into()));
        ceo.set("manager_id", PocketValue::Null);
        let mut mgr = Document::new();
        mgr.set("emp_id", PocketValue::String("e2".into()));
        mgr.set("name", PocketValue::String("Manager".into()));
        mgr.set("manager_id", PocketValue::String("e1".into()));
        let mut emp = Document::new();
        emp.set("emp_id", PocketValue::String("e3".into()));
        emp.set("name", PocketValue::String("Employee".into()));
        emp.set("manager_id", PocketValue::String("e2".into()));

        let employees = vec![ceo, mgr, emp];
        // Self join: match manager_id to emp_id
        let stage = LookupStage::new("employees", "manager_id", "emp_id", "manager");
        let result = execute_left_outer_join(&employees, &employees, &stage).unwrap();
        assert_eq!(result.len(), 3, "self join must return all employees");
    }

    // ── 1:1 Relationship ─────────────────────────────────────────────────────
    #[test]
    fn test_one_to_one_relationship() {
        // User with exactly one profile
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let mut p1 = Document::new();
        p1.set("user_id", PocketValue::String("u1".into()));
        p1.set("bio", PocketValue::String("Engineer".into()));
        let mut p2 = Document::new();
        p2.set("user_id", PocketValue::String("u2".into()));
        p2.set("bio", PocketValue::String("Designer".into()));
        let profiles = vec![p1, p2];
        let stage = LookupStage::new("profiles", "_uid", "user_id", "profile");
        let result = execute_left_outer_join(&users, &profiles, &stage).unwrap();
        assert_eq!(result.len(), 2);
        for doc in &result {
            if let Some(PocketValue::Array(arr)) = doc.get("profile") {
                assert_eq!(arr.len(), 1, "each user should have exactly one profile");
            } else {
                panic!("profile field missing");
            }
        }
    }

    // ── 1:N Relationship ─────────────────────────────────────────────────────
    #[test]
    fn test_one_to_many_relationship() {
        let users = vec![user("u1", "Alice")];
        let orders = vec![
            order("o1", "u1", "apple"),
            order("o2", "u1", "banana"),
            order("o3", "u1", "cherry"),
        ];
        let stage = LookupStage::new("orders", "_uid", "user_id", "orders");
        let result = execute_left_outer_join(&users, &orders, &stage).unwrap();
        assert_eq!(result.len(), 1);
        if let Some(PocketValue::Array(arr)) = result[0].get("orders") {
            assert_eq!(arr.len(), 3, "alice should have 3 orders");
        } else {
            panic!("orders field missing");
        }
    }

    // ── N:N Relationship (junction table pattern) ────────────────────────────
    #[test]
    fn test_many_to_many_via_junction() {
        // students enrolled in courses via enrollment junction
        let mut s1 = Document::new();
        s1.set("sid", PocketValue::String("s1".into()));
        s1.set("name", PocketValue::String("Alice".into()));
        let students = vec![s1];

        let mut e1 = Document::new();
        e1.set("student_id", PocketValue::String("s1".into()));
        e1.set("course_id", PocketValue::String("c1".into()));
        let mut e2 = Document::new();
        e2.set("student_id", PocketValue::String("s1".into()));
        e2.set("course_id", PocketValue::String("c2".into()));
        let enrollments = vec![e1, e2];

        // First lookup: students → enrollments
        let stage1 = LookupStage::new("enrollments", "sid", "student_id", "enrollments");
        let joined = execute_left_outer_join(&students, &enrollments, &stage1).unwrap();
        assert_eq!(joined.len(), 1);
        if let Some(PocketValue::Array(arr)) = joined[0].get("enrollments") {
            assert_eq!(arr.len(), 2, "alice should have 2 enrollment records");
        } else {
            panic!("enrollments field missing");
        }
    }

    // ── execute_lookup dispatch ──────────────────────────────────────────────
    #[test]
    fn test_execute_lookup_dispatches_correct_join_type() {
        let users = vec![user("u1", "Alice"), user("u2", "Bob")];
        let orders = vec![order("o1", "u1", "book")];

        // Left outer (default)
        let stage_left = LookupStage::new("orders", "_uid", "user_id", "orders");
        let left = execute_lookup(&users, &orders, &stage_left).unwrap();
        assert_eq!(left.len(), 2);

        // Inner
        let stage_inner =
            LookupStage::new("orders", "_uid", "user_id", "orders").with_join_type(JoinType::Inner);
        let inner = execute_lookup(&users, &orders, &stage_inner).unwrap();
        assert_eq!(inner.len(), 1);

        // Full outer
        let stage_full = LookupStage::new("orders", "_uid", "user_id", "orders")
            .with_join_type(JoinType::FullOuter);
        let full = execute_lookup(&users, &orders, &stage_full).unwrap();
        assert_eq!(full.len(), 2); // Alice matched + Bob unmatched = 2 (no unmatched right in this set)
    }
}
