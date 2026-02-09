//! # EVA-Swarm Agent
//!
//! Worker node that executes ML inference tasks using NPU/CPU acceleration.

pub mod worker;
pub mod network;

pub use worker::Worker;
pub use network::AgentBehavior;
