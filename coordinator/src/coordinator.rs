//! Coordinator implementation - manages workers and delegates tasks

use crate::aco_scheduler::AcoScheduler;
use eva_swarm_common::{
    TaskRequest, TaskResult, WorkerStatus, WorkerRegistration, CoordinatorMessage,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn, debug};

/// Coordinator manages the swarm of workers
pub struct Coordinator {
    /// Registry of active workers
    workers: Arc<Mutex<HashMap<String, WorkerStatus>>>,
    /// ACO-based task scheduler
    scheduler: Arc<Mutex<AcoScheduler>>,
    /// Task counter for generating unique IDs
    task_counter: Arc<Mutex<u64>>,
}

impl Coordinator {
    pub fn new() -> Self {
        Self {
            workers: Arc::new(Mutex::new(HashMap::new())),
            scheduler: Arc::new(Mutex::new(AcoScheduler::new())),
            task_counter: Arc::new(Mutex::new(0)),
        }
    }

    /// Register a new worker
    pub async fn register_worker(&self, registration: WorkerRegistration) {
        let mut workers = self.workers.lock().await;
        
        let status = WorkerStatus {
            worker_id: registration.worker_id.clone(),
            cpu_load: 0.0,
            npu_available: registration.capabilities.has_npu,
            tasks_completed: 0,
            tasks_in_progress: 0,
            average_latency_ms: 0.0,
        };

        workers.insert(registration.worker_id.clone(), status);
        
        info!(
            "✅ Worker registered: {} (NPU: {}, max tasks: {})",
            registration.worker_id,
            registration.capabilities.has_npu,
            registration.capabilities.max_concurrent_tasks
        );
    }

    /// Update worker status
    pub async fn update_worker_status(&self, status: WorkerStatus) {
        let mut workers = self.workers.lock().await;
        workers.insert(status.worker_id.clone(), status);
        debug!("Updated status for worker: {}", status.worker_id);
    }

    /// Handle worker heartbeat
    pub async fn handle_heartbeat(&self, worker_id: String) {
        let workers = self.workers.lock().await;
        if workers.contains_key(&worker_id) {
            debug!("Heartbeat from worker: {}", worker_id);
        } else {
            warn!("Heartbeat from unknown worker: {}", worker_id);
        }
    }

    /// Create and delegate a task
    pub async fn delegate_task(
        &self,
        task_type: eva_swarm_common::messages::TaskType,
        data: Vec<u8>,
    ) -> Option<(String, TaskRequest)> {
        // Select best worker using ACO
        let workers = self.workers.lock().await;
        let mut scheduler = self.scheduler.lock().await;
        
        let selected_worker = scheduler.select_worker(&workers)?;
        drop(workers); // Release lock

        // Generate task ID
        let mut counter = self.task_counter.lock().await;
        *counter += 1;
        let task_id = *counter;
        drop(counter);

        // Create task request
        let task = TaskRequest::new(task_id, task_type, data);

        info!(
            "📋 Task {} delegated to worker: {}",
            task_id, selected_worker
        );

        Some((selected_worker, task))
    }

    /// Handle task result
    pub async fn handle_task_result(&self, result: TaskResult) {
        info!(
            "✅ Task {} completed by {} in {}ms (success: {})",
            result.task_id, result.worker_id, result.latency_ms, result.success
        );

        // Update ACO pheromones
        let mut scheduler = self.scheduler.lock().await;
        scheduler.update_pheromones(&result.worker_id, result.latency_ms, result.success);
    }

    /// Get number of registered workers
    pub async fn worker_count(&self) -> usize {
        self.workers.lock().await.len()
    }

    /// Get all worker statuses
    pub async fn get_all_workers(&self) -> HashMap<String, WorkerStatus> {
        self.workers.lock().await.clone()
    }
}

impl Default for Coordinator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eva_swarm_common::WorkerCapabilities;

    #[tokio::test]
    async fn test_worker_registration() {
        let coordinator = Coordinator::new();
        
        let registration = WorkerRegistration {
            worker_id: "test-worker".to_string(),
            capabilities: WorkerCapabilities::default(),
            listen_addr: "/ip4/127.0.0.1/tcp/8001".to_string(),
        };

        coordinator.register_worker(registration).await;
        assert_eq!(coordinator.worker_count().await, 1);
    }

    #[tokio::test]
    async fn test_task_delegation() {
        let coordinator = Coordinator::new();
        
        // Register a worker
        let registration = WorkerRegistration {
            worker_id: "test-worker".to_string(),
            capabilities: WorkerCapabilities::default(),
            listen_addr: "/ip4/127.0.0.1/tcp/8001".to_string(),
        };
        coordinator.register_worker(registration).await;

        // Delegate a task
        let result = coordinator.delegate_task(
            eva_swarm_common::messages::TaskType::FallDetection,
            vec![1, 2, 3],
        ).await;

        assert!(result.is_some());
        let (worker_id, task) = result.unwrap();
        assert_eq!(worker_id, "test-worker");
        assert_eq!(task.task_id, 1);
    }
}
