use thiserror::Error;

/// Error type for kvs.
#[derive(Debug, Error)]
pub enum KvError {
    /// IO error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization or deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Key not found error (removing).
    #[error("Key not found")]
    KeyNotFound,

    /// Unexpected type error.
    #[error("Unexpected error: {0}")]
    Unexpected(String),
}

/// Result type for kvs.
pub type Result<T> = std::result::Result<T, KvError>;
