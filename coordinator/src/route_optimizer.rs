//! ACO-based route optimizer for Traveling Salesman Problem (TSP)

use eva_swarm_common::Location;
use rand::Rng;
use tracing::debug;

/// ACO parameters for route optimization
const NUM_ANTS: usize = 20;
const NUM_ITERATIONS: usize = 100;
const ALPHA: f64 = 1.0; // Pheromone influence
const BETA: f64 = 2.0; // Distance heuristic influence
const EVAPORATION_RATE: f64 = 0.5;
const Q: f64 = 100.0; // Quality constant

/// Route optimizer using Ant Colony Optimization
pub struct RouteOptimizer {
    locations: Vec<Location>,
    pheromones: Vec<Vec<f64>>,
    distances: Vec<Vec<f64>>,
}

impl RouteOptimizer {
    /// Create a new route optimizer for given locations
    pub fn new(locations: Vec<Location>) -> Self {
        let n = locations.len();
        
        // Calculate distance matrix
        let mut distances = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    distances[i][j] = locations[i].distance_to(&locations[j]);
                }
            }
        }

        // Initialize pheromones to 1.0
        let pheromones = vec![vec![1.0; n]; n];

        Self {
            locations,
            pheromones,
            distances,
        }
    }

    /// Optimize route using ACO
    pub fn optimize(&mut self) -> (Vec<usize>, f64) {
        let n = self.locations.len();
        let mut best_route = Vec::new();
        let mut best_distance = f64::MAX;

        for iteration in 0..NUM_ITERATIONS {
            let mut iteration_best_route = Vec::new();
            let mut iteration_best_distance = f64::MAX;

            // Each ant constructs a route
            for _ in 0..NUM_ANTS {
                let route = self.construct_route();
                let distance = self.calculate_route_distance(&route);

                if distance < iteration_best_distance {
                    iteration_best_distance = distance;
                    iteration_best_route = route.clone();
                }

                if distance < best_distance {
                    best_distance = distance;
                    best_route = route;
                }
            }

            // Evaporate pheromones
            self.evaporate_pheromones();

            // Deposit pheromones on best route
            self.deposit_pheromones(&iteration_best_route, iteration_best_distance);

            // Log progress every 20 iterations
            if iteration % 20 == 0 {
                debug!(
                    "ACO iteration {}: best distance = {:.2} km",
                    iteration, best_distance
                );
            }
        }

        (best_route, best_distance)
    }

    /// Construct a route using pheromone and distance heuristics
    fn construct_route(&self) -> Vec<usize> {
        let n = self.locations.len();
        let mut route = Vec::with_capacity(n);
        let mut visited = vec![false; n];
        let mut rng = rand::thread_rng();

        // Start at depot (location 0)
        let mut current = 0;
        route.push(current);
        visited[current] = true;

        // Visit all other locations
        for _ in 1..n {
            let next = self.select_next_location(current, &visited);
            route.push(next);
            visited[next] = true;
            current = next;
        }

        route
    }

    /// Select next location based on pheromone and distance
    fn select_next_location(&self, current: usize, visited: &[bool]) -> usize {
        let n = self.locations.len();
        let mut probabilities = Vec::new();
        let mut total_probability = 0.0;

        for next in 0..n {
            if !visited[next] {
                let pheromone = self.pheromones[current][next];
                let distance = self.distances[current][next];
                let heuristic = if distance > 0.0 { 1.0 / distance } else { 1.0 };

                // Probability = pheromone^α * heuristic^β
                let probability = pheromone.powf(ALPHA) * heuristic.powf(BETA);
                probabilities.push((next, probability));
                total_probability += probability;
            }
        }

        if total_probability == 0.0 {
            // Fallback to first unvisited
            return probabilities[0].0;
        }

        // Roulette wheel selection
        let mut rng = rand::thread_rng();
        let mut random_value = rng.gen::<f64>() * total_probability;

        for (next, probability) in probabilities {
            random_value -= probability;
            if random_value <= 0.0 {
                return next;
            }
        }

        // Fallback
        probabilities[0].0
    }

    /// Calculate total distance of a route
    fn calculate_route_distance(&self, route: &[usize]) -> f64 {
        let mut total_distance = 0.0;
        for i in 0..route.len() - 1 {
            total_distance += self.distances[route[i]][route[i + 1]];
        }
        // Return to depot
        total_distance += self.distances[*route.last().unwrap()][route[0]];
        total_distance
    }

    /// Evaporate pheromones
    fn evaporate_pheromones(&mut self) {
        for row in &mut self.pheromones {
            for pheromone in row {
                *pheromone *= 1.0 - EVAPORATION_RATE;
            }
        }
    }

    /// Deposit pheromones on a route
    fn deposit_pheromones(&mut self, route: &[usize], distance: f64) {
        let deposit = Q / distance;
        
        for i in 0..route.len() - 1 {
            let from = route[i];
            let to = route[i + 1];
            self.pheromones[from][to] += deposit;
            self.pheromones[to][from] += deposit; // Symmetric
        }

        // Return to depot
        let from = *route.last().unwrap();
        let to = route[0];
        self.pheromones[from][to] += deposit;
        self.pheromones[to][from] += deposit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_optimizer() {
        // Create 5 locations in Lisboa area
        let locations = vec![
            Location::new(38.7223, -9.1393), // Depot
            Location::new(38.7100, -9.1350),
            Location::new(38.7300, -9.1450),
            Location::new(38.7150, -9.1300),
            Location::new(38.7250, -9.1400),
        ];

        let mut optimizer = RouteOptimizer::new(locations);
        let (route, distance) = optimizer.optimize();

        // Verify route visits all locations
        assert_eq!(route.len(), 5);
        assert!(route.contains(&0));
        assert!(route.contains(&1));
        assert!(route.contains(&2));
        assert!(route.contains(&3));
        assert!(route.contains(&4));

        // Distance should be positive
        assert!(distance > 0.0);
    }
}
