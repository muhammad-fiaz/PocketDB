//! Query engine — filters, update operators, sorting, projections, aggregation, and joins.
/// Aggregation pipeline stages and executor.
pub mod aggregation_pipeline;
/// Query plan explanation and scan types.
pub mod explain_plan;
/// Filter expressions for querying documents.
pub mod filter;
/// Projection specification for field selection.
pub mod projection;
/// Fluent query builder API.
pub mod query_builder;
/// Relationship lookup (join) operations between collections.
pub mod relationship_lookup;
/// Sort specification for ordering query results.
pub mod sort;
/// Update operators for document modification.
pub mod update_operators;
/// An accumulator for the $group stage.
pub use aggregation_pipeline::Accumulator;
/// Accumulator operations for $group stage.
pub use aggregation_pipeline::AccumulatorOp;
/// Aggregation pipeline builder and executor.
pub use aggregation_pipeline::AggregationPipeline;
/// A pipeline stage in an aggregation pipeline.
pub use aggregation_pipeline::PipelineStage;
/// Query plan explanation showing the chosen execution strategy.
pub use explain_plan::ExplainPlan;
/// The type of scan used by the query planner.
pub use explain_plan::ScanType;
/// A composable filter expression for querying documents.
pub use filter::Filter;
/// Projection specification for controlling which fields appear in results.
pub use projection::Projection;
/// Fluent query builder for constructing find operations.
pub use query_builder::QueryBuilder;
/// Join type for lookup operations.
pub use relationship_lookup::JoinType;
/// A lookup stage specification.
pub use relationship_lookup::LookupStage;
/// Convenience alias for sort direction.
pub use sort::Order;
/// Sort direction.
pub use sort::SortDirection;
/// A single sort field specification.
pub use sort::SortField;
/// A complete update expression containing one or more operations.
pub use update_operators::UpdateExpression;
/// A single update operation.
pub use update_operators::UpdateOperation;
