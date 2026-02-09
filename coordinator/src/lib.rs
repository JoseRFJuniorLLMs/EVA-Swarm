//! # EVA-Swarm Coordinator
//!
//! Master node that delegates tasks and optimizes routes using swarm intelligence.

pub mod coordinator;
pub mod network;
pub mod aco_scheduler;
pub mod route_optimizer;
pub mod eldercare_demo;

pub use coordinator::Coordinator;
pub use network::CoordinatorBehavior;
pub use aco_scheduler::AcoScheduler;
pub use route_optimizer::RouteOptimizer;
