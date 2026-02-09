//! P2P networking layer for coordinator using libp2p

use eva_swarm_common::{CoordinatorMessage, AgentMessage};
use libp2p::{
    gossipsub, mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, PeerId, Swarm, Transport,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Duration;
use tracing::{debug, info, warn};

/// Network behavior for coordinator node
#[derive(NetworkBehaviour)]
pub struct CoordinatorBehavior {
    pub gossipsub: gossipsub::Behaviour,
    pub mdns: mdns::tokio::Behaviour,
}

/// Events from the network layer
pub enum NetworkEvent {
    WorkerRegistration(eva_swarm_common::WorkerRegistration),
    TaskResult(eva_swarm_common::TaskResult),
    StatusUpdate(eva_swarm_common::WorkerStatus),
    Heartbeat { worker_id: String },
}

/// Create and configure libp2p swarm for coordinator
pub async fn create_swarm() -> anyhow::Result<Swarm<CoordinatorBehavior>> {
    // Generate peer ID
    let local_key = libp2p::identity::Keypair::generate_ed25519();
    let local_peer_id = PeerId::from(local_key.public());
    
    info!("Coordinator Peer ID: {}", local_peer_id);

    // Create transport
    let transport = tcp::tokio::Transport::default()
        .upgrade(libp2p::core::upgrade::Version::V1)
        .authenticate(noise::Config::new(&local_key)?)
        .multiplex(yamux::Config::default())
        .boxed();

    // Configure Gossipsub
    let message_id_fn = |message: &gossipsub::Message| {
        let mut hasher = DefaultHasher::new();
        message.data.hash(&mut hasher);
        gossipsub::MessageId::from(hasher.finish().to_string())
    };

    let gossipsub_config = gossipsub::ConfigBuilder::default()
        .heartbeat_interval(Duration::from_secs(1))
        .validation_mode(gossipsub::ValidationMode::Strict)
        .message_id_fn(message_id_fn)
        .build()
        .map_err(|e| anyhow::anyhow!("Gossipsub config error: {}", e))?;

    let mut gossipsub = gossipsub::Behaviour::new(
        gossipsub::MessageAuthenticity::Signed(local_key.clone()),
        gossipsub_config,
    )?;

    // Subscribe to agent topic
    let agent_topic = gossipsub::IdentTopic::new("eva-swarm-agent");
    gossipsub.subscribe(&agent_topic)?;
    info!("Subscribed to topic: {}", agent_topic);

    // Create coordinator topic for broadcasting
    let coordinator_topic = gossipsub::IdentTopic::new("eva-swarm-coordinator");
    gossipsub.subscribe(&coordinator_topic)?;

    // Create mDNS for peer discovery
    let mdns = mdns::tokio::Behaviour::new(
        mdns::Config::default(),
        local_peer_id,
    )?;

    // Create network behavior
    let behaviour = CoordinatorBehavior { gossipsub, mdns };

    // Create swarm
    let swarm = Swarm::new(
        transport,
        behaviour,
        local_peer_id,
        libp2p::swarm::Config::with_tokio_executor()
            .with_idle_connection_timeout(Duration::from_secs(60)),
    );

    Ok(swarm)
}

/// Handle incoming gossipsub messages from agents
pub fn handle_gossipsub_message(
    message: gossipsub::Message,
) -> Option<NetworkEvent> {
    // Deserialize agent message
    match bincode::deserialize::<AgentMessage>(&message.data) {
        Ok(AgentMessage::Registration(registration)) => {
            info!("Received worker registration: {}", registration.worker_id);
            Some(NetworkEvent::WorkerRegistration(registration))
        }
        Ok(AgentMessage::TaskResult(result)) => {
            debug!("Received task result: {} from {}", result.task_id, result.worker_id);
            Some(NetworkEvent::TaskResult(result))
        }
        Ok(AgentMessage::StatusUpdate(status)) => {
            debug!("Received status update from {}", status.worker_id);
            Some(NetworkEvent::StatusUpdate(status))
        }
        Ok(AgentMessage::Heartbeat { worker_id }) => {
            debug!("Received heartbeat from {}", worker_id);
            Some(NetworkEvent::Heartbeat { worker_id })
        }
        Err(e) => {
            warn!("Failed to deserialize agent message: {}", e);
            None
        }
    }
}

/// Broadcast coordinator message to all agents
pub async fn broadcast_message(
    swarm: &mut Swarm<CoordinatorBehavior>,
    message: CoordinatorMessage,
) -> anyhow::Result<()> {
    let topic = gossipsub::IdentTopic::new("eva-swarm-coordinator");
    let data = bincode::serialize(&message)?;
    
    swarm
        .behaviour_mut()
        .gossipsub
        .publish(topic, data)
        .map_err(|e| anyhow::anyhow!("Failed to broadcast message: {}", e))?;
    
    Ok(())
}
