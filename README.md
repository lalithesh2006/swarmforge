# SWARMFORGE

## GIVE 1,000 ROBOTS ONE MISSION. WATCH INTELLIGENCE EMERGE.

[![CI](https://github.com/lalithesh2006/swarmforge/actions/workflows/ci.yml/badge.svg)](https://github.com/lalithesh2006/swarmforge/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-10b981.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

**A Rust-powered multi-agent swarm intelligence, autonomous robotics, and decentralized simulation engine.**

> **No Central Command. Collective Intelligence.**

---

## Overview

**SWARMFORGE** simulates hundreds to thousands of autonomous robotic agents operating under local perception and decentralized coordination—without a central mission planner dictating every move.

Each robot independently senses its local neighborhood, exchanges state across a dynamic `petgraph` communication network, bids on nearby tasks, avoids moving obstacles, tracks battery consumption, and reorganizes automatically when teammates fail.

---

## Key Engineering Features

- **Decentralized Agent Intelligence:** Modular local behaviours—Separation, Alignment, Cohesion (Boids flocking), Seek, Boundary Safety, and Leaderless Formation Control (`circle`, `grid`, `line`, `triangle`, `diamond`, `spiral`).
- **Spatial Hashing + Deterministic Parallelism:** Uniform spatial hash grid for fast local neighborhood queries paired with read-snapshot / parallel-compute (`rayon`) / deterministic-commit ticks so identical seeds produce reproducible runs.
- **Communication Network Graph (`petgraph`):** Dynamic robot-to-robot topology tracking active links, connected components, average node degree, configurable broadcast vs `k_nearest` routing, packet loss, and distributed average consensus.
- **Autonomous Navigation & Physics:** Grid A* pathfinding, velocity-aware potential-field obstacle avoidance, moving dynamic obstacles, rigid-body collision resolution, and energy modeling.
- **Fault Tolerance & Recovery Engine:** Inject mid-mission robot failures (`--fail-agents`), automatically detect orphaned tasks, reallocate unfinished work locally, and measure survival + recovery metrics.
- **Zero-Dependency Interactive HTML5 Canvas Viewer:** Export any run to a dark-charcoal & emerald 60fps interactive replay (`--html`) with Play/Pause/Scrub, Speed control, Communication Links, Trajectories, Sensor Ranges, and click-to-inspect individual robot telemetry.
- **Safety-Gated ROS 2 Interoperability Schema:** Opt-in pose/velocity message adapters with emergency-stop defaults (`src/ros2.rs`).

---

## Quick Start

### 1. Clone & Build
```bash
git clone https://github.com/lalithesh2006/swarmforge.git
cd swarmforge
cargo build --release
```

### 2. Run the 5 Signature Demonstrations
```bash
# List all built-in signature demos
cargo run --release -- scenarios

# Demo 01 — 100 agents self-organize into a geometric formation
cargo run --release -- run --scenario formation --html demo_formation.html

# Demo 02 — 200 agents explore an unknown environment
cargo run --release -- run --scenario exploration --html demo_exploration.html

# Demo 03 — 500 agents execute a mission; 100 fail mid-run and the swarm recovers
cargo run --release -- run --scenario failure-test --html demo_failure.html

# Demo 04 — 300 agents navigate a dynamic moving-obstacle maze
cargo run --release -- run --scenario dynamic-maze --html demo_maze.html

# Demo 05 — The 1,000-Agent Challenge
cargo run --release -- run --scenario 1000-agent-challenge --html demo_1000.html
```

Open any generated `.html` file in your browser to watch the interactive simulation, toggle communication links & trajectories, and click any robot to inspect its live state.

### 3. Record, Replay & Benchmark
```bash
# Create a customizable swarmforge.toml
cargo run --release -- init

# Record a mission to a portable .swarm file
cargo run --release -- record --scenario failure-test --output mission.swarm

# Replay or export Markdown / JSON / HTML reports
cargo run --release -- replay mission.swarm --html replay.html
cargo run --release -- report --input mission.swarm --format markdown

# Measure real local headless scaling at 100, 500, and 1,000 agents
cargo run --release -- bench
```

---

## Architecture

```text
CLI Layer (src/main.rs)
   |
   +--> Simulation Engine (src/engine.rs) [Headless & Deterministic]
   |       |-- Spatial Hash Grid (src/spatial.rs)
   |       |-- Autonomous Agent State (src/agent.rs)
   |       |-- Behaviour & Formation Engine (src/behaviour.rs)
   |       |-- Navigation & A* / Obstacle Avoidance (src/navigation.rs)
   |       |-- Communication Graph & Consensus (src/communication.rs — petgraph)
   |       |-- Failure Injection & Task Recovery (src/failure.rs)
   |       |-- World, Dynamic Obstacles & Exploration Grid (src/world.rs)
   |
   +--> Visualization & Reporting (src/report.rs — Terminal, Markdown, JSON, Interactive HTML5 Canvas)
   +--> ROS 2 Safety-Gated Adapters (src/ros2.rs)
```

---

## Testing & Verification

SWARMFORGE includes unit tests, end-to-end CLI tests, and `proptest` property-based invariants verifying boundary containment, speed clamping, failure isolation, and seeded determinism:

```bash
cargo test
```

---

## Privacy & Cost Guarantee

`swarmforge` runs 100% locally in Rust with zero cloud APIs, zero telemetry, and **$0** hosting or runtime costs.

## License

Licensed under the [MIT License](LICENSE).
