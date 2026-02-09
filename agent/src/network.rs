//! P2P networking layer for agent using libp2p

use eva_swarm_common::{AgentMessage, CoordinatorMessage, WorkerRegistration, TaskResult};
use libp2p::{
    gossipsub, mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, PeerId, Swarm, Transport,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

/// Network behavior for agent node
#[derive(NetworkBehaviour)]
pub struct AgentBehavior {
    pub gossipsub: gossipsub::Behaviour,
    pub mdns: mdns::tokio::Behaviour,
}

/// Events from the network layer
pub enum NetworkEvent {
    TaskRequest(eva_swarm_common::TaskRequest),
    StatusRequest,
    Shutdown,
}

/// Create and configure libp2p swarm for agent
pub async fn create_swarm(
    worker_id: String,
) -> anyhow::Result<(Swarm<AgentBehavior>, mpsc::Receiver<NetworkEvent>)> {
    // Generate peer ID from worker ID
    let local_key = libp2p::identity::Keypair::generate_ed25519();
    let local_peer_id = PeerId::from(local_key.public());
    
    info!("Agent Peer ID: {}", local_peer_id);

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

    // Subscribe to coordinator topic
    let topic = gossipsub::IdentTopic::new("eva-swarm-coordinator");
    gossipsub.subscribe(&topic)?;
    info!("Subscribed to topic: {}", topic);

    // Create mDNS for peer discovery
    let mdns = mdns::tokio::Behaviour::new(
        mdns::Config::default(),
        local_peer_id,
    )?;

    // Create network behavior
    let behaviour = AgentBehavior { gossipsub, mdns };

    // Create swarm
    let swarm = Swarm::new(
        transport,
        behaviour,
        local_peer_id,
        libp2p::swarm::Config::with_tokio_executor()
            .with_idle_connection_timeout(Duration::from_secs(60)),
    );

    // Create channel for network events
    let (tx, rx) = mpsc::channel(100);

    Ok((swarm, rx))
}

/// Handle incoming gossipsub messages
pub fn handle_gossipsub_message(
    message: gossipsub::Message,
) -> Option<NetworkEvent> {
    // Deserialize coordinator message
    match bincode::deserialize::<CoordinatorMessage>(&message.data) {
        Ok(CoordinatorMessage::TaskRequest(task)) => {
            debug!("Received task request: {}", task.task_id);
            Some(NetworkEvent::TaskRequest(task))
        }
        Ok(CoordinatorMessage::StatusRequest) => {
            debug!("Received status request");
            Some(NetworkEvent::StatusRequest)
        }
        Ok(CoordinatorMessage::Shutdown) => {
            info!("Received shutdown signal");
            Some(NetworkEvent::Shutdown)
        }
        Err(e) => {
            warn!("Failed to deserialize coordinator message: {}", e);
            None
        }
    }
}

/// Publish agent message to coordinator
pub async fn publish_message(
    swarm: &mut Swarm<AgentBehavior>,
    message: AgentMessage,
) -> anyhow::Result<()> {
    let topic = gossipsub::IdentTopic::new("eva-swarm-agent");
    let data = bincode::serialize(&message)?;
    
    swarm
        .behaviour_mut()
        .gossipsub
        .publish(topic, data)
        .map_err(|e| anyhow::anyhow!("Failed to publish message: {}", e))?;
    
    Ok(())
}
