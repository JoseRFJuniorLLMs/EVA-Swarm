//! Core types for EVA-Swarm distributed AI system

use serde::{Deserialize, Serialize};
use std::fmt;

/// Geographic location (latitude, longitude)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

impl Location {
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self { latitude, longitude }
    }

    /// Calculate Haversine distance to another location in kilometers
    pub fn distance_to(&self, other: &Location) -> f64 {
        const EARTH_RADIUS_KM: f64 = 6371.0;

        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let delta_lat = (other.latitude - self.latitude).to_radians();
        let delta_lon = (other.longitude - self.longitude).to_radians();

        let a = (delta_lat / 2.0).sin().powi(2)
            + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        EARTH_RADIUS_KM * c
    }
}

/// Risk level for elderly person monitoring
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "Low"),
            RiskLevel::Medium => write!(f, "Medium"),
            RiskLevel::High => write!(f, "High"),
            RiskLevel::Critical => write!(f, "Critical"),
        }
    }
}

impl From<f64> for RiskLevel {
    fn from(value: f64) -> Self {
        if value < 0.25 {
            RiskLevel::Low
        } else if value < 0.5 {
            RiskLevel::Medium
        } else if value < 0.75 {
            RiskLevel::High
        } else {
            RiskLevel::Critical
        }
    }
}

/// Elderly person being monitored
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElderlyPerson {
    pub id: u32,
    pub name: String,
    pub location: Location,
    pub risk_level: RiskLevel,
    pub age: u8,
}

impl ElderlyPerson {
    pub fn new(id: u32, name: String, location: Location, risk_level: RiskLevel, age: u8) -> Self {
        Self {
            id,
            name,
            location,
            risk_level,
            age,
        }
    }
}

/// Worker node status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerStatus {
    pub worker_id: String,
    pub cpu_load: f32,
    pub npu_available: bool,
    pub tasks_completed: u64,
    pub tasks_in_progress: u32,
    pub average_latency_ms: f32,
}

impl WorkerStatus {
    pub fn new(worker_id: String) -> Self {
        Self {
            worker_id,
            cpu_load: 0.0,
            npu_available: false,
            tasks_completed: 0,
            tasks_in_progress: 0,
            average_latency_ms: 0.0,
        }
    }

    /// Calculate worker availability heuristic (inverse of load)
    /// Higher value = more available
    pub fn availability(&self) -> f64 {
        let load_factor = 1.0 - (self.cpu_load as f64).min(1.0);
        let queue_factor = 1.0 / (1.0 + self.tasks_in_progress as f64);
        load_factor * queue_factor
    }
}

/// Worker capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerCapabilities {
    pub has_npu: bool,
    pub max_concurrent_tasks: u32,
    pub supported_models: Vec<String>,
}

impl Default for WorkerCapabilities {
    fn default() -> Self {
        Self {
            has_npu: false,
            max_concurrent_tasks: 4,
            supported_models: vec!["mobilenet_v2".to_string()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_location_distance() {
        // Lisboa coordinates
        let loc1 = Location::new(38.7223, -9.1393);
        // Porto coordinates
        let loc2 = Location::new(41.1579, -8.6291);

        let distance = loc1.distance_to(&loc2);
        // Distance should be approximately 274 km
        assert!((distance - 274.0).abs() < 10.0);
    }

    #[test]
    fn test_risk_level_from_f64() {
        assert_eq!(RiskLevel::from(0.1), RiskLevel::Low);
        assert_eq!(RiskLevel::from(0.3), RiskLevel::Medium);
        assert_eq!(RiskLevel::from(0.6), RiskLevel::High);
        assert_eq!(RiskLevel::from(0.9), RiskLevel::Critical);
    }

    #[test]
    fn test_worker_availability() {
        let mut status = WorkerStatus::new("worker-1".to_string());
        status.cpu_load = 0.5;
        status.tasks_in_progress = 2;

        let availability = status.availability();
        assert!(availability > 0.0 && availability < 1.0);
    }
}
