//! Worker implementation for task execution

use eva_swarm_common::{
    TaskRequest, TaskResult, WorkerStatus, WorkerCapabilities, Result, SwarmError,
};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

/// Worker node that executes ML inference tasks
#[derive(Clone)]
pub struct Worker {
    pub worker_id: String,
    pub status: Arc<Mutex<WorkerStatus>>,
    pub capabilities: WorkerCapabilities,
    // ONNX Runtime session would go here in production
    // session: Arc<ort::Session>,
}

impl Worker {
    /// Create a new worker instance
    pub fn new(worker_id: String) -> Self {
        let capabilities = detect_capabilities();
        let status = Arc::new(Mutex::new(WorkerStatus::new(worker_id.clone())));

        info!(
            "Worker initialized: {} (NPU: {})",
            worker_id, capabilities.has_npu
        );

        Self {
            worker_id,
            status,
            capabilities,
        }
    }

    /// Execute an inference task
    pub async fn execute_task(&self, task: TaskRequest) -> Result<TaskResult> {
        let start = Instant::now();
        
        info!(
            "Executing task {} (type: {:?}, priority: {})",
            task.task_id, task.task_type, task.priority
        );

        // Update status: increment in-progress tasks
        {
            let mut status = self.status.lock().await;
            status.tasks_in_progress += 1;
        }

        // Simulate inference (in production, this would use ONNX Runtime)
        let result = self.run_inference(&task).await?;

        let latency_ms = start.elapsed().as_millis() as u64;

        // Update status: decrement in-progress, increment completed
        {
            let mut status = self.status.lock().await;
            status.tasks_in_progress -= 1;
            status.tasks_completed += 1;
            
            // Update average latency (exponential moving average)
            let alpha = 0.3;
            status.average_latency_ms = 
                alpha * latency_ms as f32 + (1.0 - alpha) * status.average_latency_ms;
        }

        info!(
            "Task {} completed in {}ms",
            task.task_id, latency_ms
        );

        Ok(TaskResult::success(
            task.task_id,
            self.worker_id.clone(),
            result,
            latency_ms,
        ))
    }

    /// Run ML inference (simulated for now)
    async fn run_inference(&self, task: &TaskRequest) -> Result<Vec<u8>> {
        // Simulate processing time (8-12ms as per benchmarks)
        let processing_time = if self.capabilities.has_npu {
            8 + (rand::random::<u64>() % 5) // 8-12ms with NPU
        } else {
            15 + (rand::random::<u64>() % 10) // 15-25ms with CPU
        };
        
        tokio::time::sleep(tokio::time::Duration::from_millis(processing_time)).await;

        // In production, this would:
        // 1. Deserialize input tensor from task.data
        // 2. Run ONNX inference: session.run(inputs)?
        // 3. Serialize output tensor
        
        // For demo, return dummy classification result
        let result = match task.task_type {
            eva_swarm_common::messages::TaskType::FallDetection => {
                // Simulate fall detection probability
                let fall_probability = rand::random::<f32>();
                serde_json::to_vec(&serde_json::json!({
                    "fall_detected": fall_probability > 0.7,
                    "confidence": fall_probability,
                }))
                .map_err(|e| SwarmError::Serialization(bincode::Error::from(e)))?
            }
            eva_swarm_common::messages::TaskType::ActivityRecognition => {
                serde_json::to_vec(&serde_json::json!({
                    "activity": "walking",
                    "confidence": 0.85,
                }))
                .map_err(|e| SwarmError::Serialization(bincode::Error::from(e)))?
            }
            eva_swarm_common::messages::TaskType::HealthMonitoring => {
                serde_json::to_vec(&serde_json::json!({
                    "heart_rate": 72,
                    "status": "normal",
                }))
                .map_err(|e| SwarmError::Serialization(bincode::Error::from(e)))?
            }
        };

        Ok(result)
    }

    /// Get current worker status
    pub async fn get_status(&self) -> WorkerStatus {
        self.status.lock().await.clone()
    }

    /// Update CPU load (would be real system metrics in production)
    pub async fn update_cpu_load(&self) {
        let mut status = self.status.lock().await;
        // Simulate CPU load based on tasks in progress
        status.cpu_load = (status.tasks_in_progress as f32 * 0.25).min(1.0);
    }
}

/// Detect worker capabilities (NPU, CPU cores, etc.)
fn detect_capabilities() -> WorkerCapabilities {
    // In production on Redox OS, this would:
    // 1. Check for NPU device at /scheme/npu or similar
    // 2. Query NPU capabilities via ioctl
    // 3. Detect supported ONNX operators
    
    // For development, check environment variable
    let has_npu = std::env::var("NPU_DEVICE").is_ok();
    
    WorkerCapabilities {
        has_npu,
        max_concurrent_tasks: 4,
        supported_models: vec![
            "mobilenet_v2".to_string(),
            "fall_detection".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eva_swarm_common::messages::TaskType;

    #[tokio::test]
    async fn test_worker_creation() {
        let worker = Worker::new("test-worker".to_string());
        assert_eq!(worker.worker_id, "test-worker");
        
        let status = worker.get_status().await;
        assert_eq!(status.tasks_completed, 0);
        assert_eq!(status.tasks_in_progress, 0);
    }

    #[tokio::test]
    async fn test_task_execution() {
        let worker = Worker::new("test-worker".to_string());
        let task = TaskRequest::new(1, TaskType::FallDetection, vec![1, 2, 3, 4]);
        
        let result = worker.execute_task(task).await.unwrap();
        
        assert!(result.success);
        assert_eq!(result.task_id, 1);
        assert!(result.latency_ms > 0);
        
        let status = worker.get_status().await;
        assert_eq!(status.tasks_completed, 1);
        assert_eq!(status.tasks_in_progress, 0);
    }
}
