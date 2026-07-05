//! Update operators — MongoDB-compatible document modification operators.
use crate::document::{Document, PocketValue};
use std::collections::HashMap;

/// A single update operation.
#[derive(Debug, Clone)]
pub struct UpdateOperation {
    /// The operator name (e.g. `$set`, `$inc`).
    pub operator: String,
    /// The fields and values this operator acts on.
    pub fields: HashMap<String, PocketValue>,
}

/// A complete update expression containing one or more operations.
#[derive(Debug, Clone, Default)]
pub struct UpdateExpression {
    /// The ordered list of update operations.
    pub operations: Vec<UpdateOperation>,
}

impl UpdateExpression {
    /// Creates a new empty update expression.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the value of a field (appends a `$set` operation).
    pub fn set(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$set");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$set".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Removes a field (appends an `$unset` operation).
    pub fn unset(mut self, field: &str) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$unset");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), PocketValue::Null);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), PocketValue::Null);
                self.operations.push(UpdateOperation {
                    operator: "$unset".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Increments a numeric field by the given amount (appends a `$inc` operation).
    pub fn inc(mut self, field: &str, amount: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$inc");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), amount);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), amount);
                self.operations.push(UpdateOperation {
                    operator: "$inc".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Appends a value to an array field (appends a `$push` operation).
    pub fn push(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$push");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$push".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $mul operation to multiply a field by a value.
    pub fn mul(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$mul");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$mul".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $rename operation to rename a field.
    pub fn rename(mut self, old_name: &str, new_name: &str) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$rename");
        match op {
            Some(op) => {
                op.fields.insert(
                    old_name.to_string(),
                    PocketValue::String(new_name.to_string()),
                );
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(
                    old_name.to_string(),
                    PocketValue::String(new_name.to_string()),
                );
                self.operations.push(UpdateOperation {
                    operator: "$rename".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $min operation — sets field to value if current value is greater.
    pub fn min(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$min");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$min".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $max operation — sets field to value if current value is lesser.
    pub fn max(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$max");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$max".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds an $addToSet operation to add a value to an array only if not present.
    pub fn add_to_set(mut self, field: &str, value: PocketValue) -> Self {
        let op = self
            .operations
            .iter_mut()
            .find(|o| o.operator == "$addToSet");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$addToSet".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $pop operation to remove the first or last element of an array.
    /// direction: 1 = last element, -1 = first element.
    pub fn pop(mut self, field: &str, direction: i32) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$pop");
        match op {
            Some(op) => {
                op.fields
                    .insert(field.to_string(), PocketValue::Int(direction as i64));
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), PocketValue::Int(direction as i64));
                self.operations.push(UpdateOperation {
                    operator: "$pop".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $pull operation to remove all array elements matching a value.
    pub fn pull(mut self, field: &str, value: PocketValue) -> Self {
        let op = self.operations.iter_mut().find(|o| o.operator == "$pull");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), value);
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), value);
                self.operations.push(UpdateOperation {
                    operator: "$pull".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Adds a $currentDate operation to set a field to the current timestamp.
    pub fn current_date(mut self, field: &str) -> Self {
        let op = self
            .operations
            .iter_mut()
            .find(|o| o.operator == "$currentDate");
        match op {
            Some(op) => {
                op.fields.insert(field.to_string(), PocketValue::Bool(true));
            }
            None => {
                let mut fields = HashMap::new();
                fields.insert(field.to_string(), PocketValue::Bool(true));
                self.operations.push(UpdateOperation {
                    operator: "$currentDate".to_string(),
                    fields,
                });
            }
        }
        self
    }

    /// Applies all update operations to the given document in place.
    pub fn apply(&self, doc: &mut Document) {
        for op in &self.operations {
            match op.operator.as_str() {
                "$set" => {
                    for (field, value) in &op.fields {
                        doc.set(field, value.clone());
                    }
                }
                "$unset" => {
                    for field in op.fields.keys() {
                        doc.remove(field);
                    }
                }
                "$inc" => {
                    for (field, amount) in &op.fields {
                        let current = doc.get(field).and_then(|v| v.as_i64()).unwrap_or(0);
                        let inc = amount.as_i64().unwrap_or(0);
                        doc.set(field, PocketValue::Int(current + inc));
                    }
                }
                "$mul" => {
                    for (field, factor) in &op.fields {
                        let current = doc.get(field).and_then(|v| v.as_f64()).unwrap_or(0.0);
                        let mul = factor.as_f64().unwrap_or(1.0);
                        doc.set(field, PocketValue::Float(current * mul));
                    }
                }
                "$rename" => {
                    for (old_name, new_name_val) in &op.fields {
                        if let Some(new_name) = new_name_val.as_str()
                            && let Some(value) = doc.remove(old_name)
                        {
                            doc.set(new_name, value);
                        }
                    }
                }
                "$min" => {
                    for (field, min_val) in &op.fields {
                        let should_update = match doc.get(field) {
                            None => true,
                            Some(v) => PocketValue::partial_cmp_values(v, min_val)
                                .is_none_or(|ord| ord == std::cmp::Ordering::Greater),
                        };
                        if should_update {
                            doc.set(field, min_val.clone());
                        }
                    }
                }
                "$max" => {
                    for (field, max_val) in &op.fields {
                        let should_update = match doc.get(field) {
                            None => true,
                            Some(v) => PocketValue::partial_cmp_values(v, max_val)
                                .is_none_or(|ord| ord == std::cmp::Ordering::Less),
                        };
                        if should_update {
                            doc.set(field, max_val.clone());
                        }
                    }
                }
                "$push" => {
                    for (field, value) in &op.fields {
                        let arr = doc
                            .get(field)
                            .and_then(|v| v.as_array())
                            .cloned()
                            .unwrap_or_default();
                        let mut new_arr = arr;
                        new_arr.push(value.clone());
                        doc.set(field, PocketValue::Array(new_arr));
                    }
                }
                "$pull" => {
                    for (field, value) in &op.fields {
                        if let Some(PocketValue::Array(a)) = doc.get_mut(field) {
                            a.retain(|v| v != value);
                        }
                    }
                }
                "$addToSet" => {
                    for (field, value) in &op.fields {
                        let arr = doc
                            .get(field)
                            .and_then(|v| v.as_array())
                            .cloned()
                            .unwrap_or_default();
                        if !arr.contains(value) {
                            let mut new_arr = arr;
                            new_arr.push(value.clone());
                            doc.set(field, PocketValue::Array(new_arr));
                        }
                    }
                }
                "$pop" => {
                    for (field, val) in &op.fields {
                        if let Some(PocketValue::Array(a)) = doc.get_mut(field) {
                            if val.as_i64() == Some(-1) {
                                if !a.is_empty() {
                                    a.remove(0);
                                }
                            } else {
                                a.pop();
                            }
                        }
                    }
                }
                "$currentDate" => {
                    let now = crate::shared::current_timestamp_millis() as i64;
                    for field in op.fields.keys() {
                        doc.set(field, PocketValue::DateTime(now));
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_doc() -> Document {
        let mut doc = Document::new();
        doc.set("name", PocketValue::String("Alice".to_string()));
        doc.set("age", PocketValue::Int(30));
        doc.set("score", PocketValue::Float(95.0));
        doc
    }

    #[test]
    fn test_set() {
        let mut doc = make_doc();
        let update = UpdateExpression::new().set("name", PocketValue::String("Bob".to_string()));
        update.apply(&mut doc);
        assert_eq!(
            doc.get("name"),
            Some(&PocketValue::String("Bob".to_string()))
        );
    }

    #[test]
    fn test_unset() {
        let mut doc = make_doc();
        let update = UpdateExpression::new().unset("age");
        update.apply(&mut doc);
        assert!(!doc.contains("age"));
    }

    #[test]
    fn test_inc() {
        let mut doc = make_doc();
        let update = UpdateExpression::new().inc("age", PocketValue::Int(5));
        update.apply(&mut doc);
        assert_eq!(doc.get("age"), Some(&PocketValue::Int(35)));
    }

    #[test]
    fn test_push() {
        let mut doc = Document::new();
        doc.set(
            "tags",
            PocketValue::Array(vec![PocketValue::String("a".to_string())]),
        );
        let update = UpdateExpression::new().push("tags", PocketValue::String("b".to_string()));
        update.apply(&mut doc);
        let arr = doc.get("tags").unwrap().as_array().unwrap();
        assert_eq!(arr.len(), 2);
    }

    #[test]
    fn test_min() {
        let mut doc = make_doc();
        doc.set("score", PocketValue::Int(80));
        let mut fields = std::collections::HashMap::new();
        fields.insert("score".to_string(), PocketValue::Int(90));
        let update = UpdateExpression {
            operations: vec![UpdateOperation {
                operator: "$min".to_string(),
                fields,
            }],
        };
        update.apply(&mut doc);
        assert_eq!(doc.get("score"), Some(&PocketValue::Int(80)));
    }

    #[test]
    fn test_max() {
        let mut doc = make_doc();
        doc.set("score", PocketValue::Int(80));
        let mut fields = std::collections::HashMap::new();
        fields.insert("score".to_string(), PocketValue::Int(90));
        let update = UpdateExpression {
            operations: vec![UpdateOperation {
                operator: "$max".to_string(),
                fields,
            }],
        };
        update.apply(&mut doc);
        assert_eq!(doc.get("score"), Some(&PocketValue::Int(90)));
    }
}
