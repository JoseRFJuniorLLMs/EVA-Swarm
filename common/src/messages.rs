//! Message types for P2P communication between coordinator and agents

use serde::{Deserialize, Serialize};
use crate::types::{WorkerStatus, WorkerCapabilities};

/// Unique identifier for tasks
pub type TaskId = u64;

/// Type of ML inference task
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaskType {
    FallDetection,
    ActivityRecognition,
    HealthMonitoring,
}

/// Task request sent from coordinator to agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRequest {
    pub task_id: TaskId,
    pub task_type: TaskType,
    /// Serialized input data (e.g., image tensor)
    pub data: Vec<u8>,
    pub priority: u8,
    pub timeout_ms: u64,
}

impl TaskRequest {
    pub fn new(task_id: TaskId, task_type: TaskType, data: Vec<u8>) -> Self {
        Self {
            task_id,
            task_type,
            data,
            priority: 5,
            timeout_ms: 5000,
        }
    }
}

/// Task result sent from agent to coordinator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: TaskId,
    pub worker_id: String,
    /// Serialized output data (e.g., classification result)
    pub result: Vec<u8>,
    pub latency_ms: u64,
    pub success: bool,
    pub error_message: Option<String>,
}

impl TaskResult {
    pub fn success(task_id: TaskId, worker_id: String, result: Vec<u8>, latency_ms: u64) -> Self {
        Self {
            task_id,
            worker_id,
            result,
            latency_ms,
            success: true,
            error_message: None,
        }
    }

    pub fn error(task_id: TaskId, worker_id: String, error: String) -> Self {
        Self {
            task_id,
            worker_id,
            result: Vec::new(),
            latency_ms: 0,
            success: false,
            error_message: Some(error),
        }
    }
}

/// Worker registration message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerRegistration {
    pub worker_id: String,
    pub capabilities: WorkerCapabilities,
    pub listen_addr: String,
}

/// Messages sent from coordinator to agents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CoordinatorMessage {
    /// Request to execute a task
    TaskRequest(TaskRequest),
    /// Request for worker status update
    StatusRequest,
    /// Shutdown signal
    Shutdown,
}

/// Messages sent from agents to coordinator
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentMessage {
    /// Worker registration
    Registration(WorkerRegistration),
    /// Task result
    TaskResult(TaskResult),
    /// Status update
    StatusUpdate(WorkerStatus),
    /// Heartbeat
    Heartbeat { worker_id: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_request_serialization() {
        let task = TaskRequest::new(1, TaskType::FallDetection, vec![1, 2, 3, 4]);
        let serialized = bincode::serialize(&task).unwrap();
        let deserialized: TaskRequest = bincode::deserialize(&serialized).unwrap();
        assert_eq!(task.task_id, deserialized.task_id);
        assert_eq!(task.task_type, deserialized.task_type);
    }

    #[test]
    fn test_task_result_success() {
        let result = TaskResult::success(1, "worker-1".to_string(), vec![0, 1], 10);
        assert!(result.success);
        assert!(result.error_message.is_none());
    }

    #[test]
    fn test_task_result_error() {
        let result = TaskResult::error(1, "worker-1".to_string(), "NPU unavailable".to_string());
        assert!(!result.success);
        assert!(result.error_message.is_some());
    }
}
