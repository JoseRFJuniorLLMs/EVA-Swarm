//! EVA-Swarm Agent - Worker node for distributed ML inference

use eva_swarm_agent::{network, Worker};
use eva_swarm_common::{AgentMessage, WorkerRegistration};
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

    info!("🐝 EVA-Swarm Agent starting...");

    // Generate unique worker ID
    let worker_id = format!("worker-{}", uuid::Uuid::new_v4().to_string()[..8].to_string());
    info!("Worker ID: {}", worker_id);

    // Create worker instance
    let worker = Worker::new(worker_id.clone());

    // Create P2P network swarm
    let (mut swarm, mut network_rx) = network::create_swarm(worker_id.clone()).await?;

    // Listen on all interfaces with random port (or from env)
    let listen_addr = std::env::var("AGENT_LISTEN_ADDR")
        .unwrap_or_else(|_| "/ip4/0.0.0.0/tcp/0".to_string());
    
    swarm.listen_on(listen_addr.parse()?)?;
    info!("Listening on: {}", listen_addr);

    // Connect to coordinator if address provided
    if let Ok(coordinator_addr) = std::env::var("COORDINATOR_ADDR") {
        info!("Connecting to coordinator: {}", coordinator_addr);
        swarm.dial(coordinator_addr.parse()?)?;
    }

    // Heartbeat interval
    let mut heartbeat_interval = time::interval(Duration::from_secs(5));

    // Registration sent flag
    let mut registered = false;

    info!("✅ Agent ready, waiting for tasks...");

    // Main event loop
    loop {
        tokio::select! {
            // Handle swarm events
            event = swarm.select_next_some() => {
                match event {
                    SwarmEvent::NewListenAddr { address, .. } => {
                        info!("Listening on: {}", address);
                    }
                    SwarmEvent::Behaviour(event) => {
                        if let eva_swarm_agent::network::AgentBehavior {
                            gossipsub: gossipsub_event,
                            ..
                        } = event {
                            // Handle gossipsub messages
                            if let libp2p::gossipsub::Event::Message {
                                message,
                                ..
                            } = gossipsub_event {
                                if let Some(net_event) = network::handle_gossipsub_message(message) {
                                    match net_event {
                                        network::NetworkEvent::TaskRequest(task) => {
                                            // Execute task
                                            let worker_clone = worker.clone();
                                            tokio::spawn(async move {
                                                match worker_clone.execute_task(task).await {
                                                    Ok(result) => {
                                                        info!("Task {} completed successfully", result.task_id);
                                                        // In production, publish result back
                                                    }
                                                    Err(e) => {
                                                        error!("Task execution failed: {}", e);
                                                    }
                                                }
                                            });
                                        }
                                        network::NetworkEvent::StatusRequest => {
                                            // Send status update
                                            let status = worker.get_status().await;
                                            if let Err(e) = network::publish_message(
                                                &mut swarm,
                                                AgentMessage::StatusUpdate(status),
                                            ).await {
                                                warn!("Failed to send status: {}", e);
                                            }
                                        }
                                        network::NetworkEvent::Shutdown => {
                                            info!("Shutting down...");
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                        info!("Connected to peer: {}", peer_id);
                        
                        // Send registration on first connection
                        if !registered {
                            let registration = WorkerRegistration {
                                worker_id: worker_id.clone(),
                                capabilities: worker.capabilities.clone(),
                                listen_addr: listen_addr.clone(),
                            };
                            
                            if let Err(e) = network::publish_message(
                                &mut swarm,
                                AgentMessage::Registration(registration),
                            ).await {
                                warn!("Failed to send registration: {}", e);
                            } else {
                                info!("✅ Registered with coordinator");
                                registered = true;
                            }
                        }
                    }
                    SwarmEvent::ConnectionClosed { peer_id, .. } => {
                        warn!("Connection closed: {}", peer_id);
                    }
                    _ => {}
                }
            }

            // Send heartbeat
            _ = heartbeat_interval.tick() => {
                if registered {
                    worker.update_cpu_load().await;
                    
                    if let Err(e) = network::publish_message(
                        &mut swarm,
                        AgentMessage::Heartbeat { worker_id: worker_id.clone() },
                    ).await {
                        warn!("Failed to send heartbeat: {}", e);
                    }
                }
            }
        }
    }

    info!("Agent shutdown complete");
    Ok(())
}
