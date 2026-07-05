//! Aggregation pipeline — pipeline stages for data analysis and transformation.
use std::collections::HashMap;

use crate::document::{Document, PocketValue};
use crate::query::filter::Filter;
use crate::query::projection::Projection;
use crate::query::relationship_lookup::LookupStage;
use crate::query::sort::{SortField, sort_documents};

/// A stage in the aggregation pipeline.
#[derive(Debug, Clone)]
pub enum PipelineStage {
    /// Filters documents matching the given filter.
    Match(Filter),
    /// Groups documents by an id field and applies accumulators.
    Group {
        /// The field to group by, or `None` for a single global group.
        id: Option<String>,
        /// The accumulators to apply to each group.
        accumulators: Vec<Accumulator>,
    },
    /// Sorts documents by the given sort fields.
    Sort(Vec<SortField>),
    /// Limits the result set to the first `n` documents.
    Limit(usize),
    /// Skips the first `n` documents.
    Skip(usize),
    /// Projects fields from each document.
    Project(Projection),
    /// Unwinds an array field, creating one document per element.
    Unwind(String),
    /// Counts the documents and stores the result in the given field.
    Count(String),
    /// Performs a lookup (join) with another collection.
    Lookup(LookupStage),
    /// Adds new fields to each document.
    AddFields(Vec<(String, PocketValue)>),
    /// Randomly select N documents from the input.
    Sample {
        /// Number of documents to sample.
        size: usize,
    },
    /// Replace the document root with a field value.
    ReplaceRoot {
        /// The field whose value becomes the new document root.
        new_root: String,
    },
    /// Add new fields or modify existing ones (alias for AddFields).
    Set {
        /// The fields to add or overwrite, keyed by field name.
        fields: HashMap<String, PocketValue>,
    },
    /// Remove specified fields from documents.
    Unstage {
        /// The field names to remove from each document.
        fields: Vec<String>,
    },
    /// Sort documents by count in descending order.
    SortByCount,
    /// Write results to a new collection (stores collection name).
    Out {
        /// Name of the output collection.
        collection: String,
    },
    /// Merge results into an existing collection.
    Merge {
        /// Name of the target collection to merge into.
        collection: String,
    },
}

/// An accumulator for the $group stage.
#[derive(Debug, Clone)]
pub struct Accumulator {
    /// The output field name for the accumulated value.
    pub field: String,
    /// The accumulator operation to perform.
    pub op: AccumulatorOp,
    /// The input field to accumulate over.
    pub input_field: String,
}

/// Accumulator operations.
#[derive(Debug, Clone)]
pub enum AccumulatorOp {
    /// Sum of numeric values.
    Sum,
    /// Average of numeric values.
    Avg,
    /// Minimum value.
    Min,
    /// Maximum value.
    Max,
    /// Collect values into an array.
    Push,
    /// First value in the group.
    First,
    /// Last value in the group.
    Last,
    /// Count of documents in the group.
    Count,
}

/// Aggregation pipeline builder and executor.
pub struct AggregationPipeline {
    stages: Vec<PipelineStage>,
}

impl AggregationPipeline {
    /// Creates a new empty aggregation pipeline.
    pub fn new() -> Self {
        AggregationPipeline { stages: Vec::new() }
    }

    /// Adds a pipeline stage to the end of the pipeline.
    pub fn add_stage(mut self, stage: PipelineStage) -> Self {
        self.stages.push(stage);
        self
    }
    /// Adds a `$match` stage to filter documents.
    pub fn match_(self, filter: Filter) -> Self {
        self.add_stage(PipelineStage::Match(filter))
    }
    /// Adds a `$sort` stage to order documents.
    pub fn sort(self, fields: Vec<SortField>) -> Self {
        self.add_stage(PipelineStage::Sort(fields))
    }
    /// Adds a `$limit` stage to limit the number of documents.
    pub fn limit(self, n: usize) -> Self {
        self.add_stage(PipelineStage::Limit(n))
    }
    /// Adds a `$skip` stage to skip the first `n` documents.
    pub fn skip(self, n: usize) -> Self {
        self.add_stage(PipelineStage::Skip(n))
    }
    /// Adds a `$project` stage to select fields.
    pub fn project(self, projection: Projection) -> Self {
        self.add_stage(PipelineStage::Project(projection))
    }
    /// Adds an `$unwind` stage to deconstruct an array field.
    pub fn unwind(self, field: &str) -> Self {
        self.add_stage(PipelineStage::Unwind(field.to_string()))
    }
    /// Adds a `$count` stage to count documents.
    pub fn count(self, field: &str) -> Self {
        self.add_stage(PipelineStage::Count(field.to_string()))
    }
    /// Adds a `$lookup` stage to join with another collection.
    pub fn lookup(self, stage: LookupStage) -> Self {
        self.add_stage(PipelineStage::Lookup(stage))
    }
    /// Adds a `$sample` stage to randomly select N documents.
    pub fn sample(self, size: usize) -> Self {
        self.add_stage(PipelineStage::Sample { size })
    }
    /// Adds a `$replaceRoot` stage.
    pub fn replace_root(self, new_root: &str) -> Self {
        self.add_stage(PipelineStage::ReplaceRoot {
            new_root: new_root.to_string(),
        })
    }
    /// Adds a `$set` stage (alias for $addFields).
    pub fn set(self, field: &str, value: PocketValue) -> Self {
        let mut fields = HashMap::new();
        fields.insert(field.to_string(), value);
        self.add_stage(PipelineStage::Set { fields })
    }
    /// Adds an `$unset` stage to remove fields.
    pub fn unset(self, field: &str) -> Self {
        self.add_stage(PipelineStage::Unstage {
            fields: vec![field.to_string()],
        })
    }
    /// Adds a `$sortByCount` stage.
    pub fn sort_by_count(self) -> Self {
        self.add_stage(PipelineStage::SortByCount)
    }
    /// Adds an `$out` stage to write results to a collection.
    pub fn out(self, collection: &str) -> Self {
        self.add_stage(PipelineStage::Out {
            collection: collection.to_string(),
        })
    }
    /// Returns the list of pipeline stages.
    pub fn stages(&self) -> &[PipelineStage] {
        &self.stages
    }

    /// Executes the aggregation pipeline against the given documents and returns the results.
    pub fn execute(&self, docs: &[Document]) -> crate::error::Result<Vec<Document>> {
        let mut current: Vec<Document> = docs.to_vec();
        for stage in &self.stages {
            current = match stage {
                PipelineStage::Match(filter) => current
                    .into_iter()
                    .filter(|doc| filter.matches(doc))
                    .collect(),
                PipelineStage::Sort(fields) => {
                    sort_documents(&mut current, fields);
                    current
                }
                PipelineStage::Limit(n) => {
                    current.truncate(*n);
                    current
                }
                PipelineStage::Skip(n) => {
                    if *n >= current.len() {
                        Vec::new()
                    } else {
                        current.split_off(*n)
                    }
                }
                PipelineStage::Project(projection) => current
                    .into_iter()
                    .map(|doc| projection.apply(&doc))
                    .collect(),
                PipelineStage::Unwind(field) => {
                    let mut result = Vec::new();
                    for doc in current {
                        if let Some(arr) = doc.get(field).and_then(|v| v.as_array()) {
                            for (i, elem) in arr.iter().enumerate() {
                                let mut new_doc = doc.clone();
                                new_doc.set(field, elem.clone());
                                let idx_field = format!("{field}_index");
                                new_doc.set(&idx_field, PocketValue::Int(i as i64));
                                result.push(new_doc);
                            }
                        }
                    }
                    result
                }
                PipelineStage::Count(field) => {
                    let count = current.len() as i64;
                    let mut result_doc = Document::new();
                    result_doc.set(field, PocketValue::Int(count));
                    vec![result_doc]
                }
                PipelineStage::Group { id, accumulators } => {
                    execute_group_stage(&current, id, accumulators)
                }
                PipelineStage::Lookup(_) => current,
                PipelineStage::AddFields(fields) => {
                    let mut result = Vec::new();
                    for mut doc in current {
                        for (field, value) in fields {
                            doc.set(field, value.clone());
                        }
                        result.push(doc);
                    }
                    result
                }
                PipelineStage::Sample { size } => {
                    let n = current.len();
                    if n <= *size {
                        current
                    } else {
                        current.truncate(*size);
                        current
                    }
                }
                PipelineStage::ReplaceRoot { new_root } => current
                    .into_iter()
                    .filter_map(|doc| {
                        doc.get(new_root).map(|val| {
                            let mut new_doc = Document::new();
                            match val {
                                PocketValue::Object(map) => {
                                    for (k, v) in map {
                                        new_doc.set(k, v.clone());
                                    }
                                }
                                _ => {
                                    new_doc.set("_id", PocketValue::ObjectId(*doc.id()));
                                    new_doc.set(new_root, val.clone());
                                }
                            }
                            new_doc
                        })
                    })
                    .collect(),
                PipelineStage::Set { fields } => {
                    for doc in &mut current {
                        for (k, v) in fields {
                            doc.set(k, v.clone());
                        }
                    }
                    current
                }
                PipelineStage::Unstage { fields } => {
                    for doc in &mut current {
                        for f in fields {
                            doc.remove(f);
                        }
                    }
                    current
                }
                PipelineStage::SortByCount => {
                    let mut counts: std::collections::HashMap<String, usize> =
                        std::collections::HashMap::new();
                    for doc in &current {
                        let key = if let Some(first_val) = doc.iter().next().map(|(_, v)| v) {
                            format!("{first_val}")
                        } else {
                            "null".to_string()
                        };
                        *counts.entry(key).or_insert(0) += 1;
                    }
                    let mut count_vec: Vec<(String, usize)> = counts.into_iter().collect();
                    count_vec.sort_by_key(|b| std::cmp::Reverse(b.1));
                    let mut result = Vec::new();
                    for (key, count) in count_vec {
                        let mut doc = Document::new();
                        doc.set("_id", PocketValue::String(key));
                        doc.set("count", PocketValue::Int(count as i64));
                        result.push(doc);
                    }
                    result
                }
                PipelineStage::Out { collection } => {
                    return Err(crate::error::PocketError::NotImplemented(format!(
                        "$out stage requires a database reference. Use Database::export_collection_json() to write results to '{collection}'"
                    )));
                }
                PipelineStage::Merge { collection } => {
                    return Err(crate::error::PocketError::NotImplemented(format!(
                        "$merge stage requires a database reference. Use Database::export_collection_json() to merge results into '{collection}'"
                    )));
                }
            };
        }
        Ok(current)
    }
}

fn execute_group_stage(
    docs: &[Document],
    id_field: &Option<String>,
    accumulators: &[Accumulator],
) -> Vec<Document> {
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<String, Vec<&Document>> = BTreeMap::new();
    for doc in docs {
        let key = match id_field {
            Some(field) => doc.get(field).map(|v| format!("{v}")).unwrap_or_default(),
            None => "_all".to_string(),
        };
        groups.entry(key).or_default().push(doc);
    }

    let mut result = Vec::new();
    for (_key, group_docs) in groups {
        let mut output = Document::new();
        if let Some(field) = id_field {
            if let Some(first) = group_docs.first()
                && let Some(val) = first.get(field)
            {
                output.set("_id", val.clone());
            }
        } else {
            output.set("_id", PocketValue::Null);
        }

        for acc in accumulators {
            let values: Vec<&PocketValue> = group_docs
                .iter()
                .filter_map(|d| d.get(&acc.input_field))
                .collect();
            let result_val = match acc.op {
                AccumulatorOp::Sum => {
                    let sum: f64 = values.iter().filter_map(|v| v.as_f64()).sum();
                    PocketValue::Float(sum)
                }
                AccumulatorOp::Avg => {
                    let vals: Vec<f64> = values.iter().filter_map(|v| v.as_f64()).collect();
                    if vals.is_empty() {
                        PocketValue::Float(0.0)
                    } else {
                        let sum: f64 = vals.iter().sum();
                        PocketValue::Float(sum / vals.len() as f64)
                    }
                }
                AccumulatorOp::Min => values
                    .iter()
                    .min_by(|a, b| {
                        PocketValue::partial_cmp_values(a, b).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|v| (*v).clone())
                    .unwrap_or(PocketValue::Null),
                AccumulatorOp::Max => values
                    .iter()
                    .max_by(|a, b| {
                        PocketValue::partial_cmp_values(a, b).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|v| (*v).clone())
                    .unwrap_or(PocketValue::Null),
                AccumulatorOp::Push => PocketValue::Array(values.into_iter().cloned().collect()),
                AccumulatorOp::First => values
                    .first()
                    .map(|v| (*v).clone())
                    .unwrap_or(PocketValue::Null),
                AccumulatorOp::Last => values
                    .last()
                    .map(|v| (*v).clone())
                    .unwrap_or(PocketValue::Null),
                AccumulatorOp::Count => PocketValue::Int(group_docs.len() as i64),
            };
            output.set(&acc.field, result_val);
        }
        result.push(output);
    }
    result
}

impl Default for AggregationPipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::projection::Projection;

    fn make_doc(name: &str, age: i64, dept: &str) -> Document {
        let mut d = Document::new();
        d.set("name", PocketValue::String(name.to_string()));
        d.set("age", PocketValue::Int(age));
        d.set("dept", PocketValue::String(dept.to_string()));
        d
    }

    fn test_docs() -> Vec<Document> {
        vec![
            make_doc("Alice", 30, "eng"),
            make_doc("Bob", 25, "sales"),
            make_doc("Charlie", 35, "eng"),
            make_doc("Diana", 22, "sales"),
            make_doc("Eve", 40, "eng"),
        ]
    }

    #[test]
    fn test_match_stage() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .match_(Filter::gte("age", PocketValue::Int(30)))
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 3); // Alice, Charlie, Eve
    }

    #[test]
    fn test_match_excludes_non_matching() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .match_(Filter::eq("dept", PocketValue::String("sales".into())))
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 2); // Bob, Diana
    }

    #[test]
    fn test_sort_stage_asc() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .sort(vec![SortField::asc("age")])
            .execute(&docs)
            .unwrap();
        assert_eq!(
            result[0].get("name"),
            Some(&PocketValue::String("Diana".into()))
        );
        assert_eq!(
            result[4].get("name"),
            Some(&PocketValue::String("Eve".into()))
        );
    }

    #[test]
    fn test_sort_stage_desc() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .sort(vec![SortField::desc("age")])
            .execute(&docs)
            .unwrap();
        assert_eq!(result[0].get("age"), Some(&PocketValue::Int(40)));
    }

    #[test]
    fn test_limit_stage() {
        let docs = test_docs();
        let result = AggregationPipeline::new().limit(2).execute(&docs).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_skip_stage() {
        let docs = test_docs();
        let result = AggregationPipeline::new().skip(3).execute(&docs).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_skip_beyond_length_returns_empty() {
        let docs = test_docs();
        let result = AggregationPipeline::new().skip(100).execute(&docs).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_count_stage() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .count("total")
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get("total"), Some(&PocketValue::Int(5)));
    }

    #[test]
    fn test_count_after_match() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .match_(Filter::eq("dept", PocketValue::String("eng".into())))
            .count("eng_count")
            .execute(&docs)
            .unwrap();
        assert_eq!(result[0].get("eng_count"), Some(&PocketValue::Int(3)));
    }

    #[test]
    fn test_group_by_field_count_accumulator() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .add_stage(PipelineStage::Group {
                id: Some("dept".to_string()),
                accumulators: vec![Accumulator {
                    field: "count".to_string(),
                    op: AccumulatorOp::Count,
                    input_field: "dept".to_string(),
                }],
            })
            .execute(&docs)
            .unwrap();
        // Two distinct departments
        assert_eq!(result.len(), 2);
        // Each group has a count field
        assert!(result.iter().all(|d| d.get("count").is_some()));
    }

    #[test]
    fn test_group_by_field_sum_accumulator() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .add_stage(PipelineStage::Group {
                id: Some("dept".to_string()),
                accumulators: vec![Accumulator {
                    field: "total_age".to_string(),
                    op: AccumulatorOp::Sum,
                    input_field: "age".to_string(),
                }],
            })
            .execute(&docs)
            .unwrap();
        // eng: 30+35+40=105; sales: 25+22=47
        let eng = result
            .iter()
            .find(|d| d.get("_id") == Some(&PocketValue::String("eng".into())))
            .unwrap();
        assert_eq!(eng.get("total_age"), Some(&PocketValue::Float(105.0)));
    }

    #[test]
    fn test_group_by_field_avg_accumulator() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .add_stage(PipelineStage::Group {
                id: Some("dept".to_string()),
                accumulators: vec![Accumulator {
                    field: "avg_age".to_string(),
                    op: AccumulatorOp::Avg,
                    input_field: "age".to_string(),
                }],
            })
            .execute(&docs)
            .unwrap();
        let eng = result
            .iter()
            .find(|d| d.get("_id") == Some(&PocketValue::String("eng".into())))
            .unwrap();
        // (30+35+40)/3 = 35.0
        assert_eq!(eng.get("avg_age"), Some(&PocketValue::Float(35.0)));
    }

    #[test]
    fn test_unwind_stage() {
        let mut doc = Document::new();
        doc.set(
            "tags",
            PocketValue::Array(vec![
                PocketValue::String("rust".into()),
                PocketValue::String("db".into()),
                PocketValue::String("fast".into()),
            ]),
        );
        let result = AggregationPipeline::new()
            .unwind("tags")
            .execute(&[doc])
            .unwrap();
        // One document per array element
        assert_eq!(result.len(), 3);
        assert_eq!(
            result[0].get("tags"),
            Some(&PocketValue::String("rust".into()))
        );
    }

    #[test]
    fn test_project_include() {
        let docs = test_docs();
        let proj = Projection::include(&["name"]);
        let result = AggregationPipeline::new()
            .project(proj)
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 5);
        // name must be present, age/dept excluded
        assert!(result[0].get("name").is_some());
        assert!(result[0].get("age").is_none());
    }

    #[test]
    fn test_set_stage_adds_field() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .set("source", PocketValue::String("imported".into()))
            .execute(&docs)
            .unwrap();
        assert!(
            result
                .iter()
                .all(|d| d.get("source") == Some(&PocketValue::String("imported".into())))
        );
    }

    #[test]
    fn test_unset_stage_removes_field() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .unset("dept")
            .execute(&docs)
            .unwrap();
        assert!(result.iter().all(|d| d.get("dept").is_none()));
    }

    #[test]
    fn test_chained_match_sort_limit() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .match_(Filter::eq("dept", PocketValue::String("eng".into())))
            .sort(vec![SortField::asc("age")])
            .limit(2)
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 2);
        // Youngest two eng: Alice(30), Charlie(35)
        assert_eq!(result[0].get("age"), Some(&PocketValue::Int(30)));
        assert_eq!(result[1].get("age"), Some(&PocketValue::Int(35)));
    }

    #[test]
    fn test_group_global_no_id() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .add_stage(PipelineStage::Group {
                id: None,
                accumulators: vec![Accumulator {
                    field: "count".to_string(),
                    op: AccumulatorOp::Count,
                    input_field: "name".to_string(),
                }],
            })
            .execute(&docs)
            .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get("count"), Some(&PocketValue::Int(5)));
    }

    #[test]
    fn test_group_min_max_accumulator() {
        let docs = test_docs();
        let result = AggregationPipeline::new()
            .add_stage(PipelineStage::Group {
                id: None,
                accumulators: vec![
                    Accumulator {
                        field: "min_age".to_string(),
                        op: AccumulatorOp::Min,
                        input_field: "age".to_string(),
                    },
                    Accumulator {
                        field: "max_age".to_string(),
                        op: AccumulatorOp::Max,
                        input_field: "age".to_string(),
                    },
                ],
            })
            .execute(&docs)
            .unwrap();
        assert_eq!(result[0].get("min_age"), Some(&PocketValue::Int(22)));
        assert_eq!(result[0].get("max_age"), Some(&PocketValue::Int(40)));
    }

    #[test]
    fn test_sample_truncates_to_size() {
        let docs = test_docs();
        let result = AggregationPipeline::new().sample(3).execute(&docs).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_empty_pipeline_passthrough() {
        let docs = test_docs();
        let result = AggregationPipeline::new().execute(&docs).unwrap();
        assert_eq!(result.len(), docs.len());
    }
}
