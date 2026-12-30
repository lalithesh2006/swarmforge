# Swarm Algorithms Implemented

1. **Boids Flocking (`src/behaviour.rs`):** Local separation, alignment, and cohesion weighted by configurable parameters.
2. **Leaderless Formation Control (`src/behaviour.rs`):** Dynamic slot geometry (`circle`, `grid`, `line`, `triangle`, `diamond`, `spiral`) that recalculates gracefully when agents fail.
3. **Distributed Average Consensus (`src/communication.rs`):** Local neighbor state averaging over `petgraph` communication graphs with configurable `k_nearest` / broadcast topologies and packet loss.
4. **Distributed Local Task Auction (`src/engine.rs`):** Idle operational agents bid on nearby unassigned tasks based on `(priority * remaining_energy_ratio) / distance`.
5. **Autonomous Navigation (`src/navigation.rs`):** 8-directional grid A* pathfinder and velocity-aware potential-field obstacle avoidance.
6. **Fault Tolerance (`src/failure.rs`):** Orphaned task detection and automatic local reallocation after controlled or stochastic failures.
