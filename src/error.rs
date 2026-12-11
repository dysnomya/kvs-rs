use std::str;
use thiserror::Error;

/// Error type for kvs.
#[derive(Debug, Error)]
pub enum KvsError {
    /// IO error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization or deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// UTF8 error.
    #[error("UTF8 error: {0}")]
    Utf8(#[from] str::Utf8Error),

    /// Key not found error (removing).
    #[error("Key not found")]
    KeyNotFound,

    /// CBOR deserialization error.
    #[error("CBOR decode error: {0}")]
    CborDe(#[from] ciborium::de::Error<std::io::Error>),

    /// Unexpected type error.
    #[error("Unexpected error: {0}")]
    Unexpected(String),
}

/// Result type for kvs.
pub type Result<T> = std::result::Result<T, KvsError>;
