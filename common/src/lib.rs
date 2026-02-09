//! # EVA-Swarm Common
//!
//! Shared types, protocols, and message definitions for the EVA-Swarm distributed AI system.

pub mod types;
pub mod messages;
pub mod error;

// Re-export commonly used types
pub use types::{Location, ElderlyPerson, RiskLevel, WorkerStatus, WorkerCapabilities};
pub use messages::{TaskRequest, TaskResult, WorkerRegistration, CoordinatorMessage, AgentMessage};
pub use error::{SwarmError, Result};
