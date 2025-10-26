use std::{io, path::PathBuf};

use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum SaveSyncError {
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("gRPC error: {0}")]
    GrpcError(#[from] tonic::Status),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Profile not found: {0}")]
    ProfileNotFound(Uuid),

    #[error("Version not found: {0}")]
    VersionNotFound(String),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Conflict detected in {0} file(s)")]
    ConflictDetected(usize),

    #[error("Invalid checksum for {path}: expected {expected}, got {actual}")]
    InvalidChecksum {
        path: PathBuf,
        expected: String,
        actual: String,
    },

    #[error("Storage full: requested {requested} bytes, available {available} bytes")]
    StorageFull { requested: u64, available: u64 },

    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    #[error("Path error: {0}")]
    PathError(String),
}
