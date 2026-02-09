//! Ant Colony Optimization for task scheduling

use eva_swarm_common::WorkerStatus;
use rand::Rng;
use std::collections::HashMap;
use tracing::debug;

/// ACO parameters for task scheduling
const ALPHA: f64 = 1.0; // Pheromone influence
const BETA: f64 = 2.0; // Heuristic influence
const EVAPORATION_RATE: f64 = 0.1;
const Q: f64 = 1000.0; // Quality constant for pheromone deposit

/// ACO-based task scheduler
pub struct AcoScheduler {
    /// Pheromone trails for each worker (worker_id -> pheromone level)
    pheromones: HashMap<String, f64>,
}

impl AcoScheduler {
    pub fn new() -> Self {
        Self {
            pheromones: HashMap::new(),
        }
    }

    /// Select best worker for a task using ACO
    pub fn select_worker(&mut self, workers: &HashMap<String, WorkerStatus>) -> Option<String> {
        if workers.is_empty() {
            return None;
        }

        // Initialize pheromones for new workers
        for worker_id in workers.keys() {
            self.pheromones.entry(worker_id.clone()).or_insert(1.0);
        }

        // Calculate probabilities for each worker
        let mut probabilities: Vec<(String, f64)> = Vec::new();
        let mut total_probability = 0.0;

        for (worker_id, status) in workers.iter() {
            let pheromone = self.pheromones.get(worker_id).copied().unwrap_or(1.0);
            let availability = status.availability();

            // Probability = pheromone^α * availability^β
            let probability = pheromone.powf(ALPHA) * availability.powf(BETA);
            
            probabilities.push((worker_id.clone(), probability));
            total_probability += probability;
        }

        if total_probability == 0.0 {
            // Fallback to random selection
            let worker_ids: Vec<_> = workers.keys().cloned().collect();
            return Some(worker_ids[rand::thread_rng().gen_range(0..worker_ids.len())].clone());
        }

        // Roulette wheel selection
        let mut rng = rand::thread_rng();
        let mut random_value = rng.gen::<f64>() * total_probability;

        for (worker_id, probability) in probabilities {
            random_value -= probability;
            if random_value <= 0.0 {
                debug!(
                    "Selected worker {} (pheromone: {:.3}, probability: {:.3})",
                    worker_id,
                    self.pheromones.get(&worker_id).unwrap_or(&1.0),
                    probability / total_probability
                );
                return Some(worker_id);
            }
        }

        // Fallback (should not reach here)
        probabilities.first().map(|(id, _)| id.clone())
    }

    /// Update pheromones after task completion
    pub fn update_pheromones(&mut self, worker_id: &str, latency_ms: u64, success: bool) {
        // Evaporate all pheromones
        for pheromone in self.pheromones.values_mut() {
            *pheromone *= 1.0 - EVAPORATION_RATE;
        }

        // Reinforce pheromone for successful task
        if success {
            let deposit = Q / (latency_ms as f64).max(1.0);
            *self.pheromones.entry(worker_id.to_string()).or_insert(1.0) += deposit;
            
            debug!(
                "Updated pheromone for {}: +{:.3} (total: {:.3})",
                worker_id,
                deposit,
                self.pheromones.get(worker_id).unwrap()
            );
        }
    }

    /// Get current pheromone level for a worker
    pub fn get_pheromone(&self, worker_id: &str) -> f64 {
        self.pheromones.get(worker_id).copied().unwrap_or(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aco_scheduler_selection() {
        let mut scheduler = AcoScheduler::new();
        let mut workers = HashMap::new();

        let mut status1 = WorkerStatus::new("worker-1".to_string());
        status1.cpu_load = 0.2;
        status1.tasks_in_progress = 1;

        let mut status2 = WorkerStatus::new("worker-2".to_string());
        status2.cpu_load = 0.8;
        status2.tasks_in_progress = 3;

        workers.insert("worker-1".to_string(), status1);
        workers.insert("worker-2".to_string(), status2);

        // Worker 1 should be selected more often due to lower load
        let mut worker1_count = 0;
        for _ in 0..100 {
            if let Some(selected) = scheduler.select_worker(&workers) {
                if selected == "worker-1" {
                    worker1_count += 1;
                }
            }
        }

        // Worker 1 should be selected more than 50% of the time
        assert!(worker1_count > 50);
    }

    #[test]
    fn test_pheromone_update() {
        let mut scheduler = AcoScheduler::new();
        scheduler.pheromones.insert("worker-1".to_string(), 1.0);

        // Successful task with low latency should increase pheromone
        scheduler.update_pheromones("worker-1", 10, true);
        assert!(scheduler.get_pheromone("worker-1") > 1.0);

        // Failed task should not increase pheromone (only evaporation)
        let before = scheduler.get_pheromone("worker-1");
        scheduler.update_pheromones("worker-1", 10, false);
        assert!(scheduler.get_pheromone("worker-1") < before);
    }
}
