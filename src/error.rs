use thiserror::Error;

/// The central error type for all PocketDB operations.
///
/// Every fallible operation in PocketDB returns `Result<T, PocketError>`.
/// This enum covers all failure modes across storage, indexing, querying,
/// transactions, and serialization.
#[derive(Error, Debug)]
pub enum PocketError {
    /// An I/O error occurred (e.g. file read/write failure).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// A serialization error occurred while encoding data.
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// A deserialization error occurred while decoding data.
    #[error("Deserialization error: {0}")]
    Deserialization(String),

    /// The requested page number is out of range.
    #[error("Invalid page number {page_number} (total pages: {total_pages})")]
    InvalidPage {
        /// The page number that was requested.
        page_number: u64,
        /// The total number of pages in the file.
        total_pages: u64,
    },

    /// A page's stored checksum does not match the computed checksum.
    #[error(
        "Page checksum mismatch at page {page_number}: expected {expected:#010x}, got {actual:#010x}"
    )]
    PageChecksumMismatch {
        /// The page number with the mismatch.
        page_number: u64,
        /// The expected checksum value.
        expected: u32,
        /// The actual checksum value found.
        actual: u32,
    },

    /// No document was found with the given identifier.
    #[error("Document not found with id: {0}")]
    DocumentNotFound(String),

    /// The named collection does not exist.
    #[error("Collection '{0}' not found")]
    CollectionNotFound(String),

    /// A collection with the given name already exists.
    #[error("Collection '{0}' already exists")]
    CollectionAlreadyExists(String),

    /// The named index does not exist on the specified collection.
    #[error("Index '{name}' not found on collection '{collection}'")]
    IndexNotFound {
        /// The collection name.
        collection: String,
        /// The index name.
        name: String,
    },

    /// An index with the given name already exists.
    #[error("Index '{0}' already exists")]
    IndexAlreadyExists(String),

    /// A duplicate key violation occurred for a unique index.
    #[error("Duplicate key violation on index '{index}' for document '{document}'")]
    DuplicateKey {
        /// The index on which the violation occurred.
        index: String,
        /// The document that caused the violation.
        document: String,
    },

    /// A transaction-related error occurred.
    #[error("Transaction error: {0}")]
    TransactionError(String),

    /// An operation was attempted outside an active transaction.
    #[error("Transaction not active: cannot perform operation outside a transaction")]
    TransactionNotActive,

    /// An error occurred in the write-ahead log.
    #[error("WAL error: {0}")]
    WalError(String),

    /// The provided filter expression is invalid.
    #[error("Invalid filter: {0}")]
    InvalidFilter(String),

    /// The provided update operator is invalid.
    #[error("Invalid update operator: {0}")]
    InvalidUpdateOperator(String),

    /// Document failed schema validation.
    #[error("Schema validation failed: {0}")]
    SchemaValidation(String),

    /// The database configuration is invalid.
    #[error("Invalid database configuration: {0}")]
    InvalidConfig(String),

    /// The file does not match the expected PocketDB format.
    #[error("Invalid file format: {0}")]
    InvalidFileFormat(String),

    /// The file's magic bytes do not match the expected signature.
    #[error("Invalid magic bytes: expected 'PKDB', got {0:?}")]
    InvalidMagic([u8; 4]),

    /// The file uses an unsupported format version.
    #[error("Unsupported format version: {0}")]
    UnsupportedVersion(u32),

    /// The file header checksum does not match.
    #[error("File header checksum mismatch")]
    HeaderChecksumMismatch,

    /// An error occurred in the document cache.
    #[error("Cache error: {0}")]
    CacheError(String),

    /// An error occurred during aggregation pipeline execution.
    #[error("Aggregation pipeline error: {0}")]
    AggregationError(String),

    /// An error occurred during a lookup or join operation.
    #[error("Lookup/join error: {0}")]
    LookupError(String),

    /// The database has been closed and cannot accept operations.
    #[error("Database is closed")]
    DatabaseClosed,

    /// A concurrency-related error occurred.
    #[error("Concurrency error: {0}")]
    ConcurrencyError(String),

    /// A type mismatch occurred during an operation.
    #[error("Type error: {0}")]
    TypeError(String),

    /// Schema validation failed for a document.
    #[error("Schema violation on collection '{collection}': field '{field}' — {reason}")]
    SchemaViolation {
        /// The collection name.
        collection: String,
        /// The field that failed validation.
        field: String,
        /// The reason for the failure.
        reason: String,
    },

    /// A lock acquisition timed out.
    #[error("Lock timeout: {0}")]
    LockTimeout(String),

    /// The operation is not supported.
    #[error("Not implemented: {0}")]
    NotImplemented(String),

    /// An uncategorized error occurred.
    #[error("{0}")]
    Other(String),
}

/// Convenience constructors for common error variants.
impl PocketError {
    /// Creates a type error.
    pub fn type_error(msg: impl Into<String>) -> Self {
        PocketError::TypeError(msg.into())
    }

    /// Creates a schema violation error.
    pub fn schema_violation(collection: &str, field: &str, reason: &str) -> Self {
        PocketError::SchemaViolation {
            collection: collection.to_string(),
            field: field.to_string(),
            reason: reason.to_string(),
        }
    }
}

/// A convenience type alias for `Result<T, PocketError>`.
pub type Result<T> = std::result::Result<T, PocketError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pocket_error_display() {
        let err = PocketError::DocumentNotFound("abc123".to_string());
        assert!(err.to_string().contains("abc123"));
    }

    #[test]
    fn test_pocket_error_io_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file missing");
        let pocket_err: PocketError = io_err.into();
        assert!(matches!(pocket_err, PocketError::Io(_)));
    }

    #[test]
    fn test_page_checksum_mismatch_display() {
        let err = PocketError::PageChecksumMismatch {
            page_number: 5,
            expected: 0xDEADBEEF,
            actual: 0xCAFEBABE,
        };
        let msg = err.to_string();
        assert!(msg.contains("5"));
        assert!(msg.contains("deadbeef"));
        assert!(msg.contains("cafebabe"));
    }

    #[test]
    fn test_duplicate_key_display() {
        let err = PocketError::DuplicateKey {
            index: "email_idx".to_string(),
            document: "doc123".to_string(),
        };
        let msg = err.to_string();
        assert!(msg.contains("email_idx"));
        assert!(msg.contains("doc123"));
    }
}
