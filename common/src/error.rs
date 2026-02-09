//! Error types for EVA-Swarm

use thiserror::Error;

/// Result type alias for EVA-Swarm operations
pub type Result<T> = std::result::Result<T, SwarmError>;

/// Errors that can occur in EVA-Swarm operations
#[derive(Error, Debug)]
pub enum SwarmError {
    #[error("Network error: {0}")]
    Network(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] bincode::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Inference error: {0}")]
    Inference(String),

    #[error("Worker not found: {0}")]
    WorkerNotFound(String),

    #[error("Task timeout: {0}")]
    TaskTimeout(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Unknown error: {0}")]
    Unknown(String),
}
