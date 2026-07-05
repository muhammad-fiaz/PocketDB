//! Query plan explanation — shows which index or scan strategy is used.

/// The type of scan used by the query planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanType {
    /// A full collection scan.
    FullScan,
    /// An index range scan with the index name.
    IndexRangeScan(String),
    /// An index lookup with the index name.
    IndexLookup(String),
    /// A TTL index scan with the index name.
    TtlScan(String),
}

/// An explained query plan showing the chosen execution strategy.
#[derive(Debug, Clone)]
pub struct ExplainPlan {
    /// The collection being queried.
    pub collection: String,
    /// The scan strategy chosen by the query planner.
    pub scan_type: ScanType,
    /// Number of documents examined.
    pub examined: u64,
    /// Number of documents returned.
    pub returned: u64,
    /// The index used, if any.
    pub used_index: Option<String>,
}

impl ExplainPlan {
    /// Creates a new explain plan for the given collection and scan type.
    pub fn new(collection: &str, scan_type: ScanType) -> Self {
        ExplainPlan {
            collection: collection.to_string(),
            scan_type,
            examined: 0,
            returned: 0,
            used_index: None,
        }
    }

    /// Sets the index used for this query plan.
    pub fn with_index(mut self, index_name: &str) -> Self {
        self.used_index = Some(index_name.to_string());
        self
    }
    /// Sets the examined and returned document counts for this plan.
    pub fn with_estimates(mut self, examined: u64, returned: u64) -> Self {
        self.examined = examined;
        self.returned = returned;
        self
    }
}

impl std::fmt::Display for ExplainPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ExplainPlan {{ collection: {}, scan: {:?}, examined: {}, returned: {}, index: {} }}",
            self.collection,
            self.scan_type,
            self.examined,
            self.returned,
            self.used_index.as_deref().unwrap_or("none")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_explain_plan_display() {
        let plan = ExplainPlan::new("users", ScanType::IndexLookup("email_idx".to_string()))
            .with_index("email_idx")
            .with_estimates(1, 1);
        let s = plan.to_string();
        assert!(s.contains("users"));
        assert!(s.contains("email_idx"));
    }
}
