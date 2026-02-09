# EVA-Swarm Quick Start Guide

Get EVA-Swarm running in under 5 minutes!

## Prerequisites

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustup default nightly

# Linux: Install system dependencies
sudo apt install -y build-essential pkg-config libssl-dev

# macOS: Install system dependencies
brew install pkg-config openssl
```

## Installation

```bash
# Clone the repository
git clone https://github.com/JoseRFJuniorLLMs/EVA-Swarm.git
cd EVA-Swarm

# Build (takes 2-5 minutes on first run)
cargo build --release
```

## Running the Demo

### Option 1: Automated Script (Recommended)

```bash
# Start full cluster (1 coordinator + 3 workers)
./scripts/dev-local.sh
```

This will:
1. Build all components
2. Start coordinator on port 8000
3. Start 3 worker agents
4. Automatically run eldercare demo after 10s
5. Tail coordinator logs

**Press Ctrl+C to stop**

### Option 2: Manual Start

```bash
# Terminal 1: Coordinator
RUST_LOG=info cargo run -p eva-swarm-coordinator --release

# Wait ~3 seconds for coordinator to start, then note the address
# Example output: "Set COORDINATOR_ADDR=/ip4/127.0.0.1/tcp/8000"

# Terminal 2-4: Workers
RUST_LOG=info COORDINATOR_ADDR=/ip4/127.0.0.1/tcp/8000 \
cargo run -p eva-swarm-agent --release
```

## What You'll See

### Coordinator Output

```
INFO  EVA Coordinator: Listening on /ip4/0.0.0.0/tcp/8000
INFO  Worker connected: 12D3KooW...
INFO  Worker node-abc: CPU 15.2%, NPU 0.0%, Tasks: 0
INFO  Starting Eldercare Demo with 10 simulated elderly persons
INFO  ACO optimization: iteration 0: best distance = 2.34 km
...
INFO  ACO optimization: iteration 80: best distance = 1.48 km
INFO  Optimized route: [0, 2, 4, 6, 8, 9, 7, 5, 3, 1]
INFO  Total distance: 1.48 km
INFO  Submitted fall detection task for Elder 0 (risk: 0.87)
```

### Worker Output

```
INFO  EVA Agent: Local PeerID: 12D3KooW...
INFO  Connected to peer: 12D3KooW... (coordinator)
INFO  Received task delegation: TaskId(1)
INFO  ACO selected worker node-abc (prob=0.456)
INFO  Inference completed in 103ms
```

## Understanding the Demo

The eldercare demo simulates:

1. **10 Elderly Persons** in Lisboa with:
   - GPS coordinates
   - Risk levels (fall risk, health status)
   - Real-time health monitoring needs

2. **ACO Route Optimization**:
   - Calculates optimal visit order
   - Minimizes total travel distance
   - Accounts for risk levels (high-risk first)

3. **Distributed ML Inference**:
   - Fall detection models (MobileNetV2)
   - Mood analysis via voice
   - Vital signs anomaly detection

4. **Task Scheduling**:
   - ACO selects best worker for each task
   - Load balancing across workers
   - Pheromone trails learn from history

## Monitoring

### View All Logs

```bash
# Coordinator
tail -f logs/coordinator.log

# All workers
tail -f logs/agent*.log

# Filtered for tasks only
tail -f logs/*.log | grep "Task\|Inference"
```

### Check Swarm Status

Look for these key metrics in logs:

- **Active Workers**: "Worker connected"
- **Task Completion**: "Inference completed in Xms"
- **ACO Convergence**: "best distance = X km"
- **Route Quality**: Lower km = better route

## Stopping the Swarm

```bash
# If using automated script
Ctrl+C in the terminal running dev-local.sh

# If running manually
pkill eva-coordinator
pkill eva-agent

# Or close each terminal
```

## Customization

### Change Number of Workers

```bash
# Edit dev-local.sh
# Change this line:
for i in 1 2 3; do  # Change to 1 2 3 4 5 for 5 workers
```

### Adjust ACO Parameters

Edit `coordinator/src/scheduler.rs`:

```rust
pub fn new() -> Self {
    Self {
        alpha: 1.5,  // Increase for more pheromone influence
        beta: 2.0,   // Increase for more heuristic influence
        evaporation_rate: 0.2,  // Higher = more exploration
        // ...
    }
}
```

### Change Demo Scenario

Edit `coordinator/src/main.rs`:

```rust
// Change number of elderly persons
let elderly: Vec<ElderlyPerson> = (0..20)  // Try 20 instead of 10

// Change ACO iterations
iterations: 200,  // More iterations = better routes (but slower)
```

## Troubleshooting

### "Connection refused"

**Problem**: Worker can't connect to coordinator

**Solution**:
1. Ensure coordinator is running first
2. Check `COORDINATOR_ADDR` matches coordinator's output
3. Check firewall isn't blocking port 8000

### "Build failed"

**Problem**: Compilation errors

**Solution**:
```bash
# Update Rust
rustup update nightly

# Clean and rebuild
cargo clean
cargo build --release
```

### "No workers connected"

**Problem**: Workers started but not connecting

**Solution**:
1. Wait 5-10 seconds (mDNS discovery takes time)
2. Check both processes are running: `ps aux | grep eva`
3. Check logs: `tail -f logs/coordinator.log`

### "Mock inference only"

**Problem**: NPU feature disabled

**Solution**:
```bash
# This is expected unless you have:
# 1. Intel Meteor Lake hardware with NPU
# 2. Redox OS with NPU driver

# For development, mock inference is normal
```

## Next Steps

1. **Read Architecture**: See [ARCHITECTURE.md](ARCHITECTURE.md)
2. **Contribute**: See [CONTRIBUTING.md](CONTRIBUTING.md)
3. **Deploy on Redox**: See [scripts/setup-cluster.sh](scripts/setup-cluster.sh)
4. **Customize Algorithms**: Explore `coordinator/src/scheduler.rs`

## Getting Help

- **GitHub Issues**: https://github.com/JoseRFJuniorLLMs/EVA-Swarm/issues
- **Documentation**: See README.md and ARCHITECTURE.md
- **Contact**: [your email]

---

**You're now running a distributed swarm intelligence system! 🐝🦀**
