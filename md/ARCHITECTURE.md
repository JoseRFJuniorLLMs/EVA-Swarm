# EVA-Swarm Architecture

## System Overview

EVA-Swarm implements a distributed swarm intelligence system using the microkernel philosophy. The system consists of:

1. **Coordinator Node**: Central orchestrator for task delegation and route optimization
2. **Worker Nodes**: Distributed compute units that execute ML inference tasks
3. **P2P Network**: libp2p-based communication layer with gossipsub and mDNS
4. **Swarm Algorithms**: ACO for task scheduling and route optimization

## Component Architecture

### 1. Common Library (`eva-swarm-common`)

Provides shared types and protocols:

```rust
// Core types
pub struct NodeId(Uuid);
pub struct TaskId(u64);
pub struct InferenceTask { ... }
pub struct InferenceResult { ... }

// Swarm messages (MCP-based)
pub enum SwarmMessage {
    Heartbeat { node_id, status },
    TaskDelegation { task },
    TaskAccept { task_id, worker_id },
    TaskReject { task_id, worker_id, reason },
    TaskResult { result },
    ElderlyAlert { ... },
    RouteOptimizationRequest { ... },
}
```

### 2. Worker Agent (`eva-swarm-agent`)

Responsibilities:
- Execute ML inference tasks on NPU/CPU
- Report system status (CPU, NPU, memory)
- Accept/reject tasks based on capacity
- P2P communication with coordinator

#### Module Breakdown

**main.rs**: Event loop and message handling
```rust
pub struct EvaAgent {
    node_id: NodeId,
    swarm: Swarm<EvaBehaviour>,
    task_executor: TaskExecutor,
    system_monitor: SystemMonitor,
}
```

**network.rs**: libp2p behaviour
```rust
pub struct EvaBehaviour {
    gossipsub: gossipsub::Behaviour,
    mdns: mdns::Behaviour,
}
```

**task_executor.rs**: ONNX Runtime inference
```rust
pub struct TaskExecutor {
    onnx_env: Environment,
    npu_available: bool,
}
```

**system_monitor.rs**: Resource monitoring
```rust
pub struct SystemMonitor {
    system: sysinfo::System,
}
```

### 3. Coordinator (`eva-swarm-coordinator`)

Responsibilities:
- Maintain registry of active workers
- Delegate tasks using ACO scheduler
- Optimize routes for eldercare visits
- Collect and analyze results

#### Module Breakdown

**main.rs**: Coordinator logic
```rust
pub struct EvaCoordinator {
    scheduler: TaskScheduler,
    route_optimizer: RouteOptimizer,
    worker_nodes: HashMap<NodeId, NodeStatus>,
    pending_tasks: HashMap<TaskId, InferenceTask>,
}
```

**scheduler.rs**: ACO-based task scheduling
```rust
pub struct TaskScheduler {
    pheromones: HashMap<(NodeId, String), f32>,
    alpha: f32,  // Pheromone importance
    beta: f32,   // Heuristic importance
}
```

**route_optimizer.rs**: ACO for TSP
```rust
pub struct RouteOptimizer {
    num_ants: usize,
    iterations: usize,
    evaporation_rate: f32,
}
```

## Communication Protocol

### P2P Stack

```
┌─────────────────────────────┐
│   Application Messages      │  SwarmMessage (bincode)
├─────────────────────────────┤
│   Gossipsub                 │  Topic: "eva-swarm"
├─────────────────────────────┤
│   Yamux                     │  Stream multiplexing
├─────────────────────────────┤
│   Noise                     │  Encryption
├─────────────────────────────┤
│   TCP                       │  Transport
└─────────────────────────────┘
```

### Message Flow

#### Task Delegation

```
Coordinator                     Worker
    |                              |
    |---TaskDelegation------------>|
    |                              | (evaluate capacity)
    |<--TaskAccept/TaskReject------|
    |                              | (execute task)
    |<--TaskResult-----------------|
    |                              |
```

#### Heartbeat

```
Worker                         Coordinator
    |                              |
    |---Heartbeat----------------->|
    |   (NodeStatus)               | (update registry)
    |                              |
    (every 5 seconds)
```

## Ant Colony Optimization

### Task Scheduling Algorithm

**Objective**: Select optimal worker for each task

**Parameters**:
- α = 1.0 (pheromone influence)
- β = 2.0 (heuristic influence)
- ρ = 0.1 (evaporation rate)

**Heuristic**: Worker availability
```rust
availability[i] = 1.0 / (1.0 + load[i])
load[i] = (cpu_usage[i] + npu_usage[i]) / 200.0
```

**Selection Probability**:
```rust
P[i] = (pheromone[i]^α * availability[i]^β) / Σ(pheromone[j]^α * availability[j]^β)
```

**Pheromone Update**:
```rust
// Evaporation
pheromone[i] *= (1.0 - ρ)

// Reinforcement (on task completion)
reward = 1000.0 / execution_time_ms
pheromone[worker, task_type] += reward
```

### Route Optimization Algorithm

**Objective**: Find shortest path visiting all elderly persons (TSP)

**Parameters**:
- Ants = 20
- Iterations = 100
- α = 1.0
- β = 2.0
- ρ = 0.5 (higher evaporation for exploration)

**Heuristic**: Distance
```rust
η[i][j] = 1.0 / distance[i][j]
```

**Construction**:
```rust
for each ant:
    start at random location
    while unvisited locations exist:
        select next = roulette_wheel_selection(
            P[j] = (pheromone[current][j]^α * η[current][j]^β) / Σ
        )
        move to next
```

**Update**:
```rust
// Evaporation
for all edges:
    pheromone[i][j] *= (1.0 - ρ)

// Deposit on best route
deposit = Q / best_route_distance
for each edge in best_route:
    pheromone[edge] += deposit
```

## NPU Integration

### Redox OS NPU Driver

The system uses the Intel NPU userspace driver developed for Redox OS:

- **Device**: Intel Meteor Lake VPU 4.0 (PCI ID 0x7D1D)
- **Interface**: `npu:` scheme (Redox native)
- **DMA**: `memory:phys_contiguous` with uncacheable mapping
- **Firmware**: Intel VPU 40xx firmware loaded at boot

### ONNX Runtime Integration

Workers use ONNX Runtime with NPU backend:

```rust
let session = onnx_env
    .new_session_builder()?
    .with_optimization_level(GraphOptimizationLevel::Level3)?
    .with_intra_threads(4)?
    .with_model_from_file(model_path)?;

let outputs = session.run(vec![input_tensor])?;
```

## Eldercare Use Case

### Workflow

1. **Simulation**: Generate 10 elderly persons with locations and health data
2. **Risk Assessment**: ML inference (fall detection, mood analysis)
3. **Route Optimization**: ACO finds optimal visitation order
4. **Task Distribution**: Coordinator delegates inference to workers
5. **Results**: Aggregate and display route + alerts

### Metrics

- **Route Distance**: Minimized via ACO (typically 1.5-2.5 km for 10 locations)
- **Inference Latency**: 8-12ms per task on NPU
- **Scalability**: Tested with 3-10 worker nodes

## Deployment Scenarios

### Development (Linux/macOS/Windows)

- All components on single machine
- Multiple processes communicating via localhost
- Mock NPU inference

### Redox OS Cluster

- 3+ QEMU VMs with Redox OS
- Network via QEMU tap interfaces
- Real NPU inference (if hardware available)

### Production (Future)

- Multiple physical machines with Intel NPUs
- Secure P2P over internet (relay servers if NAT)
- Scalable to 100+ nodes

## Performance Considerations

### Bottlenecks

1. **Network I/O**: Mitigated by local-first execution
2. **Serialization**: Bincode for efficient encoding
3. **NPU Availability**: CPU fallback when NPU unavailable

### Optimizations

1. **Pipelined Execution**: Workers execute tasks while coordinator schedules next batch
2. **Batching**: Group similar tasks for single ML model load
3. **Caching**: Models loaded once and reused

## Security

### P2P Security

- **Encryption**: Noise protocol (XX handshake)
- **Authentication**: Ed25519 keypairs
- **Message Signing**: Gossipsub signed messages

### Future Enhancements

- Access control for task submission
- Encrypted task payloads
- Worker reputation system

## Monitoring & Debugging

### Logs

- **Level**: `RUST_LOG=debug` for verbose output
- **Location**: stdout or `logs/` directory

### Metrics

- Worker heartbeats (every 5s)
- Task completion times
- ACO convergence rate
- Network latency

### Tools

```bash
# Monitor coordinator
tail -f logs/coordinator.log | grep "ACO\|Task"

# Monitor workers
tail -f logs/agent*.log | grep "Inference\|accepted"

# Network debug
RUST_LOG=libp2p=debug cargo run
```

## Future Work

1. **Additional Algorithms**: PSO, Genetic Algorithms
2. **Web Dashboard**: Real-time swarm visualization
3. **Fault Tolerance**: Worker failure recovery
4. **Auto-scaling**: Dynamic worker addition/removal
5. **Multi-cluster**: Hierarchical swarm coordination
