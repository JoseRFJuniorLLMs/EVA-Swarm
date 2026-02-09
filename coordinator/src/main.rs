//! EVA-Swarm Coordinator - Master node for distributed ML inference

use eva_swarm_coordinator::{
    Coordinator, RouteOptimizer, eldercare_demo, network,
};
use eva_swarm_common::{CoordinatorMessage, Location};
use libp2p::swarm::SwarmEvent;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, warn};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        )
        .init();

    info!("🐝 EVA-Swarm Coordinator starting...");

    // Create coordinator instance
    let coordinator = Coordinator::new();

    // Create P2P network swarm
    let mut swarm = network::create_swarm().await?;

    // Listen on configured address
    let listen_addr = std::env::var("COORDINATOR_LISTEN")
        .unwrap_or_else(|_| "/ip4/0.0.0.0/tcp/8000".to_string());
    
    swarm.listen_on(listen_addr.parse()?)?;
    info!("Listening on: {}", listen_addr);

    // Demo timer - run eldercare demo after 10 seconds
    let mut demo_timer = time::interval(Duration::from_secs(10));
    demo_timer.tick().await; // First tick completes immediately
    let mut demo_run = false;

    info!("✅ Coordinator ready, waiting for workers...");

    // Main event loop
    loop {
        tokio::select! {
            // Handle swarm events
            event = swarm.select_next_some() => {
                match event {
                    SwarmEvent::NewListenAddr { address, .. } => {
                        info!("📡 Listening on: {}", address);
                    }
                    SwarmEvent::Behaviour(event) => {
                        // Handle gossipsub messages from agents
                        if let libp2p::gossipsub::Event::Message { message, .. } = event.gossipsub {
                            if let Some(net_event) = network::handle_gossipsub_message(message) {
                                match net_event {
                                    network::NetworkEvent::WorkerRegistration(reg) => {
                                        coordinator.register_worker(reg).await;
                                    }
                                    network::NetworkEvent::TaskResult(result) => {
                                        coordinator.handle_task_result(result).await;
                                    }
                                    network::NetworkEvent::StatusUpdate(status) => {
                                        coordinator.update_worker_status(status).await;
                                    }
                                    network::NetworkEvent::Heartbeat { worker_id } => {
                                        coordinator.handle_heartbeat(worker_id).await;
                                    }
                                }
                            }
                        }
                    }
                    SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                        info!("✅ Worker connected: {}", peer_id);
                    }
                    SwarmEvent::ConnectionClosed { peer_id, .. } => {
                        warn!("❌ Worker disconnected: {}", peer_id);
                    }
                    _ => {}
                }
            }

            // Run eldercare demo after 10 seconds
            _ = demo_timer.tick() => {
                if !demo_run && coordinator.worker_count().await > 0 {
                    demo_run = true;
                    
                    info!("🏥 Starting Eldercare Demo...");
                    
                    // Generate elderly persons
                    let elderly_persons = eldercare_demo::generate_elderly_persons(10);
                    info!("Generated {} elderly persons in Lisboa", elderly_persons.len());

                    // Extract locations for route optimization
                    let locations: Vec<Location> = elderly_persons
                        .iter()
                        .map(|p| p.location)
                        .collect();

                    // Optimize caregiver route using ACO
                    info!("🐜 Running ACO route optimization...");
                    let mut route_optimizer = RouteOptimizer::new(locations);
                    let (route, distance) = route_optimizer.optimize();

                    info!("✅ Optimized route: {:?}", route);
                    info!("📏 Total distance: {:.2} km", distance);
                    info!("⏱️  Estimated time: {} minutes", (distance * 10.0) as u32);

                    // Submit fall detection tasks for each elderly person
                    info!("📋 Submitting fall detection tasks...");
                    for person in &elderly_persons {
                        // Create dummy sensor data
                        let sensor_data = vec![person.id as u8; 100];
                        
                        if let Some((worker_id, task)) = coordinator.delegate_task(
                            eva_swarm_common::messages::TaskType::FallDetection,
                            sensor_data,
                        ).await {
                            info!(
                                "📤 Task {} for {} (risk: {}) → worker {}",
                                task.task_id, person.name, person.risk_level, worker_id
                            );

                            // Broadcast task to workers
                            if let Err(e) = network::broadcast_message(
                                &mut swarm,
                                CoordinatorMessage::TaskRequest(task),
                            ).await {
                                error!("Failed to broadcast task: {}", e);
                            }
                        } else {
                            warn!("No available workers for task");
                        }
                    }

                    info!("✅ Eldercare demo completed!");
                } else if !demo_run {
                    info!("⏳ Waiting for workers before running demo...");
                }
            }
        }
    }
}
